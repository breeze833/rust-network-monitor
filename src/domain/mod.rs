use anyhow::Result;
use std::net::IpAddr;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct MonitorTarget {
    pub host: String,
    pub ip: IpAddr,
    pub tcp_port: Option<u16>,
    pub http_url: Option<String>,
    pub webhook_url: Option<String>,
}

#[derive(Debug)]
pub struct MonitoringResult {
    pub ping_latency: Result<Duration>,
    pub tcp_alive: Option<Result<bool>>,
    pub http_status: Option<Result<u16>>,
}

// 介面 (Output Ports)：定義系統需要外部做什麼
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait Connectivity: Send + Sync {
    async fn ping(&self, ip: IpAddr) -> Result<Duration>;
    async fn check_tcp(&self, host: &str, port: u16) -> Result<bool>;
    async fn check_http(&self, url: &str) -> Result<u16>;
}

#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait Notification: Send + Sync {
    async fn send_alert(&self, webhook_url: &str, message: &str) -> Result<()>;
}
