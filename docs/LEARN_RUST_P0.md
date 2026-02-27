# Rust 入門教學：從 Rust Monitor P0 專案學習

歡迎來到 Rust 的世界！這份教學專為沒有 Rust 經驗的開發者設計，我們將透過目前這份 `rust-monitor` (P0 版本) 的程式碼，帶你一步步認識 Rust 的語法、核心概念，以及這套網路監控工具的運作邏輯。

---

## 1. 專案概觀：我們在做什麼？

`rust-monitor` 是一個網路監控工具。目前的 P0 版本核心目標是：
1. **ICMP Ping**：檢查主機是否活著，並測量延遲。
2. **TCP Port 檢查**：檢查特定服務（如網頁伺服器的 80 埠口）是否可以連線。

我們採用了 **Clean Architecture (整潔架構)**，將「監控邏輯」與「實際網路操作」分開，這讓程式更容易測試且更具擴充性。

---

## 2. 基礎資料結構：Struct 與 Enum

在 Rust 中，我們使用 `struct` 來定義資料結構。

### 範例：`MonitorTarget` (監控目標)
在 `src/domain/mod.rs` 中：

```rust
pub struct MonitorTarget {
    pub host: String,     // 域名，例如 "google.com"
    pub ip: IpAddr,       // IP 地址
    pub tcp_port: Option<u16>, // 選項：TCP 埠口，例如 Some(443) 或 None
}
```

- **`pub`**: 代表這個欄位是公開的，其他檔案可以存取。
- **`String`**: Rust 的字串型別。
- **`IpAddr`**: 標準庫提供的 IP 位址型別。
- **`Option<u16>`**: 這是 Rust 最重要的設計之一。Rust 沒有 `null`。如果一個值可能不存在，我們必須用 `Option` 包起來。
    - `Some(value)`: 有值。
    - `None`: 沒值。

### 範例：`MonitoringResult` (監控結果)
```rust
pub struct MonitoringResult {
    pub ping_latency: Result<Duration>,
    pub tcp_alive: Option<Result<bool>>,
}
```

- **`Result<T>`**: 代表一個可能失敗的操作。它有兩個成員：
    - `Ok(T)`: 成功，包含結果 `T`。
    - `Err(E)`: 失敗，包含錯誤原因 `E`。
- **`Duration`**: 代表時間長度（如 15 毫秒）。

---

## 2.1 方法實作：impl 關鍵字

在 Rust 中，我們將「資料」與「行為」分開。`struct` 定義資料，而 `impl` (Implementation) 區塊則定義作用在該資料上的方法。

### 範例：`MonitorUseCase`
在 `src/use_cases/mod.rs` 中：

```rust
pub struct MonitorUseCase; // 這是一個「單元結構體」，不含資料

impl MonitorUseCase {
    // 定義一個關聯函式 (Associated Function)
    pub async fn run_check<C: Connectivity>(target: &MonitorTarget, checker: &C) -> MonitoringResult {
        // ... 實作邏輯 ...
    }
}
```

- **`impl StructName { ... }`**: 在這個區塊內定義的所有函式都與該結構體相關。
- 如果函式的第一個參數是 `&self`，那它就是一個「方法」，可以用 `instance.method()` 呼叫；如果沒有 `self`（如上例），則是「關聯函式」，用 `StructName::function()` 呼叫。

---

## 3. 抽象化與 Trait：定義「行為」

在 Rust 中，`trait` 類似於 Java 或 C# 的 `interface`。它定義了一個型別「應該具備什麼功能」。

### 範例：`Connectivity` 介面
在 `src/domain/mod.rs` 中，我們定義了監控工具需要的能力：

```rust
pub trait Connectivity {
    async fn ping(&self, ip: IpAddr) -> Result<Duration>;
    async fn check_tcp(&self, host: &str, port: u16) -> Result<bool>;
}
```

這裡我們告訴程式：不管是真的去連網路，還是測試用的模擬器，只要它實作了 `Connectivity`，它就必須提供 `ping` 和 `check_tcp` 這兩個非同步 (`async`) 方法。

### 實作介面：`impl Trait for Struct`
在 `src/infrastructure/mod.rs` 中：

```rust
pub struct RealNetwork; // 實際的網路工具

#[async_trait::async_trait]
impl Connectivity for RealNetwork {
    async fn ping(&self, ip: IpAddr) -> Result<Duration> {
        // ... 真正的 ICMP Ping 實作 ...
    }
    // ...
}
```

- **`impl TraitName for StructName { ... }`**: 這告訴 Rust，這個結構體要實作特定的介面。
- **`#[async_trait::async_trait]`**: 這是一個屬性 (Attribute)，因為 Rust 目前原生支援的非同步 trait 還在發展中，這個工具協助我們處理非同步方法的定義。

---

## 4. 所有權與借用 (Ownership & Borrowing)

這是 Rust 最獨特的概念。Rust 不需要垃圾回收 (GC)，而是透過編譯器檢查來管理記憶體。

### 核心規則：
1. 每個值都有一個「擁有者」(Owner)。
2. 同一時間只能有一個擁有者。
3. 當擁有者離開作用域，值就會被釋放。

