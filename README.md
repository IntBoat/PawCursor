<div align="center">

<img src="docs/banner.png" alt="PawCursor 宣傳橫幅" width="100%" />

# 🐾 PawCursor

**一款輕量、純程式即時渲染的 Windows 桌面寵物，以更細膩生動的動畫隨時陪伴你的滑鼠游標。**

[![繁體中文](https://img.shields.io/badge/README-繁體中文-2B8AE2?style=flat-square)](README.md)
[![English](https://img.shields.io/badge/README-English-64748B?style=flat-square)](README.en.md)
[![简体中文](https://img.shields.io/badge/README-简体中文-64748B?style=flat-square)](README.zh-CN.md)
[![日本語](https://img.shields.io/badge/README-日本語-64748B?style=flat-square)](README.ja.md)

![Rust](https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat-square&logo=windows&logoColor=white)
![Memory](https://img.shields.io/badge/記憶體-~3.5%20MB%20RAM-10B981?style=flat-square)
![Single Binary](https://img.shields.io/badge/發行形式-單一執行檔-2B8AE2?style=flat-square)
![Version](https://img.shields.io/badge/版本-1.1.0-1E293B?style=flat-square)

<br />

<img src="docs/demo.gif" alt="PawCursor 動態展示" width="760" />

</div>

---

## ✨ 核心特色

| 功能亮點 | 詳細說明 |
| :--- | :--- |
| **🐾 6 種角色 × 12+ 內建造型** | 內建貓咪（*Midnight、Marmalade、Tuxedo、Calico、Siamese、Smoke、Santa Paws*）、狐狸、兔子、熊、小狗，以及自訂 **圖片 / 表情符號** 貼紙，全部由 HLSL SDF 著色器即時程序化繪製。 |
| **🏃 更細膩的動畫顯示與跑步速度控制** | 提供更加細膩流暢的動作過渡與姿態細節，並可自由控制**跑步速度**。支援走路／跑步平滑切換、左／右／中鍵爪子拍擊、長按拖曳、滾輪翻滾、輕搖呼嚕、猛搖頭暈、音量鍵對話氣泡、毛線球玩具與閒置小睡。 |
| **⌨️ 貼心的打字陪伴模式** | **打字時先讓開**：開始打字會離開目前視窗到旁邊安靜休息；遇到全螢幕或擋到輸入游標時會主動跑開；切換不同視窗或**多顯示器環境**（視窗 A → 視窗 B）會自動跟隨換位。也可切換為 **跟隨輸入游標** 模式。 |
| **🎨 內建 PawCursor Studio 自定介面** | 即時 Direct3D 11 預覽舞台（拖曳轉向、顯示骨架、試播全部 16 種動作），自由調整花紋、毛色、眼睛、體型、配件、口頭禪與**跑步速度**，並內建 **4 國語言介面**（`繁體中文`、`English`、`简体中文`、`日本語`）。 |
| **⚡ 僅約 3.5 MB RAM・單一執行檔** | 以**單一免安裝執行檔**於系統匣背景靜默運作，僅佔用約 **3.5 MB 記憶體**——純原生 Rust + D3D11 程序化渲染、純程式碼即時合成 PCM 音效（無需 `.wav`）、記憶體即時生成圖示（無需 `.ico`），閒置自動降頻省電。 |

---

## 🎨 PawCursor Studio 設定介面

<div align="center">
  <img src="docs/studio.png" alt="PawCursor Studio 設定介面" width="840" />
</div>

點擊系統匣中的藍色爪印圖示並選擇 **自定…** 即可開啟 **PawCursor Studio**：
- **造型分頁** — 從 12 種內建風格挑選，點擊 **驚喜一下** 隨機生成，或細部調整毛色花紋（單色、虎斑、賓士、斑塊、重點色、斑點）、瞳孔與體型比例、配件（項圈鈴鐺、蝴蝶結、聖誕帽）、貼紙邊框與說話內容。
- **游標分頁** — 自由調整大小、不透明度與**跑步速度**，並可設定隱藏原始箭頭、點擊圓點、**打字時先讓開**、**跟隨輸入游標**、離開小睡、合成音效音量與 **開機時啟動**。

---

## 🎮 桌面互動一覽

| 操作觸發 | 寵物反應 |
| :--- | :--- |
| 慢速 / 快速移動滑鼠 | 更細膩流暢的 **走路** ↔ **跑步** 姿態切換，並可自由控制跑步速度 |
| 左鍵 / 右鍵 / 中鍵點擊 | **左掌** / **右掌** / **雙掌** 拍擊並附帶動態拍地筆觸 |
| 長按拖曳（左鍵或右鍵） | 緊跟著滑鼠執行生動的 **拖曳** 互動動畫 |
| 滾動滾輪 | 蜷縮成一團 **翻滾** |
| 輕輕搖晃 / 用力搖晃滑鼠 | **呼嚕轉身** / 頭暈 **旋轉跌落** |
| 調整系統音量鍵 | 彈出專屬對話氣泡並播放程式合成的動物叫聲 |
| 系統匣 → *丟一顆毛線球* | 丟出可互動的物理毛線球讓寵物追逐玩耍 |
| 閒置不動 | 先坐下等待，隨後安穩 **睡著**（自動降頻省電） |
| 全域快捷鍵 | **`Ctrl + Alt + Win + C`** 隨時在任何視窗開關 PawCursor |

---

## 🚀 快速開始

### 系統需求
- **Windows 10 / 11**（x64，支援 Direct3D 11，並具備 WARP 軟體渲染備援）
- **Rust 工具鏈**（Edition 2024，MSVC 目標）

### 編譯與執行

```bash
# 編譯最佳化發行版
cargo build --release

# 啟動 PawCursor
.\target\release\PawCursor.exe
```

### 執行內建自動化測試

PawCursor 內建 **56 項邏輯與互動行為自測**（動作狀態機、走路／跑步切換、拖曳動作、打字避讓、多顯示器視窗 A→B 跟隨、PCM 合成音效與設定儲存）：

```bash
cargo run --release -- --selftest
```

### 設定檔位置
- 設定與自訂造型會儲存於 **`%APPDATA%\PawCursor\`**（`settings.json` 與 `styles.json`）。
- 可透過環境變數 `PAWCURSOR_DIR` 自訂設定目錄位置。

---

## 🧱 專案架構

| 檔案 | 職責說明 |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | 60 FPS / 閒置降頻主迴圈、打字避讓與多顯示器調度、系統匣指令處理 |
| [`src/follower.rs`](src/follower.rs) | 游標追隨物理、可調跑步速度、走路／跑步平滑過渡與互動狀態機 |
| [`src/pose.rs`](src/pose.rs) | 程序化骨架系統、16 種細膩動作片段、6 種動物外觀與配件幾何 |
| [`src/render.rs`](src/render.rs) & [`src/cat.hlsl`](src/cat.hlsl) | Direct3D 11 SDF 渲染引擎、HLSL 位元組碼快取與預乘 Alpha 分層視窗輸出 |
| [`src/studio.rs`](src/studio.rs) | 原生 Win32 高 DPI 無閃動自定介面、即時 D3D11 預覽與漸進縮圖快取 |
| [`src/overlay.rs`](src/overlay.rs) | 穿透點擊分層視窗與對話氣泡、系統匣選單、模態計時器與程式化應用圖示 |
| [`src/platform.rs`](src/platform.rs) | Win32 輸入偵測、多顯示器工作區與視窗避讓、輸入游標偵測、WASAPI 音量與開機啟動 |
| [`src/sound.rs`](src/sound.rs) | 純 Rust 程序化 PCM 音效合成器（支援即時音量縮放與記憶體快取） |
| [`src/yarn.rs`](src/yarn.rs) | 互動式物理毛線球覆蓋視窗 |
| [`src/model.rs`](src/model.rs) | 造型與設定資料結構、12 組內建預設與 JSON 讀寫 |
| [`src/i18n.rs`](src/i18n.rs) | `zh-TW`、`en`、`zh-CN`、`ja` 四語系介面翻譯 |
| [`src/selftest.rs`](src/selftest.rs) | 56 項自動化邏輯自測套件（`--selftest`） |

---

## 🙏 參考與致謝

本專案參考自 [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor)。

---

## ☕ 支持作者

如果你喜歡 **PawCursor**，歡迎請我喝杯咖啡支持開發：

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-zedo-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=000000)](https://buymeacoffee.com/zedo)
