# Rust Network Monitor 測試規格書 (P0 核心功能)

本文件詳述 `rust-monitor` P0 階段（ICMP Ping 與 TCP 埠口檢查）的測試方案，包含全自動單元測試與人工驗證流程。

---

## 1. 全自動測試 (Automated Tests)
這些測試已整合於 `src/main.rs` 的 `mod tests` 中，可透過 `cargo test` 隨時執行，不需 Root 權限。

### 1.1 TCP 正常連線測試 (`test_tcp_success`)
*   **測試目標**：確認 `check_tcp` 能識別開啟中的埠口。
*   **模擬方法**：在測試中動態啟動一個 `TcpListener` 並隨機分配埠口，隨後進行連線。
*   **預期結果**：回傳 `Ok(true)`。

### 1.2 TCP 連線失敗測試 (`test_tcp_fail`)
*   **測試目標**：確認 `check_tcp` 能識別關閉的埠口。
*   **模擬方法**：嘗試連線至本地未使用的埠口（例如 Port 1）。
*   **預期結果**：回傳 `Ok(false)`。

### 1.3 核心邏輯模擬測試 (`test_logic_with_mock_ping`)
*   **測試目標**：驗證監測流程 `run_check` 是否能正確處理網路層回傳的數據，並排除 Root 權限依賴。
*   **模擬方法**：使用 `MockConnectivity` 模擬 ICMP 回應 (15ms) 與 TCP 失敗狀態。
*   **預期結果**：
    *   `ping_latency` 應為 `Ok(15ms)`。
    *   `tcp_alive` 應正確包裝 Mock 設定的結果。

---

## 2. 人工驗證測試 (Manual Verification)
適用於整合測試環境，需具備網路權限（如 `sudo` 或 `CAP_NET_RAW`）。

### 2.1 實機正常路徑 (Happy Path)
*   **目標**：`8.8.8.8`, Port 443
*   **預期結果**：ICMP 延遲正常，TCP 顯示 `OPEN`。

### 2.2 服務斷線模擬 (Service Down)
*   **目標**：`8.8.8.8`, Port 12345 (未開啟埠口)
*   *預期結果**：ICMP 正常，TCP 顯示 `CLOSED or TIMEOUT`。

### 2.3 網路中斷模擬 (Host Down)
*   **方法**：拔除網路線或將目標設為區網內不存在的 IP（例如 `10.255.255.1`）。
*   **預期結果**：ICMP 顯示 `FAILED`，TCP 在 3 秒後顯示 `TIMEOUT`。

### 2.4 權限邊界測試 (Permission Check)
*   **方法**：直接以一般使用者執行 `cargo run`（不使用 sudo）。
*   **預期結果**：ICMP 顯示 `FAILED (Permission denied)`，程式不應崩潰且 TCP 檢查應能獨立運作。

---

## 3. 測試環境要求
*   **OS**: Linux (建議)
*   **Rust**: 1.75+ (建議使用 2024 Edition)
*   **Dependencies**: `tokio`, `surge-ping`, `mockall`, `async-trait`
