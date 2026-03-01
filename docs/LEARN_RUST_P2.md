# Rust 入門教學：從 Rust Monitor P2 專案學習進階整合

在 P2 階段，我們為 `rust-monitor` 完成了最後兩項核心拼圖：
1. **Webhook 告警**：監控異常時，自動透過 Discord/Slack 發送通知。
2. **Prometheus Metrics**：建立一個內建的 Web 伺服器，暴露 `/metrics` 供監控系統抓取。

這份教學將帶你深入了解如何整合 Web 框架、處理全域狀態，並介紹 P2 中使用的 Rust 高階特性。

---

## 1. Clean Architecture 的 P2 佈局

即使功能變得複雜，我們依然嚴守 Clean Architecture 的界線：

### 🔵 Domain Layer: 介面定義
*   **Notification Trait**：定義了 `send_alert` 方法。Domain 層只知道「我們需要發送通知」，但不知道是發送到 Discord 還是 Telegram。

### 🔴 Infrastructure Layer: 技術實作
*   **`metrics.rs`**：整合 `prometheus` 庫，定義具體的指標（Latency, Up/Down），並使用 `axum` 實作 Web 伺服器。
*   **`RealNetwork`**：實作 `Notification` Trait，利用 `reqwest` 將訊息 POST 到 Webhook。

### 🟢 Application/Lib Layer: 業務邏輯
*   **`AlertService`**：這是新增的服務層。它負責判斷「是否需要告警」（例如檢查 `webhook_url` 是否存在），並協調 `MonitorTarget` 與 `Notification` 實作。

### 🟡 Main Layer: 多工啟動
*   **`tokio::spawn`**：在啟動監控 Loop 的同時，利用「背景任務」啟動 Axum Web 伺服器，讓兩個任務並行運作。

---

## 2. P2 新學到的 Rust 進階特性

### 2.1 全域靜態變數：`lazy_static!`
Prometheus 的指標（Metrics）通常需要在整個程式中共享。但在 Rust 中，全域變數的初始化非常嚴格。
*   **`lazy_static!`**：讓我們可以定義一個「在第一次被使用時才初始化」的全域變數。這在定義全域 Registry 或指標計數器時非常常見。

### 2.2 多任務併發：`tokio::spawn`
在 `main.rs` 中，我們需要同時跑「監控迴圈」和「Web 伺服器」：
```rust
tokio::spawn(async {
    start_metrics_server(8080).await;
});
```
*   **學習點**：`tokio::spawn` 會將一個 `async` 區塊交給 Tokio 執行緒池去跑，不會阻塞目前的主執行緒。這就是 Rust 處理高併發任務的核心方式。

### 2.3 特徵對象與錯誤處理：`Box<dyn Error>`
在 `start_metrics_server` 的回傳型別中：
```rust
Result<(), Box<dyn std::error::Error + Send + Sync>>
```
*   **學習點**：`dyn` 代表 **動態分派 (Dynamic Dispatch)**。當一個函式可能拋出多種不同型別的錯誤時，我們可以用 `Box<dyn Error>` 把它們「包進盒子裡」，統一當作一種型別處理。

## 3. Prometheus 指標系統入門

如果你是第一次接觸 Prometheus，可以把它想像成一個「定時來收帳的報表系統」。我們的程式負責準備好一張「即時報表」，而 Prometheus 伺服器會定期透過 HTTP 請求來抓取這張報表。

在 `src/infrastructure/metrics.rs` 中，我們使用了以下核心組件：

### 3.1 Registry (註冊表)
`Registry` 是指標的「管理中心」。
*   **作用**：所有的指標（如 Ping 延遲、TCP 狀態）都必須先向 Registry 註冊。
*   **為什麼需要它？**：當 Web 伺服器收到 `/metrics` 請求時，我們只需要叫 Registry 「集合所有指標」(Gather)，它就會一次把所有已註冊的指標數據整理出來。

### 3.2 Gauge (儀表)
我們使用了 `GaugeVec`。
*   **作用**：像汽車的油表，數值可以上升也可以下降。
*   **Vector (Vec)**：代表我們可以為同一個指標加上「標籤」(Labels)，例如 `host="google.com"` 或 `host="example.com"`，這讓我們能用同一個指標名稱區分不同的監控目標。

### 3.3 TextEncoder (文字編碼器)
Prometheus 伺服器看不懂 Rust 的物件，它只看得懂特定的文字格式。
*   **作用**：`TextEncoder` 負責將 Registry 收集到的數據，轉換成 Prometheus 規定的文字格式（通常是 Prometheus Text Exposition Format）。
*   **流程**：
    1.  `REGISTRY.gather()`：收集當前數值。
    2.  `encoder.encode(...)`：將數值轉成文字並寫入緩衝區 (Buffer)。
    3.  `String::from_utf8(...)`：最後轉換成字串回傳給 Web 伺服器。

---

## 4. Axum 框架深度解析

`axum` 是目前 Rust 生態系中最熱門的 Web 框架之一，由 Tokio 團隊維護。它的設計哲學是「利用 Rust 強大的型別系統來定義路由」。

### 4.1 路由 (Routing) 與 處理器 (Handlers)
在 `src/infrastructure/metrics.rs` 中：
```rust
let app = Router::new().route("/metrics", get(metrics_handler));
```
*   **`Router::new()`**：建立一個新的路由表。
*   **`.route(路徑, 方法(處理器))`**：將 URL 路徑對應到一個函式。
*   **`get(metrics_handler)`**：指定只接受 GET 請求。

### 4.2 處理器函式 (Handler Function)
Axum 的 Handler 只是普通的 `async` 函式：
```rust
pub async fn metrics_handler() -> String {
    // ... 產生 Prometheus 格式字串 ...
}
```
*   **自動轉換**：Axum 會根據函式的回傳型別自動設定 HTTP Header。例如回傳 `String`，它會自動將 `Content-Type` 設為 `text/plain`。

### 4.3 啟動伺服器 (Serving)
```rust
let listener = tokio::net::TcpListener::bind(addr).await?;
axum::serve(listener, app).await?;
```
1.  **`TcpListener`**：綁定網路埠口（如 8080）。
2.  **`axum::serve`**：開始接收請求並交給 `app` (Router) 處理。

### 4.4 為什麼選擇 Axum？
1.  **與 Tokio 完美整合**：效能極高，適合做為微服務或內嵌伺服器。
2.  **型別安全**：如果你嘗試在 Handler 中存取一個不存在的參數，程式在編譯時期就會報錯。
3.  **微型化**：不需要複雜的設定檔，幾行程式碼就能啟動一個服務。

---

## 5. 總結：Rust 專案的最終型態

完成 P2 後，你的專案已經具備了工業級監控軟體的雛型：
*   **可觀察性 (Observability)**：透過 `/metrics` 讓外部系統掌握現況。
*   **自動化告警 (Alerting)**：透過 Webhook 即時反應問題。
*   **強大併發**：利用 `tokio` 輕鬆管理多個監控任務與 Web 請求。

現在，你可以嘗試執行 `cargo run`，並在瀏覽器輸入 `http://localhost:8080/metrics`，看看你的監控指標正在即時跳動！
