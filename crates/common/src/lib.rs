//! Shared types and utilities for Garuda Hello.

pub const PROJECT_NAME: &str = "garuda-hello";

#[derive(Debug, Clone)]
pub struct VersionInfo {
    pub version: &'static str,
}

impl VersionInfo {
    pub const fn new() -> Self {
        Self { version: env!("CARGO_PKG_VERSION") }
    }
}
