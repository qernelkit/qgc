use anyhow::Result;
use colored::Colorize;

use crate::config::Config;

pub async fn run() -> Result<()> {
    let config = Config::load()?;

    if config.installed.is_empty() {
        println!("No gadgets installed in this project.");
        println!("Use {} to add gadgets.", "qgc add <gadget>".cyan());
        return Ok(());
    }

    println!("{}", "Installed Gadgets".bold());
    println!("{}", "=".repeat(50));

    for gadget in &config.installed {
        println!("  {} @ {}", gadget.name.cyan(), gadget.version.dimmed());
        println!("    {} {}:{}", "->".dimmed(), gadget.file, gadget.line);
    }

    println!();
    println!(
        "{} gadget(s) installed",
        config.installed.len().to_string().green()
    );

    Ok(())
}
