//! Shared types and utilities for Garuda Hello.

use serde::{Deserialize, Serialize};
use thiserror::Error;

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

/// Custom Result type for the application
pub type Result<T> = std::result::Result<T, GarudaHelloError>;

/// Main error type for Garuda Hello
#[derive(Error, Debug)]
pub enum GarudaHelloError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("Authentication error: {0}")]
    Auth(String),
    #[error("Device error: {0}")]
    Device(String),
    #[error("Template error: {0}")]
    Template(String),
}

/// Authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub timeout: u64,
    pub max_attempts: u32,
    pub fallback_enabled: bool,
    pub device_preferences: Vec<String>,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            timeout: 30,
            max_attempts: 3,
            fallback_enabled: true,
            device_preferences: vec![],
        }
    }
}

impl AuthConfig {
    pub fn load_or_default() -> Result<Self> {
        // TODO: Load from configuration file
        // For now, return default configuration
        Ok(Self::default())
    }
}

/// Represents a biometric device
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BiometricDevice {
    pub id: String,
    pub name: String,
    pub device_type: BiometricDeviceType,
    pub capabilities: Vec<String>,
    pub is_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BiometricDeviceType {
    Fingerprint,
    Face,
    Iris,
    Voice,
}

impl BiometricDevice {
    /// Discover available biometric devices
    pub async fn discover() -> Result<Vec<Self>> {
        // TODO: Implement actual device discovery
        // For now, return empty list
        Ok(vec![])
    }
}

/// User information for authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub uid: u32,
    pub enrolled_devices: Vec<String>,
}

/// Authentication request
#[derive(Debug, Serialize, Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub device_id: Option<String>,
    pub timeout: Option<u64>,
}

/// Authentication response
#[derive(Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    pub device_used: Option<String>,
}
