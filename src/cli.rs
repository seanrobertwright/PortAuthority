use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use std::env;
use url::Url;

use crate::allocator::PortAllocator;
use crate::compose::ComposeIntegration;
use crate::config::Config;
use crate::registry::{Allocation, AllocationStatus, Project, Registry, Service};
use crate::scanner::PortScanner;

pub struct CliHandler {
    config: Config,
    registry: Registry,
    allocator: PortAllocator,
    scanner: PortScanner,
    compose: ComposeIntegration,
}

impl CliHandler {
    pub async fn new() -> Result<Self> {
        let config = Config::load()?;
        let registry = Registry::new()?;
        let allocator = PortAllocator::new(config.clone());
        let scanner = PortScanner::new();
        let compose = ComposeIntegration::new();

        Ok(Self {
            config,
            registry,
            allocator,
            scanner,
            compose,
        })
    }

    pub async fn init(&mut self) -> Result<()> {
        let current_dir = env::current_dir()?;
        let project_name = current_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        println!("🚀 Initializing PortManager for project: {}", project_name);

        // Check if project already exists
        let project_path = current_dir.to_string_lossy().to_string();
        if let Some(existing) = self.registry.get_project_by_path(&project_path)? {
            println!("✅ Project already initialized (ID: {})", existing.id.unwrap());
            return Ok(());
        }

        // Create new project
        let project = Project {
            id: None,
            name: project_name.clone(),
            path: project_path,
            git_remote: self.get_git_remote().ok(),
            created_at: Utc::now(),
        };

        let project_id = self.registry.create_project(&project)?;
        println!("✅ Created project: {} (ID: {})", project_name, project_id);

        // Detect services from compose files
        let compose_files = ComposeIntegration::find_compose_files(&current_dir)?;
        if compose_files.is_empty() {
            println!("⚠️  No docker-compose files found. You can add services manually later.");
            return Ok(());
        }

        println!("📋 Found {} compose file(s)", compose_files.len());
        let mut all_services = Vec::new();

        for compose_file in &compose_files {
            println!("   Analyzing: {}", compose_file.display());
            let services = self.compose.detect_services(compose_file)?;
            all_services.extend(services);
        }

        if all_services.is_empty() {
            println!("⚠️  No services detected in compose files.");
            return Ok(());
        }

        // Save detected services
        println!("🔍 Detected {} service(s):", all_services.len());
        for detected in &all_services {
            let service = Service {
                id: None,
                project_id,
                name: detected.name.clone(),
                category: detected.category.clone(),
                container_port: detected.container_port,
                protocol: detected.protocol.clone(),
                tags: detected.tags.clone(),
            };

            self.registry.create_service(&service)?;
            println!(
                "   {} ({}) - port {} -> category '{}'",
                detected.name, detected.protocol, detected.container_port, detected.category
            );
        }

        println!("✅ Initialization complete! Run 'portmgr alloc' to allocate ports.");
        Ok(())
    }

    pub async fn scan(&self) -> Result<()> {
        println!("🔍 Scanning for ports in use...");

        let used_ports = self.scanner.scan_used_ports().await?;
        
        if used_ports.is_empty() {
            println!("✅ No ports currently in use.");
            return Ok(());
        }

        println!("📊 Found {} port(s) in use:", used_ports.len());
        
        // Group ports for better display
        let mut sorted_ports = used_ports;
        sorted_ports.sort();
        
        for port in sorted_ports {
            if let Ok(Some(info)) = self.scanner.get_port_info(port).await {
                println!("   {}", info);
            } else {
                println!("   Port {} (tcp)", port);
            }
        }

        // Show allocated ports from registry
        let allocated_ports = self.registry.get_allocated_ports()?;
        if !allocated_ports.is_empty() {
            println!("\n📝 PortManager allocated ports:");
            for port in allocated_ports {
                println!("   Port {} (managed)", port);
            }
        }

        Ok(())
    }

