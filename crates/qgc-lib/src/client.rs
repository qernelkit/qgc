use std::path::{Path, PathBuf};

use crate::builtins;
use crate::cache::ArtifactCache;
use crate::error::{QgcError, Result};
use crate::models::{
    CompileRequest, CompileResponse, GadgetId, GadgetSummary, Manifest,
    ResolveRequest, ResolveResponse, IngestRequest, IngestResponse,
};

/// Client configuration
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub registry_url: String,
    pub timeout_secs: u64,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            registry_url: "https://zoo.qernel.co/gadgets".to_string(),
            timeout_secs: 30,
        }
    }
}

impl ClientConfig {
    pub fn new(registry_url: impl Into<String>) -> Self {
        Self {
            registry_url: registry_url.into(),
            ..Default::default()
        }
    }
}

/// QGC HTTP client for registry operations
pub struct QgcClient {
    http: reqwest::Client,
    config: ClientConfig,
    cache: ArtifactCache,
    project_dir: Option<PathBuf>,
}

impl QgcClient {
    /// Create a new client with default configuration
    pub fn new() -> Result<Self> {
        Self::with_config(ClientConfig::default(), None)
    }

    /// Create a new client with custom configuration
    pub fn with_config(config: ClientConfig, project_dir: Option<&Path>) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()
            .map_err(QgcError::Http)?;

        let cache = ArtifactCache::new(project_dir);

        Ok(Self {
            http,
            config,
            cache,
            project_dir: project_dir.map(|p| p.to_path_buf()),
        })
    }

    /// Get the registry URL
    pub fn registry_url(&self) -> &str {
        &self.config.registry_url
    }

    /// Get the project directory
    pub fn project_dir(&self) -> Option<&Path> {
        self.project_dir.as_deref()
    }

    /// Search for gadgets
    pub async fn search(&self, query: Option<&str>) -> Result<Vec<GadgetSummary>> {
        // First, get built-in gadgets
        let mut results = builtins::search(query);

        // Then try to get from registry
        let url = match query {
            Some(q) => format!("{}?q={}", self.config.registry_url, urlencoding(q)),
            None => self.config.registry_url.clone(),
        };

        match self.http.get(&url).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    if let Ok(registry_results) = response.json::<Vec<GadgetSummary>>().await {
                        // Merge registry results, avoiding duplicates
                        for gadget in registry_results {
                            if !results.iter().any(|g| g.name == gadget.name) {
                                results.push(gadget);
                            }
                        }
                    }
                }
            }
            Err(_) => {
                // Registry unavailable, return builtins only
            }
        }

        Ok(results)
    }

    /// Get the manifest for a specific gadget
    pub async fn get_manifest(&self, id: &GadgetId) -> Result<Manifest> {
        // Check builtins first
        if let Some(manifest) = builtins::get_manifest(&id.name) {
            if manifest.version == id.version {
                return Ok(manifest);
            }
        }

        // Try registry
        let url = format!("{}/{}/{}", self.config.registry_url, id.name, id.version);

        let response = self.http.get(&url).send().await?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(QgcError::NotFound(id.to_string()));
        }

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(QgcError::Registry { status, message });
        }

        let manifest = response.json::<Manifest>().await?;
        Ok(manifest)
    }

    /// Get manifest by name only (returns latest version)
    pub async fn get_manifest_by_name(&self, name: &str) -> Result<Manifest> {
        // Check builtins first
        if let Some(manifest) = builtins::get_manifest(name) {
            return Ok(manifest);
        }

        // Try registry (latest version)
        let url = format!("{}/{}", self.config.registry_url, name);

        let response = self.http.get(&url).send().await?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(QgcError::NotFound(name.to_string()));
        }

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(QgcError::Registry { status, message });
        }

        let manifest = response.json::<Manifest>().await?;
        Ok(manifest)
    }

    /// Download the OpenQASM 3 artifact for a gadget
    pub async fn download_artifact(&self, id: &GadgetId, hash: &str) -> Result<Vec<u8>> {
        // Check builtins first
        if let Some(builtin) = builtins::get(&id.name) {
            if builtin.manifest.version == id.version {
                return Ok(builtin.code.as_bytes().to_vec());
            }
        }

        // Check cache
        if let Some(data) = self.cache.get(id, hash).await? {
            return Ok(data);
        }

        // Download from registry
        let url = format!(
            "{}/{}/{}/artifact",
            self.config.registry_url, id.name, id.version
        );

        let response = self.http.get(&url).send().await?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(QgcError::NotFound(id.to_string()));
        }

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(QgcError::Registry { status, message });
        }

        let data = response.bytes().await?.to_vec();

        // Cache the artifact
        self.cache.put(id, hash, &data).await?;

        Ok(data)
    }

    /// Compile a circuit with gadget overrides
    pub async fn compile(&self, request: &CompileRequest) -> Result<CompileResponse> {
        let url = format!(
            "{}/compile",
            self.config.registry_url.trim_end_matches("/gadgets")
        );

        let response = self.http.post(&url).json(request).send().await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(QgcError::CompileFailed(format!(
                "Server returned {}: {}",
                status, message
            )));
        }

        let compile_response = response.json::<CompileResponse>().await?;
        Ok(compile_response)
    }

    /// Resolve gadget dependencies
    pub async fn resolve(&self, request: &ResolveRequest) -> Result<ResolveResponse> {
        let url = format!(
            "{}/resolve",
            self.config.registry_url.trim_end_matches("/gadgets")
        );

        let response = self.http.post(&url).json(request).send().await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(QgcError::Registry { status, message });
        }

        let resolve_response = response.json::<ResolveResponse>().await?;
        Ok(resolve_response)
    }

    /// Ingest a gadget from QASM and/or metadata
    pub async fn ingest(&self, request: &IngestRequest) -> Result<IngestResponse> {
        let url = format!(
            "{}/ingest",
            self.config.registry_url.trim_end_matches("/gadgets")
        );

        let response = self.http.post(&url).json(request).send().await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let message = response.text().await.unwrap_or_default();
            return Err(QgcError::Registry { status, message });
        }

        let ingest_response = response.json::<IngestResponse>().await?;
        Ok(ingest_response)
    }

    /// Get access to the artifact cache
    pub fn cache(&self) -> &ArtifactCache {
        &self.cache
    }
}

impl Default for QgcClient {
    fn default() -> Self {
        Self::new().expect("Failed to create default QgcClient")
    }
}

/// Simple URL encoding for query parameters
fn urlencoding(s: &str) -> String {
    let mut encoded = String::new();
    for c in s.chars() {
        match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => {
                encoded.push(c);
            }
            ' ' => encoded.push_str("%20"),
            _ => {
                for byte in c.to_string().as_bytes() {
                    encoded.push_str(&format!("%{:02X}", byte));
                }
            }
        }
    }
    encoded
}
