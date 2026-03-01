use anyhow::{Result, Context};
use std::net::IpAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;
use crate::domain::Connectivity;

pub mod config;
pub mod metrics;
pub struct RealNetwork {
    http_client: reqwest::Client,
}

impl Default for RealNetwork {
    fn default() -> Self {
        Self {
            http_client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .expect("Failed to build HTTP client"),
        }
    }
}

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

    async fn check_http(&self, url: &str) -> Result<u16> {
        let response = self.http_client.get(url).send().await
            .context("HTTP request failed")?;
        Ok(response.status().as_u16())
    }
}

#[async_trait::async_trait]
impl crate::domain::Notification for RealNetwork {
    async fn send_alert(&self, webhook_url: &str, message: &str) -> Result<()> {
        let payload = serde_json::json!({
            "content": message
        });
        
        self.http_client.post(webhook_url)
            .json(&payload)
            .send()
            .await
            .context("Failed to send alert via webhook")?;
        
        Ok(())
    }
}
