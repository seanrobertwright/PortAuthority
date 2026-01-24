use anyhow::{Context, Result};
use serde_yaml::{self, Value, Mapping};
use std::fs;
use std::path::{Path, PathBuf};
use regex::Regex;

pub struct ComposeIntegration;

impl ComposeIntegration {
    pub fn new() -> Self {
        Self
    }

    pub fn find_compose_files<P: AsRef<Path>>(project_path: P) -> Result<Vec<PathBuf>> {
        let mut compose_files = Vec::new();
        let project_path = project_path.as_ref();

        // Common compose file names
        let compose_names = [
            "docker-compose.yml",
            "docker-compose.yaml", 
            "compose.yml",
            "compose.yaml",
        ];

        for name in &compose_names {
            let path = project_path.join(name);
            if path.exists() {
                compose_files.push(path);
            }
        }

        Ok(compose_files)
    }

    pub fn detect_services<P: AsRef<Path>>(&self, compose_file: P) -> Result<Vec<DetectedService>> {
        let content = fs::read_to_string(&compose_file)?;
        let compose: Value = serde_yaml::from_str(&content)
            .context("Failed to parse docker-compose file")?;

        let mut services = Vec::new();

        if let Some(services_section) = compose.get("services").and_then(|s| s.as_mapping()) {
            for (service_name, service_config) in services_section {
                if let Some(service_name) = service_name.as_str() {
                    let detected = self.analyze_service(service_name, service_config)?;
                    services.extend(detected);
                }
            }
        }

        Ok(services)
    }

    fn analyze_service(&self, service_name: &str, config: &Value) -> Result<Vec<DetectedService>> {
        let mut services = Vec::new();

        // Check for explicit ports
        if let Some(ports) = config.get("ports").and_then(|p| p.as_sequence()) {
            for port_config in ports {
                if let Some(port_str) = port_config.as_str() {
                    if let Some(detected) = self.parse_port_mapping(service_name, port_str)? {
                        services.push(detected);
                    }
                }
            }
        }

        // If no explicit ports, try to infer from image/service name
        if services.is_empty() {
            if let Some(inferred) = self.infer_service_from_config(service_name, config)? {
                services.push(inferred);
            }
        }

        Ok(services)
    }

    fn parse_port_mapping(&self, service_name: &str, port_str: &str) -> Result<Option<DetectedService>> {
        // Parse formats like "3000:3000", "127.0.0.1:3000:3000", "3000"
        let re = Regex::new(r"(?:(?:\d+\.\d+\.\d+\.\d+:)?(\d+):)?(\d+)(?:/(\w+))?")?;
        
        if let Some(cap) = re.captures(port_str) {
            let container_port: u16 = cap.get(2).unwrap().as_str().parse()?;
            let protocol = cap.get(3).map(|m| m.as_str()).unwrap_or("tcp").to_string();
            
            let category = self.categorize_service(service_name, container_port);
            
            return Ok(Some(DetectedService {
                name: service_name.to_string(),
                category,
                container_port,
                protocol,
                tags: vec![],
            }));
        }

        Ok(None)
    }

    fn infer_service_from_config(&self, service_name: &str, config: &Value) -> Result<Option<DetectedService>> {
        // Check image name for common patterns
        if let Some(image) = config.get("image").and_then(|i| i.as_str()) {
            if let Some(detected) = self.infer_from_image(service_name, image) {
                return Ok(Some(detected));
            }
        }

        // Check service name patterns
        if let Some(detected) = self.infer_from_service_name(service_name) {
            return Ok(Some(detected));
        }

        Ok(None)
    }

