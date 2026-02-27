use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use colored::Colorize;
use serde::Deserialize;

/// Default install location for the beam distribution.
fn beam_install_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".qgc").join("beam"))
}

/// Resolve the beam launcher script. Search order:
/// 1. `BEAM_PATH` env var (explicit override)
/// 2. `~/.qgc/beam/beam` (installed distribution)
/// 3. If the dist tarball exists, extract it to `~/.qgc/beam/` and use that
fn resolve_beam() -> Result<PathBuf> {
    // 1. Explicit override
    if let Ok(p) = std::env::var("BEAM_PATH") {
        let path = PathBuf::from(&p);
        if path.exists() {
            return Ok(path);
        }
        eprintln!(
            "{} BEAM_PATH={} does not exist, trying other locations...",
            "warn:".yellow(),
            p
        );
    }

    let install_dir = beam_install_dir()
        .ok_or_else(|| anyhow::anyhow!("cannot determine home directory"))?;
    let beam_script = install_dir.join("beam");

    // 2. Already extracted
    if beam_script.exists() {
        return Ok(beam_script);
    }

    // 3. Extract from dist tarball
    let tarball = find_dist_tarball();
    match tarball {
        Some(tar) => {
            eprintln!(
                "{} Extracting beam from {}...",
                "qgc:".bold(),
                tar.display()
            );
            extract_beam(&tar, &install_dir)?;
            if beam_script.exists() {
                return Ok(beam_script);
            }
            bail!("Extraction succeeded but beam script not found at {}", beam_script.display());
        }
        None => {
            bail!(
                "beam not found.\n\
                 Set BEAM_PATH to the beam script, or place the beam distribution tarball\n\
                 in a known location."
            );
        }
    }
}

/// Look for the dist tarball in known dev locations.
fn find_dist_tarball() -> Option<PathBuf> {
    // Check BEAM_DIST env first
    if let Ok(p) = std::env::var("BEAM_DIST") {
        let path = PathBuf::from(&p);
        if path.exists() {
            return Some(path);
        }
    }

    // Platform-specific tarball name
    let tarball_name = if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") {
        "beam-darwin-arm64.tar.gz"
    } else if cfg!(target_os = "macos") && cfg!(target_arch = "x86_64") {
        "beam-darwin-x64.tar.gz"
    } else if cfg!(target_os = "linux") && cfg!(target_arch = "x86_64") {
        "beam-linux-x64.tar.gz"
    } else {
        return None;
    };

    // Check via QGC_BUNDLE_DIR env
    if let Ok(bundle) = std::env::var("QGC_BUNDLE_DIR") {
        let p = PathBuf::from(&bundle).join("dist/qgc").join(tarball_name);
        if p.exists() {
            return Some(p);
        }
    }

    // Known dev locations — repos are siblings under Roottop/:
    //   quantumgadgetcatalog/qgc/crates/qgc-cli  (CARGO_MANIFEST_DIR)
    //   qernel-bundle/dist/qgc/                   (tarball)
    let candidates: Vec<PathBuf> = vec![
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../qernel-bundle/dist/qgc")
            .join(tarball_name),
    ];

    candidates.into_iter().find(|p| p.exists())
}

/// Extract the beam tarball into `dest`, stripping the top-level directory.
fn extract_beam(tarball: &Path, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)
        .with_context(|| format!("failed to create {}", dest.display()))?;

    let status = Command::new("tar")
        .arg("xzf")
        .arg(tarball)
        .arg("--strip-components=1")
        .arg("-C")
        .arg(dest)
        .status()
        .context("failed to run tar")?;

    if !status.success() {
        bail!("tar extraction failed with {}", status);
    }

    // Make beam script executable
    let beam_script = dest.join("beam");
    if beam_script.exists() {
        Command::new("chmod").arg("+x").arg(&beam_script).status().ok();
    }

    eprintln!("{} Beam installed to {}", "qgc:".bold(), dest.display());
    Ok(())
}

