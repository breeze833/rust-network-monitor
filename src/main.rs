use anyhow::Result;
use std::time::{Duration, SystemTime};
use rust_monitor::{MonitorTarget, RealNetwork, run_check};

#[tokio::main]
async fn main() -> Result<()> {
    // 預設監控目標 (P0 階段範例)
    let target = MonitorTarget {
        host: "google.com".to_string(),
        ip: "8.8.8.8".parse()?,
        tcp_port: Some(443),
    };

    let checker = RealNetwork;
    let mut interval = tokio::time::interval(Duration::from_secs(60));
    println!("--- Starting Monitoring for {} (Interval: 60s) ---", target.host);

    loop {
        interval.tick().await;
        let now = SystemTime::now();
        println!("\nCheck triggered at: {:?}", now);

        // 呼叫從 lib.rs 匯出的檢查邏輯
        let result = run_check(&target, &checker).await;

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
