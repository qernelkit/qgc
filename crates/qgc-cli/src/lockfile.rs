use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const LOCKFILE_NAME: &str = "qgc.lock";

/// A locked gadget entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockedGadget {
    pub version: String,
    pub sha256: String,
}

/// The lockfile structure
#[derive(Debug, Serialize, Deserialize)]
pub struct Lockfile {
    pub version: u32,
    #[serde(default)]
    pub gadgets: BTreeMap<String, LockedGadget>,
}

impl Default for Lockfile {
    fn default() -> Self {
        Self {
            version: 1,
            gadgets: BTreeMap::new(),
        }
    }
}

impl Lockfile {
    /// Load lockfile from qgc.lock
    pub fn load() -> Result<Self> {
        let path = Path::new(LOCKFILE_NAME);
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = fs::read_to_string(path).context("Failed to read qgc.lock")?;

        let lockfile: Lockfile = toml::from_str(&content).context("Failed to parse qgc.lock")?;

        Ok(lockfile)
    }

    /// Save lockfile to qgc.lock
    pub fn save(&self) -> Result<()> {
        let header = "# qgc.lock - Auto-generated, do not edit\n";
        let content = toml::to_string_pretty(self).context("Failed to serialize lockfile")?;

        fs::write(LOCKFILE_NAME, format!("{}{}", header, content))
            .context("Failed to write qgc.lock")?;

        Ok(())
    }

    /// Add or update a gadget entry
    pub fn set_gadget(&mut self, name: impl Into<String>, version: String, sha256: String) {
        self.gadgets.insert(
            name.into(),
            LockedGadget { version, sha256 },
        );
    }

}
