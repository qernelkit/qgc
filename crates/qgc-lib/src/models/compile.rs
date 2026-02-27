use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

use super::GadgetId;

/// Compilation mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CompileMode {
    #[default]
    Baseline,
    Optimize,
}

impl std::str::FromStr for CompileMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "baseline" => Ok(CompileMode::Baseline),
            "optimize" => Ok(CompileMode::Optimize),
            _ => Err(format!("Invalid compile mode: {}", s)),
        }
    }
}

/// Reference to a gadget (by ID)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GadgetRef {
    pub name: String,
    pub version: String,
}

impl From<GadgetId> for GadgetRef {
    fn from(id: GadgetId) -> Self {
        Self {
            name: id.name,
            version: id.version,
        }
    }
}

/// Inline OpenQASM replacement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InlineQasm {
    pub qasm: String,
}

/// Gadget override - either a registry gadget or inline QASM
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Replacement {
    Gadget(GadgetRef),
    Inline(InlineQasm),
}

/// A single gadget override in a compile request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GadgetOverride {
    pub target: String,
    pub replacement: Replacement,
}

/// Compilation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileRequest {
    pub initial_qasm: String,
    #[serde(default)]
    pub gadget_overrides: Vec<GadgetOverride>,
    #[serde(default)]
    pub mode: CompileMode,
    #[serde(default)]
    pub metrics: Vec<String>,
}

impl CompileRequest {
    pub fn new(initial_qasm: impl Into<String>) -> Self {
        Self {
            initial_qasm: initial_qasm.into(),
            gadget_overrides: Vec::new(),
            mode: CompileMode::default(),
            metrics: vec!["t_count".into(), "cnot_count".into(), "depth".into()],
        }
    }

    pub fn with_mode(mut self, mode: CompileMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_override(mut self, target: impl Into<String>, replacement: Replacement) -> Self {
        self.gadget_overrides.push(GadgetOverride {
            target: target.into(),
            replacement,
        });
        self
    }

    pub fn with_gadget_override(self, target: impl Into<String>, gadget: GadgetId) -> Self {
        self.with_override(target, Replacement::Gadget(gadget.into()))
    }

    pub fn with_inline_override(self, target: impl Into<String>, qasm: impl Into<String>) -> Self {
        self.with_override(target, Replacement::Inline(InlineQasm { qasm: qasm.into() }))
    }
}

/// Metrics from compilation
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompileMetrics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnot_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<u64>,
}

/// Compilation report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileReport {
    pub metrics: CompileMetrics,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub gadgets_used: Vec<String>,
}

/// Provenance information for compiled output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provenance {
    pub registry_url: String,
    pub compiled_at: DateTime<Utc>,
    pub compiler_version: String,
}

/// Compilation response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileResponse {
    pub compiled_qasm: String,
    pub report: CompileReport,
    pub provenance: Provenance,
}

/// Resolve request - for dependency resolution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveRequest {
    pub gadgets: Vec<GadgetRef>,
}

/// Resolved gadget with full details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedGadget {
    pub name: String,
    pub version: String,
    pub sha256: String,
}

/// Resolve response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveResponse {
    pub resolved: Vec<ResolvedGadget>,
}

// ============================================================================
// Ingest models
// ============================================================================

/// Ingest request - flexible input formats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestRequest {
    /// Direct QASM string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qasm: Option<String>,

    /// Freeform metadata to accompany QASM
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,

    /// Full JSON blob with embedded QASM
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blob: Option<serde_json::Value>,

    /// Dot-notation path to QASM field in blob (e.g., "circuit.qasm")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qasm_path: Option<String>,
}

impl IngestRequest {
    /// Create request with direct QASM
    pub fn from_qasm(qasm: impl Into<String>) -> Self {
        Self {
            qasm: Some(qasm.into()),
            metadata: None,
            blob: None,
            qasm_path: None,
        }
    }

    /// Create request with QASM and metadata
    pub fn from_qasm_with_metadata(qasm: impl Into<String>, metadata: serde_json::Value) -> Self {
        Self {
            qasm: Some(qasm.into()),
            metadata: Some(metadata),
            blob: None,
            qasm_path: None,
        }
    }

    /// Create request from JSON blob with embedded QASM
    pub fn from_blob(blob: serde_json::Value) -> Self {
        Self {
            qasm: None,
            metadata: None,
            blob: Some(blob),
            qasm_path: None,
        }
    }

    /// Add path hint for finding QASM in blob
    pub fn with_qasm_path(mut self, path: impl Into<String>) -> Self {
        self.qasm_path = Some(path.into());
        self
    }
}

/// Ingest response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestResponse {
    pub success: bool,
    pub gadget_id: String,
    pub manifest: super::Manifest,
    pub storage_path: String,
    pub ai_extraction: serde_json::Value,
    pub input_mode: String,
}
