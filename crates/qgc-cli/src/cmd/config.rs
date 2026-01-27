use anyhow::{bail, Result};
use colored::Colorize;

use crate::config::Config;

pub async fn run(key: Option<&str>, value: Option<&str>) -> Result<()> {
    let mut config = Config::load()?;

    match (key, value) {
        // No args: show all config
        (None, None) => {
            println!("{}", "qgc configuration".bold());
            println!("{}", "=".repeat(40));
            println!("  {} = {}", "project.name".cyan(), config.project.name);
            println!("  {} = {}", "registry.url".cyan(), config.registry.url);
        }

        // Key only: show specific value
        (Some(k), None) => {
            let val = match k {
                "project.name" => &config.project.name,
                "registry.url" => &config.registry.url,
                _ => bail!("Unknown config key: {}", k),
            };
            println!("{}", val);
        }

        // Key + value: set config
        (Some(k), Some(v)) => {
            match k {
                "project.name" => config.project.name = v.to_string(),
                "registry.url" => config.registry.url = v.to_string(),
                _ => bail!("Unknown config key: {}", k),
            }
            config.save()?;
            println!("{} Set {} = {}", "ok".green(), k, v);
        }

        // Value without key makes no sense
        (None, Some(_)) => {
            bail!("Cannot set value without specifying a key");
        }
    }

    Ok(())
}
