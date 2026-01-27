use serde::{Deserialize, Serialize};

/// Unique identifier for a gadget (name + version)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GadgetId {
    pub name: String,
    pub version: String,
}

impl GadgetId {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
        }
    }

    /// Parse from "name@version" format
    pub fn parse(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.splitn(2, '@').collect();
        if parts.len() == 2 {
            Some(Self::new(parts[0], parts[1]))
        } else {
            None
        }
    }

    /// Format as "name@version"
    pub fn to_string_versioned(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }
}

impl std::fmt::Display for GadgetId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}@{}", self.name, self.version)
    }
}

/// Gadget interface specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GadgetInterface {
    pub input_qubits: u32,
    pub output_qubits: u32,
    #[serde(default)]
    pub classical_bits: u32,
}

/// Gadget dependency specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GadgetDependency {
    pub gadget: String,
    pub version_req: String,
}

/// Hints for circuit metrics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MetricsHints {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnot_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<u64>,
}

/// Hash values for artifact verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hashes {
    pub sha256: String,
}

/// Full gadget manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    #[serde(default = "default_ir")]
    pub ir: String,
    pub interface: GadgetInterface,
    #[serde(default)]
    pub depends_on: Vec<GadgetDependency>,
    #[serde(default)]
    pub metrics_hints: MetricsHints,
    pub hashes: Hashes,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_ir() -> String {
    "openqasm3".to_string()
}

impl Manifest {
    pub fn id(&self) -> GadgetId {
        GadgetId::new(&self.name, &self.version)
    }
}

/// Summary of a gadget for search results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GadgetSummary {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

impl GadgetSummary {
    pub fn id(&self) -> GadgetId {
        GadgetId::new(&self.name, &self.version)
    }
}
