use anyhow::{anyhow, Result};
use std::collections::HashSet;
use crate::config::Config;
use crate::scanner::PortScanner;

pub struct PortAllocator {
    config: Config,
    scanner: PortScanner,
}

impl PortAllocator {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            scanner: PortScanner::new(),
        }
    }

    pub async fn allocate_port(&self, category: &str, allocated_ports: &[u16]) -> Result<u16> {
        let (range_start, range_end) = self.config
            .get_category_range(category)
            .ok_or_else(|| anyhow!("Unknown category: {}", category))?;

        // Get currently used ports
        let used_ports = self.scanner.scan_used_ports().await?;
        let mut unavailable: HashSet<u16> = used_ports.into_iter().collect();
        
        // Add already allocated ports
        for &port in allocated_ports {
            unavailable.insert(port);
        }

        // Try preferred ports first if they exist
        if let Some(category_config) = self.config.categories.get(category) {
            for &preferred in &category_config.preferred_ports {
                if preferred >= range_start && preferred <= range_end && !unavailable.contains(&preferred) {
                    return Ok(preferred);
                }
            }
        }

        // Find first available port in range
        for port in range_start..=range_end {
            if !unavailable.contains(&port) {
                return Ok(port);
            }
        }

        Err(anyhow!("No available ports in range {}-{} for category {}", 
                   range_start, range_end, category))
    }

    pub async fn allocate_ports_for_services(&self, services: &[(String, String)], allocated_ports: &[u16]) -> Result<Vec<(String, u16)>> {
        let mut results = Vec::new();
        let mut current_allocated = allocated_ports.to_vec();

        for (service_name, category) in services {
            let port = self.allocate_port(category, &current_allocated).await?;
            current_allocated.push(port);
            results.push((service_name.clone(), port));
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, CategoryConfig};
    use std::collections::HashMap;

    fn test_config() -> Config {
        let mut categories = HashMap::new();
        categories.insert("test".to_string(), CategoryConfig {
            range_start: 8000,
            range_end: 8010,
            preferred_ports: vec![8005],
        });
        Config { categories }
    }

    #[tokio::test]
    async fn test_allocate_preferred_port() {
        let config = test_config();
        let allocator = PortAllocator::new(config);
        
        let port = allocator.allocate_port("test", &[]).await.unwrap();
        assert_eq!(port, 8005); // Should get preferred port
    }

    #[tokio::test]
    async fn test_allocate_when_preferred_taken() {
        let config = test_config();
        let allocator = PortAllocator::new(config);
        
        let port = allocator.allocate_port("test", &[8005]).await.unwrap();
        assert_ne!(port, 8005); // Should not get preferred port
        assert!(port >= 8000 && port <= 8010); // Should be in range
    }
}