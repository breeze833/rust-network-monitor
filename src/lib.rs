use anyhow::{Result, Context};
pub use std::net::IpAddr;
pub use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

// 修正：只有在測試模式下才引用 automock
#[cfg(test)]
use mockall::automock;

#[derive(Debug, Clone)]
pub struct MonitorTarget {
    pub host: String,
    pub ip: IpAddr,
    pub tcp_port: Option<u16>,
}

#[derive(Debug)]
pub struct MonitoringResult {
    pub ping_latency: Result<Duration>,
    pub tcp_alive: Option<Result<bool>>,
}

// 1. 定義介面，供正式與測試環境替換
// 使用 cfg_attr 確保只有測試時才生成 Mock 物件
#[cfg_attr(test, automock)]
#[async_trait::async_trait]
pub trait Connectivity: Send + Sync {
    async fn ping(&self, ip: IpAddr) -> Result<Duration>;
    async fn check_tcp(&self, host: &str, port: u16) -> Result<bool>;
}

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

// 2. 核心監測邏輯與網路操作分離 (公開給 main.rs 使用)
pub async fn run_check<C: Connectivity>(target: &MonitorTarget, checker: &C) -> MonitoringResult {
    let ping_result = checker.ping(target.ip).await;
    let tcp_result = if let Some(port) = target.tcp_port {
        Some(checker.check_tcp(&target.host, port).await)
    } else {
        None
    };

    MonitoringResult {
        ping_latency: ping_result,
        tcp_alive: tcp_result,
    }
}

// 3. 全自動測試區塊 (只會在測試時編譯)
#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn test_tcp_success() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        
        let checker = RealNetwork;
        let res = checker.check_tcp("127.0.0.1", port).await.unwrap();
        assert!(res);
    }

    #[tokio::test]
    async fn test_tcp_fail() {
        let checker = RealNetwork;
        let res = checker.check_tcp("127.0.0.1", 1).await.unwrap();
        assert!(!res);
    }

    #[tokio::test]
    async fn test_logic_with_mock_ping() {
        let mut mock = MockConnectivity::new();
        
        mock.expect_ping()
            .returning(|_| Ok(Duration::from_millis(15)));
        mock.expect_check_tcp()
            .returning(|_, _| Ok(false));

        let target = MonitorTarget {
            host: "test.host".to_string(),
            ip: "127.0.0.1".parse().unwrap(),
            tcp_port: Some(80),
        };

        let result = run_check(&target, &mock).await;
        
        assert!(result.ping_latency.is_ok());
        assert_eq!(result.ping_latency.unwrap(), Duration::from_millis(15));
        assert_eq!(result.tcp_alive.unwrap().unwrap(), false);
    }
}
