# Rust Network Monitor Specification

## 功能需求 (Functional Requirements)

### P0: 核心可用性 (Core Availability)
- ICMP Ping 延遲監控：定期檢查目標主機的回應時間 (預設每 1 分鐘檢查一次)。
- TCP 埠口存活檢查：驗證特定服務埠口是否正常監聽。

### P1: 進階檢測與配置 (Advanced Detection & Config)
- HTTP(S) 狀態碼驗證：檢查網頁服務是否回傳 200 OK。
- JSON 設定檔支援：從外部檔案讀取監控目標清單。

### P2: 告警與整合 (Alerting & Integration)
- Webhook 告警：發生異常時發送通知至 Discord/Slack。
- Prometheus Metrics：匯出監控指標供 Grafana 展示。
