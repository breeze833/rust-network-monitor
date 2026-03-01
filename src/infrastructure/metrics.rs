use prometheus::{GaugeVec, Opts, Registry, TextEncoder, Encoder};
use lazy_static::lazy_static;
use axum::{routing::get, Router};
use std::net::SocketAddr;

lazy_static! {
    pub static ref REGISTRY: Registry = Registry::new();

    pub static ref PING_LATENCY: GaugeVec = GaugeVec::new(
        Opts::new("monitor_ping_latency_ms", "ICMP Ping latency in milliseconds"),
        &["host"]
    ).expect("Failed to create PING_LATENCY gauge");

    pub static ref TCP_UP: GaugeVec = GaugeVec::new(
        Opts::new("monitor_tcp_up", "TCP port status (1 for open, 0 for closed)"),
        &["host", "port"]
    ).expect("Failed to create TCP_UP gauge");

    pub static ref HTTP_STATUS: GaugeVec = GaugeVec::new(
        Opts::new("monitor_http_status", "HTTP response status code"),
        &["host"]
    ).expect("Failed to create HTTP_STATUS gauge");
}

pub fn register_metrics() {
    REGISTRY.register(Box::new(PING_LATENCY.clone())).expect("Failed to register PING_LATENCY");
    REGISTRY.register(Box::new(TCP_UP.clone())).expect("Failed to register TCP_UP");
    REGISTRY.register(Box::new(HTTP_STATUS.clone())).expect("Failed to register HTTP_STATUS");
}

pub async fn metrics_handler() -> String {
    let encoder = TextEncoder::new();
    let metric_families = REGISTRY.gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}

pub async fn start_metrics_server(port: u16) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let app = Router::new().route("/metrics", get(metrics_handler));
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("--- Metrics server listening on http://{} ---", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_output() {
        // 註冊指標 (如果尚未註冊)
        let _ = REGISTRY.register(Box::new(PING_LATENCY.clone()));
        
        // 模擬設定一個數值
        PING_LATENCY.with_label_values(&["test-host"]).set(42.5);
        
        let output = metrics_handler().await;
        
        // 驗證輸出是否包含正確的指標名稱與數值
        assert!(output.contains("monitor_ping_latency_ms"));
        assert!(output.contains("test-host"));
        assert!(output.contains("42.5"));
    }
}
