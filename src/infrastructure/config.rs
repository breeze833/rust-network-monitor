use serde::Deserialize;
use std::net::IpAddr;
use trust_dns_resolver::TokioAsyncResolver;
use trust_dns_resolver::config::{ResolverConfig, ResolverOpts};
use crate::domain::MonitorTarget;
use anyhow::{Result, anyhow};

#[derive(Debug, Deserialize)]
pub struct ConfigTarget {
    pub host: Option<String>,
    pub ip: Option<IpAddr>,
    pub tcp_port: Option<u16>,
    pub http_url: Option<String>,
    pub webhook_url: Option<String>,
}

pub async fn load_config(path: &str) -> Result<Vec<MonitorTarget>> {
    let content = std::fs::read_to_string(path)?;
    let raw_targets: Vec<ConfigTarget> = serde_json::from_str(&content)?;
    
    let resolver = TokioAsyncResolver::tokio(
        ResolverConfig::default(),
        ResolverOpts::default(),
    );

    let mut targets = Vec::new();
    for rt in raw_targets {
        let target = resolve_target(rt, &resolver).await?;
        targets.push(target);
    }
    
    Ok(targets)
}

async fn resolve_target(
    rt: ConfigTarget, 
    resolver: &TokioAsyncResolver
) -> Result<MonitorTarget> {
    match (rt.host, rt.ip) {
        (Some(host), None) => {
            let response = resolver.lookup_ip(&host).await?;
            let ip = response.iter().next()
                .ok_or_else(|| anyhow!("No IP found for host: {}", host))?;
            Ok(MonitorTarget {
                host,
                ip,
                tcp_port: rt.tcp_port,
                http_url: rt.http_url,
                webhook_url: rt.webhook_url,
            })
        }
        (None, Some(ip)) => {
            Ok(MonitorTarget {
                host: ip.to_string(),
                ip,
                tcp_port: rt.tcp_port,
                http_url: rt.http_url,
                webhook_url: rt.webhook_url,
            })
        }
        (Some(host), Some(ip)) => {
            let response = resolver.lookup_ip(&host).await?;
            if response.iter().any(|resolved_ip| resolved_ip == ip) {
                Ok(MonitorTarget {
                    host,
                    ip,
                    tcp_port: rt.tcp_port,
                    http_url: rt.http_url,
                    webhook_url: rt.webhook_url,
                })
            } else {
                Err(anyhow!("Host {} does not resolve to given IP {}", host, ip))
            }
        }
        (None, None) => Err(anyhow!("Monitor target must have at least host or ip")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::IpAddr;

    async fn get_resolver() -> TokioAsyncResolver {
        TokioAsyncResolver::tokio(
            ResolverConfig::default(),
            ResolverOpts::default(),
        )
    }

    #[tokio::test]
    async fn test_resolve_only_host() {
        let resolver = get_resolver().await;
        let rt = ConfigTarget {
            host: Some("localhost".to_string()),
            ip: None,
            tcp_port: None,
            http_url: None,
            webhook_url: None,
        };
        let result = resolve_target(rt, &resolver).await;
        assert!(result.is_ok());
        let target = result.unwrap();
        assert_eq!(target.host, "localhost");
        // localhost 通常解析為 127.0.0.1 或 ::1
        assert!(target.ip.is_loopback());
    }

    #[tokio::test]
    async fn test_resolve_only_ip() {
        let resolver = get_resolver().await;
        let ip: IpAddr = "127.0.0.1".parse().unwrap();
        let rt = ConfigTarget {
            host: None,
            ip: Some(ip),
            tcp_port: Some(8080),
            http_url: None,
            webhook_url: None,
        };
        let result = resolve_target(rt, &resolver).await.unwrap();
        assert_eq!(result.ip, ip);
        assert_eq!(result.host, "127.0.0.1");
        assert_eq!(result.tcp_port, Some(8080));
    }

    #[tokio::test]
    async fn test_resolve_both_correct() {
        let resolver = get_resolver().await;
        let ip: IpAddr = "127.0.0.1".parse().unwrap();
        let rt = ConfigTarget {
            host: Some("localhost".to_string()),
            ip: Some(ip),
            tcp_port: None,
            http_url: None,
            webhook_url: None,
        };
        let result = resolve_target(rt, &resolver).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_resolve_both_mismatch() {
        let resolver = get_resolver().await;
        let ip: IpAddr = "8.8.8.8".parse().unwrap(); // Google DNS, not localhost
        let rt = ConfigTarget {
            host: Some("localhost".to_string()),
            ip: Some(ip),
            tcp_port: None,
            http_url: None,
            webhook_url: None,
        };
        let result = resolve_target(rt, &resolver).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("does not resolve to given IP"));
    }

    #[tokio::test]
    async fn test_resolve_empty() {
        let resolver = get_resolver().await;
        let rt = ConfigTarget {
            host: None,
            ip: None,
            tcp_port: None,
            http_url: None,
            webhook_url: None,
        };
        let result = resolve_target(rt, &resolver).await;
        assert!(result.is_err());
    }
}
