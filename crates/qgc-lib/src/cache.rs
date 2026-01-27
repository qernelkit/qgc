use std::path::{Path, PathBuf};
use sha2::{Sha256, Digest};
use tokio::fs;

use crate::error::{QgcError, Result};
use crate::models::GadgetId;

/// Artifact cache for downloaded gadgets
pub struct ArtifactCache {
    /// Project-local cache directory (.qgc/cache/artifacts)
    project_cache: Option<PathBuf>,
    /// Global cache directory (~/.qgc/cache/artifacts)
    global_cache: PathBuf,
}

impl ArtifactCache {
    /// Create a new cache instance
    pub fn new(project_dir: Option<&Path>) -> Self {
        let global_cache = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".qgc")
            .join("cache")
            .join("artifacts");

        let project_cache = project_dir.map(|p| p.join("cache").join("artifacts"));

        Self {
            project_cache,
            global_cache,
        }
    }

    /// Get the cache path for an artifact
    fn cache_path(&self, id: &GadgetId, hash: &str) -> PathBuf {
        let hash_prefix = &hash[..2.min(hash.len())];
        let filename = format!("{}-{}-{}", id.name, id.version, hash);

        // Prefer project cache if available
        if let Some(ref project_cache) = self.project_cache {
            project_cache.join(hash_prefix).join(&filename)
        } else {
            self.global_cache.join(hash_prefix).join(&filename)
        }
    }

    /// Check if an artifact is cached and return its contents if hash matches
    pub async fn get(&self, id: &GadgetId, expected_hash: &str) -> Result<Option<Vec<u8>>> {
        let path = self.cache_path(id, expected_hash);

        if !path.exists() {
            // Also check global cache if we have a project cache
            if self.project_cache.is_some() {
                let hash_prefix = &expected_hash[..2.min(expected_hash.len())];
                let filename = format!("{}-{}-{}", id.name, id.version, expected_hash);
                let global_path = self.global_cache.join(hash_prefix).join(&filename);

                if global_path.exists() {
                    let data = fs::read(&global_path).await?;
                    let actual_hash = compute_sha256(&data);

                    if actual_hash == expected_hash {
                        return Ok(Some(data));
                    }
                }
            }

            return Ok(None);
        }

        let data = fs::read(&path).await?;
        let actual_hash = compute_sha256(&data);

        if actual_hash != expected_hash {
            // Hash mismatch - remove corrupted cache entry
            let _ = fs::remove_file(&path).await;
            return Err(QgcError::HashMismatch {
                expected: expected_hash.to_string(),
                actual: actual_hash,
            });
        }

        Ok(Some(data))
    }

    /// Store an artifact in the cache after verifying its hash
    pub async fn put(&self, id: &GadgetId, expected_hash: &str, data: &[u8]) -> Result<()> {
        let actual_hash = compute_sha256(data);

        if actual_hash != expected_hash {
            return Err(QgcError::HashMismatch {
                expected: expected_hash.to_string(),
                actual: actual_hash,
            });
        }

        let path = self.cache_path(id, expected_hash);

        // Create parent directories
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await?;
        }

        fs::write(&path, data).await?;
        Ok(())
    }

    /// Remove an artifact from the cache
    pub async fn remove(&self, id: &GadgetId, hash: &str) -> Result<()> {
        let path = self.cache_path(id, hash);
        if path.exists() {
            fs::remove_file(&path).await?;
        }
        Ok(())
    }

    /// Clear all cached artifacts
    pub async fn clear(&self) -> Result<()> {
        if let Some(ref project_cache) = self.project_cache {
            if project_cache.exists() {
                fs::remove_dir_all(project_cache).await?;
            }
        }
        Ok(())
    }
}

/// Compute SHA-256 hash of data and return as hex string
pub fn compute_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_sha256() {
        let hash = compute_sha256(b"hello world");
        assert_eq!(
            hash,
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
    }
}
