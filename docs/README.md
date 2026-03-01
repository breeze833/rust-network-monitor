# Rust Network Monitor 文件導覽

本目錄包含 `rust-monitor` 專案的架構設計、需求規格、測試案例以及專為初學者編寫的系列教學文件。

## 📋 專案規格與架構
- **[SPEC.md](./SPEC.md)**: 定義專案的功能需求與 P0/P1/P2 開發進度。
- **[ARCHITECTURE.md](./ARCHITECTURE.md)**: 詳細說明本專案採用的整潔架構 (Clean Architecture) 設計原則。
- **[TESTCASES.md](./TESTCASES.md)**: 記錄自動化與人工測試的驗證標準與場景。

## 🎓 軟體工程教學 (建議閱讀順序)
- **[TUTORIAL_WORKFLOW.md](./TUTORIAL_WORKFLOW.md)**: **入門必讀！** 介紹本專案的演進流程，以及如何利用 Git 標籤進行學習。
- **[TUTORIAL_CLEAN_ARCH.md](./TUTORIAL_CLEAN_ARCH.md)**: 以白話方式解釋整潔架構的核心觀念、優缺點及實作方式。

## 🦀 Rust 語法系列教學
- **[LEARN_RUST_P0.md](./LEARN_RUST_P0.md)**: 基礎篇。學習 Struct, Option, Trait, 以及 Ownership。
- **[LEARN_RUST_P1.md](./LEARN_RUST_P1.md)**: 進階篇。學習 JSON 解析、DNS 解析、以及 HTTP 客戶端實作。
- **[LEARN_RUST_P2.md](./LEARN_RUST_P2.md)**: 整合篇。學習 Axum Web 框架、Prometheus 指標系統、以及非同步併發。

---
*你可以透過 Git 標籤 `P0`, `P1`, `P2` 來回溯不同階段的程式碼與文件狀態。*
