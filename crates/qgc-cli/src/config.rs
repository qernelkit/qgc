use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const CONFIG_DIR: &str = ".qgc";
pub const CONFIG_FILE: &str = ".qgc/config.toml";
pub const DEFAULT_REGISTRY: &str = "https://zoo.qernel.co/gadgets";

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    pub project: ProjectConfig,
    pub registry: RegistryConfig,
    #[serde(default)]
    pub installed: Vec<InstalledGadget>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ProjectConfig {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegistryConfig {
    pub url: String,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            url: DEFAULT_REGISTRY.to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InstalledGadget {
    pub name: String,
    pub version: String,
    pub file: String,
    pub line: usize,
    pub installed_at: String,
}

impl Config {
    /// Load config from .qgc/config.toml in current directory
    pub fn load() -> Result<Self> {
        let path = Path::new(CONFIG_FILE);
        if !path.exists() {
            anyhow::bail!("No .qgc/config.toml found. Run `qgc init` first.");
        }

        let content = fs::read_to_string(path).context("Failed to read .qgc/config.toml")?;

        let config: Config =
            toml::from_str(&content).context("Failed to parse .qgc/config.toml")?;

        Ok(config)
    }

    /// Save config back to .qgc/config.toml
    pub fn save(&self) -> Result<()> {
        let content = toml::to_string_pretty(self).context("Failed to serialize config")?;

        fs::write(CONFIG_FILE, content).context("Failed to write .qgc/config.toml")?;

        Ok(())
    }

}
