# Rust 入門教學：從 Rust Monitor P1 專案學習進階功能

在 P1 階段，我們為 `rust-monitor` 增加了三項核心功能：
1. **HTTP(S) 狀態碼驗證**：檢查網頁服務是否回傳 200 OK。
2. **JSON 設定檔支援**：從外部檔案讀取監控清單。
3. **智慧 DNS 邏輯**：自動解析 Host 並驗證 IP 關聯性。

這份教學將帶你了解如何將這些功能優雅地放入 **Clean Architecture** 中，並介紹 P1 中新出現的 Rust 進階語法。

---

## 1. Clean Architecture 的進階擴展

在 P1 中，我們遵循「依賴向內」的原則，對各層進行了擴展：

### 🔵 Domain Layer: 介面定義
我們在 `Connectivity` Trait 中新增了 `check_http`，並在 `MonitorTarget` 中加入了可選的 `http_url` 欄位。
*   **關鍵概念**：Domain 層定義「需要什麼能力」，但不關心「如何實現」。

### 🔴 Infrastructure Layer: 具體實作
*   **HTTP 實作**：引入 `reqwest` 庫來處理複雜的 HTTP 請求與 SSL 驗證。
*   **Config 模組**：新增 `infrastructure/config.rs` 處理檔案讀取、JSON 解析與 DNS 查詢。
*   **關鍵概念**：所有與「外部世界」（網路庫、檔案系統、DNS 伺服器）的互動都封裝在這裡。

### 🟢 Use Cases Layer: 邏輯協調
更新 `run_check` 函式，使其根據 `MonitorTarget` 是否有 `http_url` 來決定是否執行 HTTP 檢查。

### 🟡 Main Layer: 組裝與啟動
`main.rs` 不再寫死目標，而是調用 `load_config` 取得目標清單，並啟動循環監控。

---

## 2. 使用第三方庫：HTTP 與 JSON

### HTTP 請求：`reqwest`
我們在 `RealNetwork` 中實作了 `check_http`：
```rust
async fn check_http(&self, url: &str) -> Result<u16> {
    let response = self.http_client.get(url).send().await
        .context("HTTP request failed")?;
    Ok(response.status().as_u16())
}
```
*   **進階點**：我們在 `RealNetwork` 的 `Default` 實作中預先建立一個 `http_client` (Reqwest Client)，這樣可以複用連線池（Connection Pool），提升效能。

### JSON 解析：`serde`
Rust 處理 JSON 的神器是 `serde`。我們定義了一個中間結構 `ConfigTarget`：
```rust
#[derive(Debug, Deserialize)]
pub struct ConfigTarget {
    pub host: Option<String>,
    pub ip: Option<IpAddr>,
    pub tcp_port: Option<u16>,
    pub http_url: Option<String>,
}
```
*   **`#[derive(Deserialize)]`**：這是一個**程序宏 (Procedural Macro)**。它會自動幫結構體產生「如何從 JSON 轉化為 Rust 物件」的程式碼，不需手動解析。

---

## 3. P1 新學到的 Rust 語法與特色

### 3.1 模式匹配的進階應用：Match Tuple
在 DNS 解析邏輯中，我們同時判斷 `host` 與 `ip` 是否存在：
```rust
match (rt.host, rt.ip) {
    (Some(host), None) => { /* 只有 host，去解析 IP */ }
    (None, Some(ip))   => { /* 只有 IP，直接用 */ }
    (Some(host), Some(ip)) => { /* 兩者都有，驗證關聯性 */ }
    (None, None)       => { /* 都沒有，報錯 */ }
}
```
*   **學習點**：`match` 可以同時對多個變數進行匹配（透過元組 `(a, b)`），這比巢狀的 `if-else` 清晰得多。

### 3.2 預設值實作：`Default` Trait
我們為 `RealNetwork` 實作了 `Default`：
```rust
impl Default for RealNetwork {
    fn default() -> Self {
        Self {
            http_client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .expect("Failed to build HTTP client"),
        }
    }
}
```
*   **學習點**：`Default` 是 Rust 標準庫的 Trait。實作它後，我們可以用 `RealNetwork::default()` 來初始化，這在 Rust 中是非常慣用的做法。

### 3.3 錯誤上下文：`with_context`
在 `main.rs` 中，我們看到：
```rust
let targets = load_config(config_path)
    .await
    .with_context(|| format!("Failed to load config from {}", config_path))?;
```
*   **學習點**：比起 P0 的 `.context("msg")`，`.with_context(|| ...)` 使用了 **閉包 (Closure / Lambda)**。它只有在「真的出錯時」才會執行字串格式化，這對效能更友善。

### 3.4 疊代器 (Iterator) 與內聯判斷
在驗證 DNS 時：
```rust
if response.iter().any(|resolved_ip| resolved_ip == ip) {
    // 成功找到匹配
}
```
*   **學習點**：`.any()` 是一個高效的方法，只要找到一個符合條件的元素就會回傳 `true`。Rust 的疊代器非常強大且具有「零成本抽象」(Zero-cost Abstractions) 的特性。

---

## 4. 總結：P1 的架構美學

透過 P1 的練習，你會發現 Rust 的強大不只是效能，更在於其**型別系統**如何輔助架構設計：
1. **強型別 JSON**：透過 `serde` 確保輸入資料在進入核心邏輯前就已經通過結構驗證。
2. **非同步整合**：`tokio` + `reqwest` + `trust-dns-resolver` 讓我們能同時處理大量網路任務而不阻塞。
3. **錯誤可追蹤性**：透過 `anyhow` 的層層 context，當設定檔讀不到或 DNS 解析失敗時，使用者能得到非常明確的錯誤訊息。

現在，試著修改 `config.json` 加入你感興趣的網站，然後跑跑看吧！
```bash
cargo run
```
