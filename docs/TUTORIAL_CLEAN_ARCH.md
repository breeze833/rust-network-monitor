# 深入淺出 Clean Architecture：為什麼你的程式碼需要「整潔」？

在學習軟體開發的過程中，你可能常聽到「架構」(Architecture) 這個詞。對於初學者來說，架構就像是蓋房子的藍圖。如果藍圖畫得好，房子以後想加蓋或整修都會變得很簡單。

在本專案中，我們使用的是目前軟體工程界最推崇的設計模式之一：**Clean Architecture (整潔架構)**。

---

## 1. 什麼是 Clean Architecture？

由大師 Robert C. Martin (Uncle Bob) 提出的 Clean Architecture，核心想法只有一個：**「讓你的商務邏輯（核心）與外部工具（外殼）分離」**。

想像一個洋蔥：
*   **最核心 (Entities/Domain)**：是你的商務規則，比如「監控目標必須有 IP」。
*   **中間層 (Use Cases)**：是你的應用邏輯，比如「執行監控檢查的流程」。
*   **最外層 (Infrastructure/UI/DB)**：是你的技術細節，比如「使用哪個網路庫」、「資料存放在哪裡」。

### 核心規則：依賴向內原則 (The Dependency Rule)
外層的程式碼可以「知道」內層的事，但**內層的程式碼絕對不能「知道」外層的事**。
*   核心邏輯不應該知道你在用 `reqwest` 還是 `curl`。
*   核心邏輯不應該知道你的設定檔是 JSON 還是 YAML。

---

## 2. 為什麼要這麼麻煩？(優缺點分析)

### 優點 (Pros)
1.  **可測試性 (Testability)**：你可以在不連網、不啟動資料庫的情況下，用「假的工具」測試最核心的邏輯。
2.  **不依賴框架/函式庫 (Independent of Frameworks)**：如果你今天想把 `axum` 換成 `actix-web`，你只需要修改最外層的程式碼，核心邏輯完全不用動。
3.  **易於維護**：當你想新增一個監控類型時，你知道該去 Domain 層定義它，而不是在 `main.rs` 裡寫一堆 `if-else`。

### 缺點 (Cons)
1.  **初期開發較慢**：你必須寫更多的程式碼（比如定義一堆 Trait/Interface）。
2.  **檔案結構較複雜**：對於小型專案（只有幾十行程式碼）來說，這種分層可能會顯得過度設計。

---

## 3. 在 Rust 中的具體實踐 (以本專案為例)

### 第一步：定義介面 (The Port)
在 `src/domain/mod.rs` 中，我們定義了 `Connectivity` Trait：
```rust
pub trait Connectivity {
    async fn ping(&self, ip: IpAddr) -> Result<Duration>;
    // ...
}
```
這就像是定義了一個「插座」。

### 第二步：實作細節 (The Adapter)
在 `src/infrastructure/mod.rs` 中，我們實作了這個介面：
```rust
impl Connectivity for RealNetwork {
    async fn ping(&self, ip: IpAddr) -> Result<Duration> {
        // 這裡才真正呼叫 surge-ping
    }
}
```
這就像是製作了一個符合插座規格的「插頭」。

### 第三步：注入依賴 (Dependency Injection)
在 `src/main.rs` (Composition Root) 中，我們把插頭插進插座：
```rust
let checker = RealNetwork::default(); // 建立實作
let result = MonitorUseCase::run_check(target, &checker).await; // 注入
```

---

## 4. 總結

Clean Architecture 幫助我們寫出「可持續發展」的軟體。即使專案從 P0 演進到 P2，甚至未來要擴展到 P100，只要守住這層層遞進的界線，程式碼就不會變成難以維護的「義大利麵」(Spaghetti Code)。

想要了解更多本專案如何利用這個架構演進，請參考 [TUTORIAL_WORKFLOW.md](./TUTORIAL_WORKFLOW.md)。
