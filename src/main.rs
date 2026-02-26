use anyhow::{Result, Context};
use std::net::IpAddr;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

#[derive(Debug)]
struct MonitorTarget {
    host: String,
    ip: IpAddr,
    tcp_port: Option<u16>,
}

#[derive(Debug)]
struct MonitoringResult {
    ping_latency: Result<Duration>,
    tcp_alive: Option<Result<bool>>,
}

async fn check_ping(ip: IpAddr) -> Result<Duration> {
    let payload = [0u8; 8];
    // surge-ping 0.8+ 建議直接使用 ping 函式或透過 Client
    let (_packet, latency) = surge_ping::ping(ip, &payload).await
        .context("Ping request failed")?;
    
    Ok(latency)
}

async fn check_tcp(host: &str, port: u16) -> Result<bool> {
    let addr = format!("{}:{}", host, port);
    let connect_timeout = Duration::from_secs(3);
    
    match timeout(connect_timeout, TcpStream::connect(&addr)).await {
        Ok(Ok(_)) => Ok(true),
        Ok(Err(_)) => Ok(false),
        Err(_) => Ok(false), // Timeout
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // 預設監控目標 (P0 階段範例)
    let target = MonitorTarget {
        host: "google.com".to_string(),
        ip: "8.8.8.8".parse()?,
        tcp_port: Some(443),
    };

    let mut interval = tokio::time::interval(Duration::from_secs(60));
    println!("--- Starting Monitoring for {} (Interval: 60s) ---", target.host);

    loop {
        interval.tick().await;
        let now = std::time::SystemTime::now();
        println!("\nCheck triggered at: {:?}", now);

        // 執行檢查並儲存至結構體
        let ping_result = check_ping(target.ip).await;
        let tcp_result = if let Some(port) = target.tcp_port {
            Some(check_tcp(&target.host, port).await)
        } else {
            None
        };

        let result = MonitoringResult {
            ping_latency: ping_result,
            tcp_alive: tcp_result,
        };

        // 顯示結果
        match &result.ping_latency {
            Ok(latency) => println!("ICMP Ping: OK, Latency: {:?}", latency),
            Err(e) => println!("ICMP Ping: FAILED ({})", e),
        }

        if let Some(tcp) = &result.tcp_alive {
            let port = target.tcp_port.unwrap_or(0);
            match tcp {
                Ok(true) => println!("TCP Port {}: OPEN", port),
                Ok(false) => println!("TCP Port {}: CLOSED or TIMEOUT", port),
                Err(e) => println!("TCP Port {}: ERROR ({})", port, e),
            }
        }
    }
}
