use anyhow::{Context, Result};
use chrono::Utc;
use colored::Colorize;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use qgc_lib::{
    ClientConfig, CompileMode, CompileRequest, CompileResponse, GadgetId, GadgetRef, InlineQasm,
    QgcClient, Replacement,
};

use crate::config::{Config, CONFIG_DIR};
use crate::lockfile::Lockfile;

/// Recipe file format for compile command
#[derive(Debug, Serialize, Deserialize)]
pub struct CompileRecipe {
    /// Initial OpenQASM 3 source (file path or inline)
    #[serde(default)]
    pub initial_qasm: Option<String>,
    /// Gadget overrides
    #[serde(default)]
    pub gadget_overrides: Vec<RecipeOverride>,
    /// Compilation mode
    #[serde(default)]
    pub mode: Option<String>,
    /// Metrics to compute
    #[serde(default)]
    pub metrics: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecipeOverride {
    pub target: String,
    #[serde(flatten)]
    pub replacement: RecipeReplacement,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RecipeReplacement {
    Gadget { gadget: String, version: String },
    Inline { qasm: String },
    QasmFile { qasm_file: String },
}

/// Arguments for the compile command
pub struct CompileArgs {
    pub initial_qasm: String,
    pub gadget_overrides: Vec<(String, String)>,       // target=gadget@version
    pub inline_overrides: Vec<(String, String)>,       // target=file.qasm
    pub recipe: Option<String>,
    pub out: String,
    pub report: Option<String>,
    pub mode: CompileMode,
    pub update_lock: bool,
}

pub async fn run(args: CompileArgs) -> Result<()> {
    // Load config
    let config = Config::load()?;
    let registry_url = &config.registry.url;

    // Read initial QASM
    let initial_qasm_content = fs::read_to_string(&args.initial_qasm)
        .with_context(|| format!("Failed to read initial QASM file: {}", args.initial_qasm))?;

    // Build compile request
    let mut request = CompileRequest::new(initial_qasm_content).with_mode(args.mode);

    // Process recipe file if provided
    if let Some(recipe_path) = &args.recipe {
        let recipe = load_recipe(recipe_path)?;
        apply_recipe(&mut request, &recipe)?;
    }

    // Process command-line gadget overrides
    for (target, gadget_spec) in &args.gadget_overrides {
        let id = parse_gadget_spec(gadget_spec)?;
        request = request.with_override(
            target.clone(),
            Replacement::Gadget(GadgetRef::from(id)),
        );
    }

    // Process command-line inline QASM overrides
    for (target, qasm_file) in &args.inline_overrides {
        let qasm_content = fs::read_to_string(qasm_file)
            .with_context(|| format!("Failed to read inline QASM file: {}", qasm_file))?;
        request = request.with_override(
            target.clone(),
            Replacement::Inline(InlineQasm { qasm: qasm_content }),
        );
    }

    // Create client
    let project_dir = Path::new(CONFIG_DIR);
    let client = QgcClient::with_config(ClientConfig::new(registry_url), Some(project_dir))?;

    println!("{} Compiling circuit...", "->".cyan());

    // Call compile API
    let response = client.compile(&request).await?;

    // Write output QASM
    fs::write(&args.out, &response.compiled_qasm)
        .with_context(|| format!("Failed to write output QASM: {}", args.out))?;

    println!("{} Wrote compiled QASM to {}", "ok".green(), args.out);

    // Write report if requested
    if let Some(report_path) = &args.report {
        write_report(&response, report_path)?;
        println!("{} Wrote report to {}", "ok".green(), report_path);
    }

    // Always save a copy of the report to work directory
    let report_filename = format!(
        "compile-{}.json",
        Utc::now().format("%Y%m%d-%H%M%S")
    );
    let work_report_path = format!("{}/work/reports/{}", CONFIG_DIR, report_filename);
    write_report(&response, &work_report_path)?;

    // Update lockfile if requested
    if args.update_lock {
        update_lockfile(&response)?;
        println!("{} Updated qgc.lock", "ok".green());
    }

    // Print metrics summary
    print_metrics_summary(&response);

    Ok(())
}

fn load_recipe(path: &str) -> Result<CompileRecipe> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read recipe file: {}", path))?;

    let recipe: CompileRecipe = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse recipe file: {}", path))?;

    Ok(recipe)
}

fn apply_recipe(request: &mut CompileRequest, recipe: &CompileRecipe) -> Result<()> {
    // Apply mode from recipe
    if let Some(mode_str) = &recipe.mode {
        request.mode = mode_str.parse().map_err(|e: String| anyhow::anyhow!(e))?;
    }

    // Apply metrics from recipe
    if !recipe.metrics.is_empty() {
        request.metrics = recipe.metrics.clone();
    }

    // Apply overrides from recipe
    for override_entry in &recipe.gadget_overrides {
        let replacement = match &override_entry.replacement {
            RecipeReplacement::Gadget { gadget, version } => {
                Replacement::Gadget(GadgetRef {
                    name: gadget.clone(),
                    version: version.clone(),
                })
            }
            RecipeReplacement::Inline { qasm } => {
                Replacement::Inline(InlineQasm { qasm: qasm.clone() })
            }
            RecipeReplacement::QasmFile { qasm_file } => {
                let qasm_content = fs::read_to_string(qasm_file)
                    .with_context(|| format!("Failed to read QASM file: {}", qasm_file))?;
                Replacement::Inline(InlineQasm { qasm: qasm_content })
            }
        };

        request.gadget_overrides.push(qgc_lib::GadgetOverride {
            target: override_entry.target.clone(),
            replacement,
        });
    }

    Ok(())
}

fn parse_gadget_spec(spec: &str) -> Result<GadgetId> {
    GadgetId::parse(spec).ok_or_else(|| {
        anyhow::anyhow!(
            "Invalid gadget spec '{}'. Expected format: name@version",
            spec
        )
    })
}

fn write_report(response: &CompileResponse, path: &str) -> Result<()> {
    // Ensure parent directory exists
    if let Some(parent) = Path::new(path).parent() {
        fs::create_dir_all(parent)?;
    }

    let content = serde_json::to_string_pretty(&response.report)
        .context("Failed to serialize report")?;

    fs::write(path, content).with_context(|| format!("Failed to write report: {}", path))?;

    Ok(())
}

fn update_lockfile(response: &CompileResponse) -> Result<()> {
    let mut lockfile = Lockfile::load()?;

    // Add all gadgets used in compilation
    // Note: In a real implementation, we'd get the SHA-256 from the resolve response
    for gadget_name in &response.report.gadgets_used {
        // For now, we'll need to fetch the manifest to get the hash
        // This is a simplified version
        lockfile.set_gadget(
            gadget_name.clone(),
            "latest".to_string(), // In real impl, get actual version
            "".to_string(),       // In real impl, get actual hash
        );
    }

    lockfile.save()?;

    Ok(())
}

fn print_metrics_summary(response: &CompileResponse) {
    let metrics = &response.report.metrics;

    println!();
    println!("{}", "Compilation Metrics".bold());
    println!("{}", "-".repeat(30));

    if let Some(t_count) = metrics.t_count {
        println!("  T-count:    {}", t_count.to_string().cyan());
    }
    if let Some(cnot_count) = metrics.cnot_count {
        println!("  CNOT-count: {}", cnot_count.to_string().cyan());
    }
    if let Some(depth) = metrics.depth {
        println!("  Depth:      {}", depth.to_string().cyan());
    }

    if !response.report.warnings.is_empty() {
        println!();
        println!("{}", "Warnings:".yellow());
        for warning in &response.report.warnings {
            println!("  {} {}", "!".yellow(), warning);
        }
    }

    if !response.report.gadgets_used.is_empty() {
        println!();
        println!("{}", "Gadgets used:".dimmed());
        for gadget in &response.report.gadgets_used {
            println!("  - {}", gadget);
        }
    }
}
