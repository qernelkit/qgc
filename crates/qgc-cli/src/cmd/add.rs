use anyhow::{bail, Result};
use colored::Colorize;

use qgc_lib::{builtins, ClientConfig, QgcClient};

use crate::config::Config;

pub async fn run(name: &str, file: Option<&str>) -> Result<()> {
    // Try to load config for registry URL
    let registry_url = Config::load()
        .map(|c| c.registry.url)
        .unwrap_or_else(|_| "https://zoo.qernel.co/gadgets".to_string());

    // Check builtins first
    if let Some(builtin) = builtins::get(name) {
        return handle_gadget_output(&builtin.manifest.name, builtin.code, file);
    }

    // Try registry
    let client = QgcClient::with_config(ClientConfig::new(&registry_url), None)?;

    match client.get_manifest_by_name(name).await {
        Ok(manifest) => {
            // Download the artifact
            let artifact = client
                .download_artifact(&manifest.id(), &manifest.hashes.sha256)
                .await?;
            let code = String::from_utf8_lossy(&artifact);
            handle_gadget_output(&manifest.name, &code, file)
        }
        Err(qgc_lib::QgcError::NotFound(_)) => {
            bail!(
                "Gadget '{}' not found. Run `qgc search` to see available gadgets.",
                name
            );
        }
        Err(e) => Err(e.into()),
    }
}

fn handle_gadget_output(name: &str, code: &str, file: Option<&str>) -> Result<()> {
    match file {
        Some(path) => {
            // TODO: Read file, analyze context, inject gadget at appropriate location
            println!(
                "{} Adding gadget '{}' to {}",
                "TODO:".yellow(),
                name.cyan(),
                path
            );
            println!();
            println!("This will:");
            println!("  1. Read and parse {}", path);
            println!("  2. Identify insertion point for {}", name);
            println!("  3. Inject the gadget primitive");
        }
        None => {
            // Output gadget to stdout for piping/copying
            println!("{}", code);
        }
    }

    Ok(())
}
