use anyhow::Result;
use colored::Colorize;

use qgc_lib::{ClientConfig, QgcClient};

use crate::config::Config;

pub async fn run(query: Option<&str>) -> Result<()> {
    // Try to load config for registry URL, use defaults if not initialized
    let registry_url = Config::load()
        .map(|c| c.registry.url)
        .unwrap_or_else(|_| "https://zoo.qernel.co/gadgets".to_string());

    let client = QgcClient::with_config(ClientConfig::new(registry_url), None)?;

    let gadgets = client.search(query).await?;

    if gadgets.is_empty() {
        println!("No gadgets found matching '{}'", query.unwrap_or(""));
        return Ok(());
    }

    println!("{}", "Quantum Gadgets".bold());
    println!("{}", "=".repeat(40));

    for gadget in gadgets {
        let desc = gadget.description.as_deref().unwrap_or("");
        println!("  {} - {}", gadget.name.cyan(), desc);
    }

    Ok(())
}
