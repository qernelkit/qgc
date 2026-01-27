//! QGC Library - Registry client, models, and caching for quantum gadgets
//!
//! This library provides:
//! - HTTP client for interacting with the QGC registry
//! - Models for gadgets, manifests, and compilation
//! - Artifact caching with hash verification
//! - Built-in gadgets for offline development

pub mod builtins;
pub mod cache;
pub mod client;
pub mod error;
pub mod models;

pub use client::{ClientConfig, QgcClient};
pub use error::{QgcError, Result};
pub use models::*;
