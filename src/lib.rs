pub mod domain;
pub mod use_cases;
pub mod infrastructure;

// 將常用的實體重新匯出
pub use domain::{MonitorTarget, MonitoringResult, Connectivity};
pub use infrastructure::RealNetwork;
pub use use_cases::MonitorUseCase;

#[cfg(test)]
mod tests {
    use super::*;
    use domain::MockConnectivity; // mockall 生成
    use std::time::Duration;

    #[tokio::test]
    async fn test_monitor_usecase_logic() {
        let mut mock = MockConnectivity::new();
        
        mock.expect_ping()
            .returning(|_| Ok(Duration::from_millis(15)));
        mock.expect_check_tcp()
            .returning(|_, _| Ok(false));
        mock.expect_check_http()
            .returning(|_| Ok(200));

        let target = MonitorTarget {
            host: "test.host".to_string(),
            ip: "127.0.0.1".parse().unwrap(),
            tcp_port: Some(80),
            http_url: Some("http://test.host".to_string()),
        };

        // 這裡測試的是 UseCase 本身是否正確與 Port 溝通
        let result = MonitorUseCase::run_check(&target, &mock).await;
        
        assert!(result.ping_latency.is_ok());
        assert_eq!(result.ping_latency.unwrap(), Duration::from_millis(15));
        assert_eq!(result.tcp_alive.unwrap().unwrap(), false);
        assert_eq!(result.http_status.unwrap().unwrap(), 200);
    }
}
