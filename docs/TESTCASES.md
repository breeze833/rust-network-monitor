# Rust Network Monitor 測試規格書 (P0-P2 完整版)

本文件詳述 `rust-monitor` 各階段的測試方案，包含全自動單元測試與人工驗證流程。

---

## 1. P0: 核心功能測試 (ICMP & TCP)

### 1.1 全自動測試 (Automated)
*   **TCP 正常連線測試 (`test_tcp_success`)**: 驗證 `check_tcp` 能識別開啟中的埠口。
*   **TCP 連線失敗測試 (`test_tcp_fail`)**: 驗證 `check_tcp` 能識別關閉的埠口。
*   **核心邏輯模擬測試 (`test_monitor_usecase_logic`)**: 使用 `MockConnectivity` 模擬 ICMP (15ms)、TCP 失敗與 HTTP 成功狀態，驗證 UseCase 的協調邏輯。

### 1.2 人工驗證 (Manual)
*   **實機正常路徑**: 檢查 `8.8.8.8` 的 ICMP 與 TCP 443。
*   **服務斷線模擬**: 檢查未開啟的埠口，預期顯示 `CLOSED or TIMEOUT`。

---

## 2. P1: 進階檢測與配置測試 (HTTP & JSON & DNS)

### 2.1 全自動測試 (Automated)
*   **DNS 解析邏輯測試 (`src/infrastructure/config.rs`)**:
    *   **僅提供 Host**: 驗證是否能自動解析出 IP。
    *   **僅提供 IP**: 驗證是否能直接使用並正確賦值。
    *   **Host 與 IP 同時提供且正確**: 驗證解析結果包含該 IP 則通過。
    *   **Host 與 IP 不符**: 驗證是否會報錯（例如 `localhost` 配上 `8.8.8.8`）。
    *   **資料缺失**: 驗證當兩者皆無時是否正確報錯。

### 2.2 人工驗證 (Manual)
*   **JSON 載入測試**: 建立 `config.json` 並填入多個目標，驗證程式啟動後是否正確巡檢所有目標。
*   **HTTP 狀態碼測試**: 
    *   監控 `google.com` (200 OK) -> 預期顯示 `OK, Status: 200`。
    *   監控一個不存在的網址 (如 `http://localhost/404`) -> 預期顯示 `FAILED` 或非 200 狀態碼。
*   **HTTPS 憑證測試**: 監控一個過期或無效憑證的 HTTPS 網站 -> 預期顯示 `FAILED (SSL certificate error)`。

---

## 3. P2: 告警與指標測試 (Webhook & Prometheus)

### 3.1 全自動測試 (Automated)
*   **Prometheus 指標輸出測試 (`test_metrics_output`)**:
    *   驗證 `metrics_handler` 產生的文字是否包含預期的指標名稱（如 `monitor_ping_latency_ms`）與設定的標籤數值。
*   **告警服務邏輯測試 (`test_alert_service_...`)**:
    *   **有 Webhook 時**: 驗證發生異常時，是否**有**呼叫 `send_alert` 並帶入正確參數。
    *   **無 Webhook 時**: 驗證異常時是否保持靜默（不呼叫 Mock 方法）。

### 3.2 人工驗證 (Manual)
*   **Metrics 端點測試**: 執行 `cargo run` 後，存取 `http://localhost:8080/metrics`，確認各目標的 `host` 標籤與數值是否即時更新。
*   **Webhook 實測**: 
    *   在 `config.json` 填入 Discord Webhook URL。
    *   刻意將目標 IP 設錯觸發失敗 -> 預期 Discord 頻道收到告警訊息。
*   **併發壓力測試**: 觀察 Metrics 伺服器啟動後，是否會影響監控迴圈的準確性（應互不干擾）。

---

## 4. 測試環境與工具
*   **Rust Toolchain**: 1.75+ (2024 Edition)
*   **依賴庫**: `mockall` (模擬物件), `tokio` (非同步執行), `prometheus` (指標格式), `axum` (Web 測試)。
*   **權限要求**: 執行 ICMP 測試或 `RealNetwork` 整合測試需 `sudo` 或調整網路能力 (capabilities)。

