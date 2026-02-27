use anyhow::Result;
use clap::{Parser, Subcommand};

mod cmd;
mod config;
mod lockfile;

use qgc_lib::CompileMode;

#[derive(Parser)]
#[command(name = "qgc")]
#[command(about = "Quantum Gadget CLI - inject verified quantum primitives into your code")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize qgc in the current project
    Init,

    /// Search available quantum gadgets from the registry
    Search {
        /// Search query (optional, lists all if omitted)
        query: Option<String>,
    },

    /// Show details and code for a specific gadget
    Show {
        /// Name of the gadget to display
        name: String,
    },

    /// Add a quantum gadget to your code
    Add {
        /// Name of the gadget to add
        name: String,

        /// Target file to inject the gadget into
        #[arg(short, long)]
        file: Option<String>,
    },

    /// Show installed gadgets in this project
    Status,

    /// Set or view configuration
    Config {
        /// Config key to get/set (e.g., "registry.url")
        key: Option<String>,

        /// Value to set (if omitted, displays current value)
        value: Option<String>,
    },

    /// Ingest a gadget from QASM and/or metadata
    Ingest {
        /// Path to OpenQASM file
        #[arg(long = "qasm")]
        qasm_file: Option<String>,

        /// Path to metadata JSON file (freeform)
        #[arg(long = "metadata")]
        metadata_file: Option<String>,

        /// Path to JSON blob file containing embedded QASM
        #[arg(long = "json-blob")]
        json_blob: Option<String>,

        /// Dot-notation path to QASM field within blob (e.g., "circuit.qasm")
        #[arg(long = "qasm-path")]
        qasm_path: Option<String>,
    },

    /// Open a gadget in the beam playground for visualization
    Viz {
        /// Name of the gadget to visualize
        name: String,

        /// Gadget version (default: latest)
        #[arg(long)]
        version: Option<String>,

        /// Backend port (default: 8765)
        #[arg(long, default_value = "8765")]
        port: u16,
    },

    /// Compile a quantum circuit with gadget overrides
    Compile {
        /// Input OpenQASM 3 file
        #[arg(long = "initial-qasm", required = true)]
        initial_qasm: String,

        /// Registry gadget override: target=name@version (can be repeated)
        #[arg(long = "gadget-to-use", value_name = "TARGET=GADGET")]
        gadget_to_use: Vec<String>,

        /// Inline QASM override: target=file.qasm (can be repeated)
        #[arg(long = "gadget-to-use-qasm", value_name = "TARGET=FILE")]
        gadget_to_use_qasm: Vec<String>,

        /// Recipe file (JSON) with compilation settings
        #[arg(long)]
        recipe: Option<String>,

        /// Output compiled OpenQASM 3 file
        #[arg(long, short, required = true)]
        out: String,

        /// Output metrics report (JSON)
        #[arg(long)]
        report: Option<String>,

        /// Compilation mode
        #[arg(long, default_value = "baseline")]
        mode: String,

        /// Update qgc.lock with used gadgets
        #[arg(long = "lock")]
        update_lock: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => cmd::init::run().await,
        Commands::Search { query } => cmd::search::run(query.as_deref()).await,
        Commands::Show { name } => cmd::show::run(&name).await,
        Commands::Add { name, file } => cmd::add::run(&name, file.as_deref()).await,
        Commands::Status => cmd::status::run().await,
        Commands::Config { key, value } => {
            cmd::config::run(key.as_deref(), value.as_deref()).await
        }
        Commands::Viz {
            name,
            version,
            port,
        } => cmd::viz::run(&name, version.as_deref(), port).await,
        Commands::Ingest {
            qasm_file,
            metadata_file,
            json_blob,
            qasm_path,
        } => {
            cmd::ingest::run(cmd::ingest::IngestArgs {
                qasm_file,
                metadata_file,
                json_blob,
                qasm_path,
            })
            .await
        }
        Commands::Compile {
            initial_qasm,
            gadget_to_use,
            gadget_to_use_qasm,
            recipe,
            out,
            report,
            mode,
            update_lock,
        } => {
            // Parse gadget overrides (target=gadget@version)
            let gadget_overrides: Vec<(String, String)> = gadget_to_use
                .into_iter()
                .filter_map(|s| {
                    let parts: Vec<&str> = s.splitn(2, '=').collect();
                    if parts.len() == 2 {
                        Some((parts[0].to_string(), parts[1].to_string()))
                    } else {
                        eprintln!("Warning: Invalid gadget override format: {}", s);
                        None
                    }
                })
                .collect();

            // Parse inline overrides (target=file.qasm)
            let inline_overrides: Vec<(String, String)> = gadget_to_use_qasm
                .into_iter()
                .filter_map(|s| {
                    let parts: Vec<&str> = s.splitn(2, '=').collect();
                    if parts.len() == 2 {
                        Some((parts[0].to_string(), parts[1].to_string()))
                    } else {
                        eprintln!("Warning: Invalid inline override format: {}", s);
                        None
                    }
                })
                .collect();

            // Parse compile mode
            let compile_mode: CompileMode = mode.parse().map_err(|e: String| anyhow::anyhow!(e))?;

            cmd::compile::run(cmd::compile::CompileArgs {
                initial_qasm,
                gadget_overrides,
                inline_overrides,
                recipe,
                out,
                report,
                mode: compile_mode,
                update_lock,
            })
            .await
        }
    }
}
