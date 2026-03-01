use anyhow::{Result, Context};
use std::time::{Duration, SystemTime};
use rust_monitor::{MonitorUseCase, RealNetwork};
use rust_monitor::infrastructure::config::load_config;

#[tokio::main]
async fn main() -> Result<()> {
    // 從 config.json 載入目標
    let config_path = "config.json";
    let targets = load_config(config_path)
        .await
        .with_context(|| format!("Failed to load config from {}", config_path))?;

    // Infrastructure: 使用實際的網路實作
    let checker = RealNetwork::default();
    
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    println!("--- Starting Monitoring (Clean Arch) with {} targets ---", targets.len());

    loop {
        interval.tick().await;
        let now = SystemTime::now();
        println!("\nCheck triggered at: {:?}", now);

        for target in &targets {
            println!("\nTarget: {} ({})", target.host, target.ip);
            
            // Use Case: 執行監控邏輯
            let result = MonitorUseCase::run_check(target, &checker).await;

            // 呈現層：負責輸出結果
            match &result.ping_latency {
                Ok(latency) => println!("  ICMP Ping  : OK, Latency: {:?}", latency),
                Err(e) => println!("  ICMP Ping  : FAILED ({})", e),
            }

            if let Some(tcp) = &result.tcp_alive {
                let port = target.tcp_port.unwrap_or(0);
                match tcp {
                    Ok(true) => println!("  TCP Port {}: OPEN", port),
                    Ok(false) => println!("  TCP Port {}: CLOSED or TIMEOUT", port),
                    Err(e) => println!("  TCP Port {}: ERROR ({})", port, e),
                }
            }

            if let Some(http) = &result.http_status {
                match http {
                    Ok(code) => println!("  HTTP Check : OK, Status: {}", code),
                    Err(e) => println!("  HTTP Check : FAILED ({})", e),
                }
            }
        }
    }
}
