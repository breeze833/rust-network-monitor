# Rust Network Monitor：軟體工程實踐指南

![Rust](https://img.shields.io/badge/rust-2024-orange.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Stage](https://img.shields.io/badge/stage-P2_Complete-green.svg)

這是一個以 **Rust** 撰寫的網路監控工具，不僅是一個實用的監控系統，更是為了呈現**「如何進行高品質軟體工程」**而設計的教學範本。

> [!IMPORTANT]
> **教學用途聲明**：本專案主要用於教學演示，為了清晰呈現核心邏輯與軟體設計模式，在實作細節、效能優化與邊界案例處理上進行了許多簡化。請勿直接將此代碼用於生產環境。
>
> **AI 協作加註**：本專案的開發過程亦是一場與 **Gemini CLI Agent** 協作的實驗。專案中絕大部分的程式碼、架構設計與教學文件均由 AI 輔助生成，並經由人工審查與核准。

從需求討論、架構設計、測試驅動開發（TDD）到版本演進，本專案完整記錄了一個軟體從 0 到 1 的演化過程。

---

## 🚀 專案亮點

- **整潔架構 (Clean Architecture)**：實現核心商務邏輯與外部工具（網路庫、Web 框架）的完全解耦。
- **測試驅動**：包含單元測試、Mock 模擬測試與整合測試。
- **版本演進**：透過 Git Tags (`P0`, `P1`, `P2`) 呈現軟體功能的逐步增強。
- **工業級整合**：支援 Prometheus 指標監控、Axum Web 伺服器與 Discord Webhook 告警。

---

## 📖 學習路徑：如何使用本專案？

本專案專為初階開發者設計，建議依照以下順序閱讀位於 `docs/` 的教學文件：

1.  **[入門導覽 (README)](./docs/README.md)**：了解所有文件檔案的內容。
2.  **[工程流程 (TUTORIAL_WORKFLOW.md)](./docs/TUTORIAL_WORKFLOW.md)**：**必讀！** 了解專案如何從需求演進到最終版本。
3.  **[整潔架構 (TUTORIAL_CLEAN_ARCH.md)](./docs/TUTORIAL_CLEAN_ARCH.md)**：學習如何寫出易於維護、不依賴特定套件的程式碼。
4.  **[Rust 語法篇 (P0-P2)](./docs/LEARN_RUST_P0.md)**：跟隨專案進度，一步步掌握 Rust 核心與進階語法。

---

## 🛠️ 快速開始

### 1. 複製專案與切換版本
你可以隨時切換到不同的開發階段：
```bash
git clone https://github.com/<your-username>/rust-network-monitor.git
cd rust-network-monitor

# 查看 P0 基礎版本
git checkout P0

# 查看目前最新的 P2 完整版本
git checkout P2
```

### 2. 執行監控程式
確保你已安裝 [Rust](https://www.rust-lang.org/)。
```bash
# 執行測試
cargo test

# 啟動監控 (預設會讀取 config.json)
cargo run
```

### 3. 查看監控指標
程式啟動後，可以存取 Prometheus 指標端點：
```bash
curl http://localhost:8080/metrics
```

---

## 📂 目錄結構說明

- `src/domain/`: 核心實體與介面定義（洋蔥最內層）。
- `src/use_cases/`: 業務流程協調邏輯。
- `src/infrastructure/`: 網路、JSON、DNS、Metrics 的具體技術實作（洋蔥最外層）。
- `docs/`: 完整的需求、架構、測試規格與教學手冊。
- `examples/`: 提供 `config.json` 的配置範例。

---

## ⚖️ 授權條款

本專案採用 MIT 授權條款，歡迎作為學習與教學用途使用。
