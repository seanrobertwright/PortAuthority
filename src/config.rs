use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub categories: HashMap<String, CategoryConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CategoryConfig {
    pub range_start: u16,
    pub range_end: u16,
    #[serde(default)]
    pub preferred_ports: Vec<u16>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;
        
        if !config_path.exists() {
            let default_config = Self::default();
            default_config.save()?;
            return Ok(default_config);
        }

        let content = fs::read_to_string(&config_path)
            .context("Failed to read config file")?;
        
        serde_yaml::from_str(&content)
            .context("Failed to parse config file")
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;
        
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_yaml::to_string(self)?;
        fs::write(&config_path, content)?;
        
        Ok(())
    }

    pub fn config_path() -> Result<PathBuf> {
        let home = dirs::home_dir()
            .context("Could not determine home directory")?;
        Ok(home.join(".portmgr").join("config.yml"))
    }

    pub fn get_category_range(&self, category: &str) -> Option<(u16, u16)> {
        self.categories.get(category)
            .map(|c| (c.range_start, c.range_end))
    }
}

impl Default for Config {
    fn default() -> Self {
        let mut categories = HashMap::new();
        
        categories.insert("db".to_string(), CategoryConfig {
            range_start: 3000,
            range_end: 3999,
            preferred_ports: vec![3306, 3432, 3379],
        });
        
        categories.insert("frontend".to_string(), CategoryConfig {
            range_start: 4000,
            range_end: 4999,
            preferred_ports: vec![4000, 4173, 4200],
        });
        
        categories.insert("api".to_string(), CategoryConfig {
            range_start: 5000,
            range_end: 5999,
            preferred_ports: vec![5000, 5001, 5173],
        });
        
        categories.insert("tools".to_string(), CategoryConfig {
            range_start: 6000,
            range_end: 6999,
            preferred_ports: vec![6379, 6380],
        });

        Self { categories }
    }
}
