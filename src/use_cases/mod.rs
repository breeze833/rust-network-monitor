use crate::domain::{Connectivity, MonitorTarget, MonitoringResult};

pub struct MonitorUseCase;

impl MonitorUseCase {
    pub async fn run_check<C: Connectivity>(target: &MonitorTarget, checker: &C) -> MonitoringResult {
        let ping_result = checker.ping(target.ip).await;
        let tcp_result = if let Some(port) = target.tcp_port {
            Some(checker.check_tcp(&target.host, port).await)
        } else {
            None
        };
        let http_result = if let Some(url) = &target.http_url {
            Some(checker.check_http(url).await)
        } else {
            None
        };

        MonitoringResult {
            ping_latency: ping_result,
            tcp_alive: tcp_result,
            http_status: http_result,
        }
    }
}
