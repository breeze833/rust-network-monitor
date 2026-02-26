use anyhow::{Result, Context};
use std::net::IpAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use crate::domain::Connectivity;

pub struct RealNetwork;

#[async_trait::async_trait]
impl Connectivity for RealNetwork {
    async fn ping(&self, ip: IpAddr) -> Result<Duration> {
        let payload = [0u8; 8];
        let (_packet, latency) = surge_ping::ping(ip, &payload).await
            .context("Ping request failed")?;
        Ok(latency)
    }

    async fn check_tcp(&self, host: &str, port: u16) -> Result<bool> {
        let addr = format!("{}:{}", host, port);
        let connect_timeout = Duration::from_secs(3);
        
        match timeout(connect_timeout, TcpStream::connect(&addr)).await {
            Ok(Ok(_)) => Ok(true),
            Ok(Err(_)) => Ok(false),
            Err(_) => Ok(false), // Timeout
        }
    }
}
