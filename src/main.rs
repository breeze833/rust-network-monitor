use anyhow::{Result, Context};
use std::time::{Duration, SystemTime};
use rust_monitor::{MonitorUseCase, RealNetwork, AlertService};
use rust_monitor::infrastructure::config::load_config;
use rust_monitor::infrastructure::metrics::{register_metrics, start_metrics_server, PING_LATENCY, TCP_UP, HTTP_STATUS};

#[tokio::main]
async fn main() -> Result<()> {
    // 註冊 Metrics
    register_metrics();

    // 啟動 Metrics Server (預設 8080)
    tokio::spawn(async {
        if let Err(e) = start_metrics_server(8080).await {
            eprintln!("Metrics server failed: {}", e);
        }
    });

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

            // 1. 更新 ICMP Ping 指標與處理告警
            match &result.ping_latency {
                Ok(latency) => {
                    println!("  ICMP Ping  : OK, Latency: {:?}", latency);
                    PING_LATENCY.with_label_values(&[&target.host]).set(latency.as_millis() as f64);
                }
                Err(e) => {
                    println!("  ICMP Ping  : FAILED ({})", e);
                    PING_LATENCY.with_label_values(&[&target.host]).set(-1.0);
                    let _ = AlertService::send_alert_if_needed(target, &checker, &format!("Ping failed for {}: {}", target.host, e)).await;
                }
            }

            // 2. 更新 TCP 指標與處理告警
            if let Some(tcp) = &result.tcp_alive {
                let port = target.tcp_port.unwrap_or(0);
                match tcp {
                    Ok(true) => {
                        println!("  TCP Port {}: OPEN", port);
                        TCP_UP.with_label_values(&[&target.host, &port.to_string()]).set(1.0);
                    }
                    Ok(false) => {
                        println!("  TCP Port {}: CLOSED or TIMEOUT", port);
                        TCP_UP.with_label_values(&[&target.host, &port.to_string()]).set(0.0);
                        let _ = AlertService::send_alert_if_needed(target, &checker, &format!("TCP port {} is closed for {}", port, target.host)).await;
                    }
                    Err(e) => {
                        println!("  TCP Port {}: ERROR ({})", port, e);
                        TCP_UP.with_label_values(&[&target.host, &port.to_string()]).set(-1.0);
                        let _ = AlertService::send_alert_if_needed(target, &checker, &format!("TCP check error for {} on port {}: {}", target.host, port, e)).await;
                    }
                }
            }

            // 3. 更新 HTTP 指標與處理告警
            if let Some(http) = &result.http_status {
                match http {
                    Ok(code) => {
                        println!("  HTTP Check : OK, Status: {}", code);
                        HTTP_STATUS.with_label_values(&[&target.host]).set(*code as f64);
                        if *code != 200 {
                            let _ = AlertService::send_alert_if_needed(target, &checker, &format!("HTTP check for {} returned non-200 status: {}", target.host, code)).await;
                        }
                    }
                    Err(e) => {
                        println!("  HTTP Check : FAILED ({})", e);
                        HTTP_STATUS.with_label_values(&[&target.host]).set(-1.0);
                        let _ = AlertService::send_alert_if_needed(target, &checker, &format!("HTTP check failed for {}: {}", target.host, e)).await;
                    }
                }
            }
        }
    }
}
