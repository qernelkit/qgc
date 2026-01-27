use crate::models::{
    GadgetInterface, GadgetSummary, Hashes, Manifest, MetricsHints,
};
use crate::cache::compute_sha256;

/// Built-in gadget with code
pub struct BuiltinGadget {
    pub manifest: Manifest,
    pub code: &'static str,
}

/// Built-in gadgets for offline development and testing
static BUILTIN_GADGETS: &[(&str, &str, &str, &[&str], u32, u32)] = &[
    (
        "bell-pair",
        "1.0.0",
        "Create an entangled Bell pair |00> + |11>",
        &["entanglement", "basic"],
        2, // input qubits
        2, // output qubits
    ),
    (
        "ghz-state",
        "1.0.0",
        "Create a GHZ state |00...0> + |11...1> across n qubits",
        &["entanglement", "multi-qubit"],
        3,
        3,
    ),
    (
        "phase-kickback",
        "1.0.0",
        "Phase kickback pattern for phase estimation",
        &["phase", "estimation"],
        2,
        2,
    ),
];

/// OpenQASM 3 code for built-in gadgets
fn builtin_code(name: &str) -> &'static str {
    match name {
        "bell-pair" => r#"// Bell pair gadget
// Creates entangled state |00> + |11>
OPENQASM 3.0;
include "stdgates.inc";

gate bell_pair q0, q1 {
    h q0;
    cx q0, q1;
}
"#,
        "ghz-state" => r#"// GHZ state gadget
// Creates |000> + |111> across 3 qubits
OPENQASM 3.0;
include "stdgates.inc";

gate ghz_state q0, q1, q2 {
    h q0;
    cx q0, q1;
    cx q1, q2;
}
"#,
        "phase-kickback" => r#"// Phase kickback gadget
// Applies controlled-U with phase kickback
OPENQASM 3.0;
include "stdgates.inc";

gate phase_kickback control, target {
    h control;
    // Controlled operation placeholder
    cx control, target;
    h control;
}
"#,
        _ => "",
    }
}

/// Get all built-in gadget summaries
pub fn all_summaries() -> Vec<GadgetSummary> {
    BUILTIN_GADGETS
        .iter()
        .map(|(name, version, description, tags, _, _)| GadgetSummary {
            name: (*name).to_string(),
            version: (*version).to_string(),
            description: Some((*description).to_string()),
            tags: tags.iter().map(|t| (*t).to_string()).collect(),
        })
        .collect()
}

/// Get a built-in gadget by name
pub fn get(name: &str) -> Option<BuiltinGadget> {
    BUILTIN_GADGETS
        .iter()
        .find(|(n, _, _, _, _, _)| *n == name)
        .map(|(n, version, description, tags, input_qubits, output_qubits)| {
            let code = builtin_code(n);
            let hash = compute_sha256(code.as_bytes());

            BuiltinGadget {
                manifest: Manifest {
                    name: (*n).to_string(),
                    version: (*version).to_string(),
                    ir: "openqasm3".to_string(),
                    interface: GadgetInterface {
                        input_qubits: *input_qubits,
                        output_qubits: *output_qubits,
                        classical_bits: 0,
                    },
                    depends_on: vec![],
                    metrics_hints: MetricsHints::default(),
                    hashes: Hashes { sha256: hash },
                    description: Some((*description).to_string()),
                    tags: tags.iter().map(|t| (*t).to_string()).collect(),
                },
                code,
            }
        })
}

/// Get manifest for a built-in gadget
pub fn get_manifest(name: &str) -> Option<Manifest> {
    get(name).map(|g| g.manifest)
}

/// Get code for a built-in gadget
pub fn get_code(name: &str) -> Option<&'static str> {
    get(name).map(|g| g.code)
}

/// Check if a gadget name refers to a built-in
pub fn is_builtin(name: &str) -> bool {
    BUILTIN_GADGETS.iter().any(|(n, _, _, _, _, _)| *n == name)
}

/// Search built-in gadgets by query
pub fn search(query: Option<&str>) -> Vec<GadgetSummary> {
    match query {
        Some(q) => {
            let q_lower = q.to_lowercase();
            all_summaries()
                .into_iter()
                .filter(|g| {
                    g.name.to_lowercase().contains(&q_lower)
                        || g.description
                            .as_ref()
                            .map(|d| d.to_lowercase().contains(&q_lower))
                            .unwrap_or(false)
                        || g.tags.iter().any(|t| t.to_lowercase().contains(&q_lower))
                })
                .collect()
        }
        None => all_summaries(),
    }
}