#[derive(Deserialize)]
struct CatalogLoadResponse {
    ok: Option<bool>,
    gadget: Option<String>,
    version: Option<String>,
    #[serde(rename = "mainFile")]
    main_file: Option<String>,
    error: Option<String>,
}

fn health_url(port: u16) -> String {
    format!("http://127.0.0.1:{}/health", port)
}

fn catalog_load_url(port: u16) -> String {
    format!("http://127.0.0.1:{}/catalog/load", port)
}

pub async fn run(name: &str, version: Option<&str>, port: u16) -> Result<()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;

    // 1. Check if backend is already running
    let backend_up = client.get(health_url(port)).send().await.is_ok();

    if !backend_up {
        // 2. Resolve beam (extract from dist if needed)
        let beam_path = resolve_beam()?;

        eprintln!(
            "{} Starting beam from {}...",
            "qgc:".bold(),
            beam_path.display()
        );

        let mut cmd = Command::new(&beam_path);
        cmd.arg("--port").arg(port.to_string());

        // Propagate QGC_SERVER_URL if set
        if let Ok(url) = std::env::var("QGC_SERVER_URL") {
            cmd.env("QGC_SERVER_URL", &url);
        }

        // Spawn detached — beam manages its own lifecycle
        cmd.stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .with_context(|| format!("failed to launch beam at {}", beam_path.display()))?;

        // 3. Poll health up to 30s
        eprint!("{} Waiting for backend", "qgc:".bold());
        let mut ready = false;
        for _ in 0..30 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            if client.get(health_url(port)).send().await.is_ok() {
                ready = true;
                break;
            }
            eprint!(".");
        }
        eprintln!();

        if !ready {
            bail!("Backend did not respond after 30s on port {}", port);
        }
    }

    // 4. POST /catalog/load with retry loop (Electron WS may not be connected yet)
    let mut body = serde_json::json!({"name": name});
    if let Some(v) = version {
        body["version"] = serde_json::Value::String(v.to_string());
    }

    let max_attempts = 15;
    let mut last_error = String::new();

    for attempt in 1..=max_attempts {
        match client
            .post(catalog_load_url(port))
            .json(&body)
            .send()
            .await
        {
            Ok(resp) => {
                let status = resp.status();
                let text = resp.text().await.unwrap_or_default();

                if status.is_success() {
                    let parsed: CatalogLoadResponse =
                        serde_json::from_str(&text).unwrap_or(CatalogLoadResponse {
                            ok: None,
                            gadget: None,
                            version: None,
                            main_file: None,
                            error: Some(text.clone()),
                        });

                    if parsed.ok == Some(true) {
                        let gadget = parsed.gadget.as_deref().unwrap_or(name);
                        let ver = parsed.version.as_deref().unwrap_or("latest");
                        let file = parsed.main_file.as_deref().unwrap_or("unknown");
                        println!(
                            "{} {}@{} -> {}",
                            "Loaded".green().bold(),
                            gadget.cyan(),
                            ver,
                            file
                        );
                        return Ok(());
                    }

                    last_error = parsed.error.unwrap_or(text);
                } else if status.as_u16() == 503 {
                    // No WS sessions yet — Electron hasn't connected, retry
                    if attempt < max_attempts {
                        eprint!(
                            "\r{} Waiting for app connection ({}/{})...  ",
                            "qgc:".bold(),
                            attempt,
                            max_attempts
                        );
                        tokio::time::sleep(Duration::from_secs(1)).await;
                        continue;
                    }
                    last_error = format!("503: {}", text);
                } else {
                    last_error = format!("{}: {}", status, text);
                }
            }
            Err(e) => {
                last_error = e.to_string();
            }
        }

        if attempt < max_attempts {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    bail!(
        "Failed to load gadget '{}' after {} attempts: {}",
        name,
        max_attempts,
        last_error
    );
}