    pub async fn alloc(&mut self) -> Result<()> {
        let current_dir = env::current_dir()?;
        let project_path = current_dir.to_string_lossy().to_string();

        let project = self
            .registry
            .get_project_by_path(&project_path)?
            .ok_or_else(|| anyhow!("Project not initialized. Run 'portmgr init' first."))?;

        let project_id = project.id.unwrap();
        println!("🎯 Allocating ports for project: {}", project.name);

        // Get services for this project
        let services = self.registry.get_services_by_project(project_id)?;
        if services.is_empty() {
            println!("⚠️  No services found. Run 'portmgr init' to detect services.");
            return Ok(());
        }

        // Get already allocated ports
        let allocated_ports = self.registry.get_allocated_ports()?;

        // Prepare services for allocation
        let service_requests: Vec<(String, String)> = services
            .iter()
            .map(|s| (s.name.clone(), s.category.clone()))
            .collect();

        // Allocate ports
        let allocations = self
            .allocator
            .allocate_ports_for_services(&service_requests, &allocated_ports)
            .await?;

        println!("🔧 Allocated {} port(s):", allocations.len());

        // Save allocations to registry
        for (service_name, host_port) in &allocations {
            // Find the service
            let service = services
                .iter()
                .find(|s| s.name == *service_name)
                .unwrap();

            let allocation = Allocation {
                id: None,
                service_id: service.id.unwrap(),
                host_port: *host_port,
                status: AllocationStatus::Active,
                created_at: Utc::now(),
                expires_at: None,
            };

            self.registry.create_allocation(&allocation)?;
            println!(
                "   {} -> localhost:{} (category: {})",
                service_name, host_port, service.category
            );
        }

        println!("✅ Port allocation complete! Run 'portmgr apply compose' to generate Docker override.");
        Ok(())
    }

    pub async fn apply_compose(&self) -> Result<()> {
        let current_dir = env::current_dir()?;
        let project_path = current_dir.to_string_lossy().to_string();

        let project = self
            .registry
            .get_project_by_path(&project_path)?
            .ok_or_else(|| anyhow!("Project not initialized. Run 'portmgr init' first."))?;

        let project_id = project.id.unwrap();
        println!("📝 Applying port configuration for: {}", project.name);

        // Get allocations
        let allocations = self.registry.get_allocations_by_project(project_id)?;
        if allocations.is_empty() {
            println!("⚠️  No port allocations found. Run 'portmgr alloc' first.");
            return Ok(());
        }

        // Prepare data for compose integration
        let override_data: Vec<(String, u16, u16)> = allocations
            .iter()
            .map(|(service, allocation)| {
                (
                    service.name.clone(),
                    allocation.host_port,
                    service.container_port,
                )
            })
            .collect();

        let env_data: Vec<(String, u16)> = allocations
            .iter()
            .map(|(service, allocation)| (service.name.clone(), allocation.host_port))
            .collect();

        // Generate files
        ComposeIntegration::generate_override_file(&current_dir, &override_data)?;
        ComposeIntegration::generate_env_file(&current_dir, &env_data)?;

        println!("✅ Docker Compose configuration applied!");
        println!("   Run 'docker-compose up' to start with allocated ports.");
        Ok(())
    }

    pub async fn summary(&self) -> Result<()> {
        let current_dir = env::current_dir()?;
        let project_path = current_dir.to_string_lossy().to_string();

        let project = self
            .registry
            .get_project_by_path(&project_path)?
            .ok_or_else(|| anyhow!("Project not initialized. Run 'portmgr init' first."))?;

        let project_id = project.id.unwrap();
        println!("📊 Port Summary for: {}", project.name);
        println!("   Path: {}", project.path);

        if let Some(remote) = &project.git_remote {
            println!("   Git: {}", remote);
        }

        // Get allocations
        let allocations = self.registry.get_allocations_by_project(project_id)?;
        if allocations.is_empty() {
            println!("\n⚠️  No port allocations found. Run 'portmgr alloc' first.");
            return Ok(());
        }

        println!("\n🌐 Service URLs:");
        for (service, allocation) in &allocations {
            let url = format!("http://localhost:{}", allocation.host_port);
            println!("   {} -> {}", service.name, url);
        }

        println!("\n📋 Port Details:");
        for (service, allocation) in &allocations {
            println!(
                "   {} ({}): {}:{} -> container:{}",
                service.name,
                service.category,
                "localhost",
                allocation.host_port,
                service.container_port
            );
        }

        Ok(())
    }

    pub async fn try_repo(&self, repo_url: String) -> Result<()> {
        println!("🚀 Trying repository: {}", repo_url);
        
        // Validate URL
        let _url = Url::parse(&repo_url)
            .context("Invalid repository URL")?;

        // TODO: Implement GitHub repo cloning and setup
        // This would involve:
        // 1. Clone to temp directory
        // 2. Run init + alloc + apply
        // 3. Start compose or print instructions
        
        println!("⚠️  GitHub repo trying is not yet implemented.");
        println!("   For now, clone manually and run:");
        println!("   git clone {}", repo_url);
        println!("   cd <repo-name>");
        println!("   portmgr init && portmgr alloc && portmgr apply compose");
        
        Ok(())
    }

    fn get_git_remote(&self) -> Result<String> {
        let output = std::process::Command::new("git")
            .args(["remote", "get-url", "origin"])
            .output()?;

        if output.status.success() {
            let remote = String::from_utf8_lossy(&output.stdout).trim().to_string();
            Ok(remote)
        } else {
            Err(anyhow!("No git remote found"))
        }
    }
}