    fn infer_from_image(&self, service_name: &str, image: &str) -> Option<DetectedService> {
        let image_lower = image.to_lowercase();
        
        // Database images
        if image_lower.contains("postgres") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "db".to_string(),
                container_port: 5432,
                protocol: "tcp".to_string(),
                tags: vec!["postgres".to_string()],
            });
        }
        
        if image_lower.contains("mysql") || image_lower.contains("mariadb") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "db".to_string(),
                container_port: 3306,
                protocol: "tcp".to_string(),
                tags: vec!["mysql".to_string()],
            });
        }
        
        if image_lower.contains("redis") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "tools".to_string(),
                container_port: 6379,
                protocol: "tcp".to_string(),
                tags: vec!["redis".to_string()],
            });
        }

        if image_lower.contains("mongo") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "db".to_string(),
                container_port: 27017,
                protocol: "tcp".to_string(),
                tags: vec!["mongodb".to_string()],
            });
        }

        // Web/API images
        if image_lower.contains("nginx") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "frontend".to_string(),
                container_port: 80,
                protocol: "tcp".to_string(),
                tags: vec!["nginx".to_string()],
            });
        }

        None
    }

    fn infer_from_service_name(&self, service_name: &str) -> Option<DetectedService> {
        let name_lower = service_name.to_lowercase();
        
        if name_lower.contains("db") || name_lower.contains("database") || name_lower.contains("postgres") || name_lower.contains("mysql") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "db".to_string(),
                container_port: 5432, // Default to postgres
                protocol: "tcp".to_string(),
                tags: vec![],
            });
        }

        if name_lower.contains("api") || name_lower.contains("backend") || name_lower.contains("server") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "api".to_string(),
                container_port: 8000,
                protocol: "tcp".to_string(),
                tags: vec![],
            });
        }

        if name_lower.contains("web") || name_lower.contains("frontend") || name_lower.contains("ui") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "frontend".to_string(),
                container_port: 3000,
                protocol: "tcp".to_string(),
                tags: vec![],
            });
        }

        if name_lower.contains("redis") || name_lower.contains("cache") {
            return Some(DetectedService {
                name: service_name.to_string(),
                category: "tools".to_string(),
                container_port: 6379,
                protocol: "tcp".to_string(),
                tags: vec!["redis".to_string()],
            });
        }

        None
    }

    fn categorize_service(&self, service_name: &str, port: u16) -> String {
        // First try service name patterns
        if let Some(detected) = self.infer_from_service_name(service_name) {
            return detected.category;
        }

        // Then categorize by common port numbers
        match port {
            3306 | 5432 | 27017 => "db".to_string(),
            80 | 443 | 3000 | 4000..=4999 => "frontend".to_string(),
            8000..=8999 | 5000..=5999 => "api".to_string(),
            6379 | 11211 => "tools".to_string(),
            _ => "api".to_string(), // Default fallback
        }
    }

    pub fn generate_override_file<P: AsRef<Path>>(
        project_path: P,
        allocations: &[(String, u16, u16)], // (service_name, host_port, container_port)
    ) -> Result<()> {
        let override_path = project_path.as_ref().join("docker-compose.override.yml");
        
        let mut services = Mapping::new();
        
        for (service_name, host_port, container_port) in allocations {
            let mut service_config = Mapping::new();
            let mut ports = Vec::new();
            
            ports.push(Value::String(format!("{}:{}", host_port, container_port)));
            service_config.insert(
                Value::String("ports".to_string()),
                Value::Sequence(ports)
            );
            
            services.insert(
                Value::String(service_name.clone()),
                Value::Mapping(service_config)
            );
        }

        let mut override_content = Mapping::new();
        override_content.insert(
            Value::String("services".to_string()),
            Value::Mapping(services)
        );

        let yaml_content = serde_yaml::to_string(&Value::Mapping(override_content))?;
        
        // Add header comment
        let content = format!(
            "# Generated by PortManager - DO NOT EDIT MANUALLY\n# This file overrides ports to avoid conflicts\n\n{}",
            yaml_content
        );

        fs::write(&override_path, content)?;
        println!("Generated: {}", override_path.display());
        
        Ok(())
    }

    pub fn generate_env_file<P: AsRef<Path>>(
        project_path: P,
        allocations: &[(String, u16)], // (service_name, host_port)
    ) -> Result<()> {
        let env_path = project_path.as_ref().join(".env.portmgr");
        
        let mut content = String::new();
        content.push_str("# Generated by PortManager - DO NOT EDIT MANUALLY\n");
        content.push_str("# Source this file or use docker-compose --env-file .env.portmgr\n\n");
        
        for (service_name, host_port) in allocations {
            let var_name = format!("PORTMGR_{}", service_name.to_uppercase());
            content.push_str(&format!("{}={}\n", var_name, host_port));
        }

        fs::write(&env_path, content)?;
        println!("Generated: {}", env_path.display());
        
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct DetectedService {
    pub name: String,
    pub category: String,
    pub container_port: u16,
    pub protocol: String,
    pub tags: Vec<String>,
}