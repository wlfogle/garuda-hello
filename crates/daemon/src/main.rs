use garuda_hello_common::{AuthConfig, BiometricDevice, Result};
use std::env;
use tokio::net::UnixListener;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    info!("Starting Garuda Hello daemon");
    
    // Load configuration
    let config = AuthConfig::load_or_default()?;
    info!("Loaded configuration");
    
    // Initialize biometric devices
    let devices = BiometricDevice::discover().await?;
    info!("Discovered {} biometric devices", devices.len());
    
    // Set up Unix socket for IPC
    let socket_path = "/run/garuda-hello/daemon.sock";
    std::fs::create_dir_all("/run/garuda-hello")?;
    
    // Remove existing socket if present
    if std::fs::metadata(socket_path).is_ok() {
        std::fs::remove_file(socket_path)?;
    }
    
    let listener = UnixListener::bind(socket_path)?;
    info!("Daemon listening on {}", socket_path);
    
    // Main event loop
    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                tokio::spawn(handle_client(stream, devices.clone(), config.clone()));
            }
            Err(e) => {
                error!("Failed to accept client connection: {}", e);
            }
        }
    }
}

async fn handle_client(
    stream: tokio::net::UnixStream,
    devices: Vec<BiometricDevice>,
    config: AuthConfig,
) -> Result<()> {
    info!("New client connected");
    // TODO: Implement client message handling
    // This will handle authentication requests, enrollment, etc.
    Ok(())
}