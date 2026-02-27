use anyhow::{Context, Result};
use colored::Colorize;
use std::fs;

use qgc_lib::{ClientConfig, IngestRequest, QgcClient};

use crate::config::Config;

/// Arguments for the ingest command
pub struct IngestArgs {
    /// Path to QASM file (optional if using --json-blob)
    pub qasm_file: Option<String>,
    /// Path to metadata JSON file (optional)
    pub metadata_file: Option<String>,
    /// Path to JSON blob file containing embedded QASM
    pub json_blob: Option<String>,
    /// Dot-notation path to QASM field within blob
    pub qasm_path: Option<String>,
}

pub async fn run(args: IngestArgs) -> Result<()> {
    // Load config
    let config = Config::load()?;
    let registry_url = &config.registry.url;

    // Build the ingest request based on provided arguments
    let request = build_request(&args)?;

    // Create client
    let client = QgcClient::with_config(ClientConfig::new(registry_url), None)?;

    println!("{} Ingesting gadget...", "->".cyan());

    // Call ingest API
    let response = client.ingest(&request).await?;

    // Print success message
    println!("{} Gadget ingested successfully!", "ok".green());
    println!();
    println!("{}", "Gadget Details".bold());
    println!("{}", "-".repeat(40));
    println!("  ID:           {}", response.gadget_id.cyan());
    println!("  Name:         {}", response.manifest.name);
    println!("  Version:      {}", response.manifest.version);
    println!("  Storage:      {}", response.storage_path.dimmed());
    println!("  Input mode:   {}", response.input_mode);

    // Print interface info
    println!();
    println!("{}", "Interface".bold());
    println!("{}", "-".repeat(40));
    println!(
        "  Input qubits:    {}",
        response.manifest.interface.input_qubits
    );
    println!(
        "  Output qubits:   {}",
        response.manifest.interface.output_qubits
    );
    println!(
        "  Classical bits:  {}",
        response.manifest.interface.classical_bits
    );

    // Print metrics hints if any are present
    let hints = &response.manifest.metrics_hints;
    if hints.t_count.is_some() || hints.cnot_count.is_some() || hints.depth.is_some() {
        println!();
        println!("{}", "Metrics Hints".bold());
        println!("{}", "-".repeat(40));
        if let Some(t) = hints.t_count {
            println!("  T-count:     {}", t.to_string().cyan());
        }
        if let Some(c) = hints.cnot_count {
            println!("  CNOT-count:  {}", c.to_string().cyan());
        }
        if let Some(d) = hints.depth {
            println!("  Depth:       {}", d.to_string().cyan());
        }
    }

    // Print AI extraction info
    if !response.ai_extraction.is_null() {
        println!();
        println!("{}", "AI Extraction".dimmed());
        println!(
            "{}",
            serde_json::to_string_pretty(&response.ai_extraction)
                .unwrap_or_default()
                .dimmed()
        );
    }

    Ok(())
}

fn build_request(args: &IngestArgs) -> Result<IngestRequest> {
    // Case 1: JSON blob with embedded QASM
    if let Some(blob_path) = &args.json_blob {
        let blob_content = fs::read_to_string(blob_path)
            .with_context(|| format!("Failed to read JSON blob file: {}", blob_path))?;

        let blob: serde_json::Value = serde_json::from_str(&blob_content)
            .with_context(|| format!("Failed to parse JSON blob: {}", blob_path))?;

        return Ok(IngestRequest {
            qasm: None,
            metadata: None,
            blob: Some(blob),
            qasm_path: args.qasm_path.clone(),
        });
    }

    // Case 2: Direct QASM (with optional metadata)
    if let Some(qasm_path) = &args.qasm_file {
        let qasm = fs::read_to_string(qasm_path)
            .with_context(|| format!("Failed to read QASM file: {}", qasm_path))?;

        let metadata = if let Some(meta_path) = &args.metadata_file {
            let meta_content = fs::read_to_string(meta_path)
                .with_context(|| format!("Failed to read metadata file: {}", meta_path))?;

            let meta: serde_json::Value = serde_json::from_str(&meta_content)
                .with_context(|| format!("Failed to parse metadata JSON: {}", meta_path))?;

            Some(meta)
        } else {
            None
        };

        return Ok(IngestRequest {
            qasm: Some(qasm),
            metadata,
            blob: None,
            qasm_path: None,
        });
    }

    // No valid input provided
    anyhow::bail!(
        "Must provide either --qasm <file> or --json-blob <file>. \
         Use --help for usage information."
    );
}