### 範例：借用 (`&`)
在 `src/use_cases/mod.rs` 中：

```rust
pub async fn run_check<C: Connectivity>(target: &MonitorTarget, checker: &C) -> MonitoringResult {
    // ...
}
```

- **`&MonitorTarget`**: 我們傳入的是一個「參考」(Reference)，代表我們只是「借用」這個資料，而不是把它「拿走」(Move)。
- 如果我們不加 `&`，這個 `target` 在函式結束後就會被銷毀，之後就不能再用了。

---

## 5. 非同步編程：Async / Await

網路操作通常很慢。Rust 使用 `async/await` 讓我們可以用同步的方式寫出高效的非同步程式。

### 範例：`main.rs` 中的無窮迴圈
```rust
loop {
    interval.tick().await; // 等待下一個 60 秒週期
    let result = MonitorUseCase::run_check(&target, &checker).await; // 等待監控結果
    // ...
}
```

- **`.await`**: 告訴程式這裡會暫停，釋放 CPU 去做別的事，直到結果回來。
- 我們使用了 `tokio` 這個強大的非同步 runtime 來驅動整個程式。

---

## 6. 錯誤處理：Result 與 ?

Rust 鼓勵你正面迎對錯誤。

### 範例：`RealNetwork` 的實作
在 `src/infrastructure/mod.rs` 中：

```rust
async fn ping(&self, ip: IpAddr) -> Result<Duration> {
    let payload = [0u8; 8];
    let (_packet, latency) = surge_ping::ping(ip, &payload).await
        .context("Ping request failed")?; // 如果失敗，直接回傳錯誤
    Ok(latency) // 如果成功，回傳 Ok 包含延遲時間
}
```

- **`?` 運算子**: 如果 `ping` 成功，它會把裡面的值取出來；如果失敗，它會立刻從目前的函式 `return` 這個錯誤。這讓錯誤處理變得非常簡潔。
- **`.context(...)`**: 這是 `anyhow` 套件提供的功能，讓我們能幫錯誤加上更清楚的人類可讀訊息。

---

## 7. 模式匹配：Match

處理 `Option` 或 `Result` 最優雅的方式就是 `match`。

### 範例：在 `main.rs` 顯示結果
```rust
match &result.ping_latency {
    Ok(latency) => println!("ICMP Ping: OK, Latency: {:?}", latency),
    Err(e) => println!("ICMP Ping: FAILED ({})", e),
}
```

這就像是一個加強版的 `switch`，編育器會強迫你處理所有可能的狀況（成功與失敗），這大大減少了程式當機的機率。

---

## 8. 專案結構與模組 (Modules)

Rust 使用模組系統來組織程式碼。

### 模組定義：`mod` 與 `pub mod`

1. **`mod`**: 當我們寫 `mod domain;` 時，編譯器會去尋找名為 `domain.rs` 或 `domain/mod.rs` 的檔案。這就像是在目前這份檔案內「宣告」一個子模組。
2. **`pub`**: 預設模組是私有的。如果不加 `pub`，外部（如 `main.rs`）就看不到 `lib.rs` 裡的子模組。

### 範例：`src/lib.rs` 的組織方式
```rust
pub mod domain;         // 宣告公開模組，對應 src/domain/mod.rs
pub mod use_cases;      // 宣告公開模組，對應 src/use_cases/mod.rs
pub mod infrastructure; // 宣告公開模組，對應 src/infrastructure/mod.rs

// 重新匯出 (Re-export)：讓使用者直接從 lib.rs 存取，不用寫太長的路徑
pub use domain::{MonitorTarget, MonitoringResult, Connectivity};
pub use infrastructure::RealNetwork;
pub use use_cases::MonitorUseCase;
```

- **`mod.rs` 的角色**: 當一個模組變大時，我們會建立一個資料夾。這個資料夾內的 `mod.rs` 就是該資料夾的「對外門面」。在 `src/domain/mod.rs` 裡定義的 struct 只要加上 `pub`，就會對其父層 (lib.rs) 可見。

### 總結專案架構：
- `main.rs`: 程式的起點，負責組裝。它使用 `use rust_monitor::...` 來呼叫 `lib.rs` 匯出的功能。
- `lib.rs`: 定義這是一個函式庫，並宣告其他子模組。
- `domain/`: 核心邏輯、資料結構與介面。
- `use_cases/`: 具體的業務流程（協調者）。
- `infrastructure/`: 與外部世界（網路、資料庫）互動的具體實作。

這種結構讓我們的監控邏輯可以獨立於網路庫之外。

---

## 結語：下一步

你已經看過了 P0 版本的所有核心語法！
1. 你了解了如何定義資料 (`struct`)。
2. 你看到了如何定義行為 (`trait`)。
3. 你學會了如何處理非同步網路呼叫 (`async/await`)。
4. 你認識了 Rust 嚴謹的錯誤處理 (`Result`, `?`, `match`)。

你可以試著修改 `main.rs` 中的 `target` IP 位址，或者調整 `Duration` 來改變監控頻率，親自動手編譯並執行看看：
```bash
cargo run
```

享受 Rust 帶來的安全與效能吧！
