use anyhow::{bail, Result};
use colored::Colorize;

use qgc_lib::{builtins, ClientConfig, QgcClient};

use crate::config::Config;

pub async fn run(name: &str) -> Result<()> {
    // Try to load config for registry URL
    let registry_url = Config::load()
        .map(|c| c.registry.url)
        .unwrap_or_else(|_| "https://zoo.qernel.co/gadgets".to_string());

    // Check builtins first for code display
    if let Some(builtin) = builtins::get(name) {
        println!("{}", builtin.manifest.name.bold().cyan());
        if let Some(ref desc) = builtin.manifest.description {
            println!("{}", desc);
        }
        println!();
        println!("{}", "Interface:".bold());
        println!(
            "  Input qubits: {}, Output qubits: {}",
            builtin.manifest.interface.input_qubits, builtin.manifest.interface.output_qubits
        );
        println!();
        println!("{}", "Code (OpenQASM 3):".bold());
        println!("{}", "-".repeat(40));
        println!("{}", builtin.code);
        return Ok(());
    }

    // Try registry
    let client = QgcClient::with_config(ClientConfig::new(&registry_url), None)?;

    match client.get_manifest_by_name(name).await {
        Ok(manifest) => {
            println!("{}", manifest.name.bold().cyan());
            if let Some(ref desc) = manifest.description {
                println!("{}", desc);
            }
            println!();
            println!("{} {}", "Version:".bold(), manifest.version);
            println!("{} {}", "IR:".bold(), manifest.ir);
            println!();
            println!("{}", "Interface:".bold());
            println!(
                "  Input qubits: {}, Output qubits: {}",
                manifest.interface.input_qubits, manifest.interface.output_qubits
            );
            if manifest.interface.classical_bits > 0 {
                println!("  Classical bits: {}", manifest.interface.classical_bits);
            }
            println!();
            println!("{} {}", "SHA-256:".bold(), manifest.hashes.sha256);

            if !manifest.depends_on.is_empty() {
                println!();
                println!("{}", "Dependencies:".bold());
                for dep in &manifest.depends_on {
                    println!("  {} @ {}", dep.gadget, dep.version_req);
                }
            }

            if !manifest.tags.is_empty() {
                println!();
                println!("{} {}", "Tags:".bold(), manifest.tags.join(", "));
            }
        }
        Err(qgc_lib::QgcError::NotFound(_)) => {
            bail!(
                "Gadget '{}' not found. Run `qgc search` to see available gadgets.",
                name
            );
        }
        Err(e) => return Err(e.into()),
    }

    Ok(())
}
