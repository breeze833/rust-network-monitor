pub mod domain;
pub mod use_cases;
pub mod infrastructure;

// 將常用的實體重新匯出
pub use domain::{MonitorTarget, MonitoringResult, Connectivity, Notification};
pub use infrastructure::RealNetwork;
pub use use_cases::MonitorUseCase;

pub struct AlertService;

impl AlertService {
    pub async fn send_alert_if_needed<N: Notification>(
        target: &MonitorTarget, 
        notifier: &N, 
        message: &str
    ) -> anyhow::Result<()> {
        if let Some(webhook_url) = &target.webhook_url {
            notifier.send_alert(webhook_url, message).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{MockConnectivity, MockNotification}; // mockall 生成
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
            webhook_url: None,
        };

        // 這裡測試的是 UseCase 本身是否正確與 Port 溝通
        let result = MonitorUseCase::run_check(&target, &mock).await;
        
        assert!(result.ping_latency.is_ok());
        assert_eq!(result.ping_latency.unwrap(), Duration::from_millis(15));
        assert_eq!(result.tcp_alive.unwrap().unwrap(), false);
        assert_eq!(result.http_status.unwrap().unwrap(), 200);
    }

    #[tokio::test]
    async fn test_alert_service_with_webhook() {
        let mut mock_notifier = MockNotification::new();
        let webhook = "https://mock.url";
        let message = "Test Alert";

        mock_notifier.expect_send_alert()
            .with(mockall::predicate::eq(webhook), mockall::predicate::eq(message))
            .times(1)
            .returning(|_, _| Ok(()));

        let target = MonitorTarget {
            host: "test.host".to_string(),
            ip: "127.0.0.1".parse().unwrap(),
            tcp_port: None,
            http_url: None,
            webhook_url: Some(webhook.to_string()),
        };

        let result = AlertService::send_alert_if_needed(&target, &mock_notifier, message).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_alert_service_without_webhook() {
        let mut mock_notifier = MockNotification::new();
        mock_notifier.expect_send_alert().times(0);

        let target = MonitorTarget {
            host: "test.host".to_string(),
            ip: "127.0.0.1".parse().unwrap(),
            tcp_port: None,
            http_url: None,
            webhook_url: None,
        };

        let result = AlertService::send_alert_if_needed(&target, &mock_notifier, "Silent Alert").await;
        assert!(result.is_ok());
    }
}
