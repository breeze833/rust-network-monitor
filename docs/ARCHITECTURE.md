# Rust Monitor Architecture

本專案採用 **Clean Architecture (整潔架構)** 設計，旨在確保核心邏輯與外部基礎設施（網路庫、告警平台、指標系統）解耦，提高系統的可測試性與擴展性。

## 1. 架構原則 (Principles)

- **獨立於框架與函式庫**：核心邏輯不依賴 `surge-ping` 或 `tokio` 的具體實作，僅透過 Trait 進行互動。
- **依賴向內 (Dependency Rule)**：外層（Infrastructure/Main）可以依賴內層（Domain/Use Cases），但內層絕對禁止依賴外層。
- **可測試性**：透過 Mock 實作 Port (Trait)，可以在不連網的情況下測試所有商業邏輯。

---

## 2. 層次結構 (Layer Structure)

### 🔵 Domain Layer (`src/domain/`)
- **Entities**: 系統的核心數據結構，如 `MonitorTarget` 與 `MonitoringResult`。
- **Output Ports (Interfaces)**: 定義系統需要的外部行為，例如 `Connectivity` Trait。
- **職責**：定義「是什麼」以及「需要做什麼」。

### 🟢 Use Cases Layer (`src/use_cases/`)
- **UseCase**: 協調 Domain 實體執行具體的業務流程，例如 `MonitorUseCase::run_check`。
- **職責**：定義「怎麼做」，實現應用程式特有的商業規則。

### 🔴 Infrastructure Layer (`src/infrastructure/`)
- **Adapters**: 對 Domain Port 的具體實作。包含 `RealNetwork`，這裡才真正呼叫 `surge-ping` 與 `TcpStream`。
- **職責**：封裝所有技術細節與第三方庫。

### 🟡 Presentation/Main Layer (`src/main.rs`)
- **Composition Root**: 負責初始化系統、注入依賴（DI）並啟動應用程式 loop。
- **職責**：組裝系統並與使用者（或作業系統）互動。

---

## 3. 目錄結構 (Directory Map)

```text
src/
├── domain/            # 核心實體與介面 (Inner-most)
│   └── mod.rs
├── use_cases/         # 商業邏輯 (Inner)
│   └── mod.rs
├── infrastructure/    # 外部實作與適配器 (Outer)
│   └── mod.rs
├── lib.rs             # 模組入口與整合測試
└── main.rs            # 應用程式進入點 (Outer-most)
```

---

## 4. 依賴流程圖 (Dependency Flow)

```mermaid
graph TD
    Main[Main / Presentation] --> UseCases[Use Cases]
    Main --> Infrastructure[Infrastructure]
    Infrastructure -.->|Implements| DomainPorts[Domain Ports / Traits]
    UseCases --> DomainEntities[Domain Entities]
    UseCases --> DomainPorts
```

---

## 5. 未來擴展計畫 (Future Expansion)

依照此架構，後續功能開發將遵循以下路徑：
1. **HTTP 檢查 (P1)**: 在 `domain` 擴充 `Connectivity` 介面，在 `infrastructure` 實作 `reqwest` 適配器。
2. **Webhook 告警 (P2)**: 在 `domain` 定義 `Notification` Port，在 `infrastructure` 實作 `DiscordNotifier`。
3. **指標系統 (P2)**: 在 `infrastructure` 新增 `PrometheusAdapter`。
