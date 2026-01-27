use anyhow::Result;
use colored::Colorize;
use std::fs;
use std::path::Path;

use crate::config::{CONFIG_DIR, CONFIG_FILE};

pub async fn run() -> Result<()> {
    let config_dir = Path::new(CONFIG_DIR);
    let config_file = Path::new(CONFIG_FILE);

    if config_file.exists() {
        println!("{} qgc already initialized in this directory", "!".yellow());
        return Ok(());
    }

    // Create full directory structure
    fs::create_dir_all(config_dir)?;
    fs::create_dir_all(format!("{}/cache/artifacts", CONFIG_DIR))?;
    fs::create_dir_all(format!("{}/work/resolved", CONFIG_DIR))?;
    fs::create_dir_all(format!("{}/work/assembled", CONFIG_DIR))?;
    fs::create_dir_all(format!("{}/work/reports", CONFIG_DIR))?;
    fs::create_dir_all(format!("{}/installed", CONFIG_DIR))?;

    let default_config = r#"# qgc configuration

[project]
name = ""

[registry]
# Default gadget registry (can be overridden)
url = "https://zoo.qernel.co/gadgets"

# Installed gadgets are tracked below
# Each entry records: gadget name, version, target file, and insertion point
#
# [[installed]]
# name = "bell-pair"
# version = "1.0.0"
# file = "src/circuit.py"
# line = 42
# installed_at = "2025-01-22T12:00:00Z"
"#;

    fs::write(config_file, default_config)?;

    println!("{} Initialized qgc in {}", "ok".green(), CONFIG_DIR);
    println!("  Created {}", CONFIG_FILE);
    println!("  Created {}/cache/", CONFIG_DIR);
    println!("  Created {}/work/", CONFIG_DIR);
    println!("  Created {}/installed/", CONFIG_DIR);

    Ok(())
}
