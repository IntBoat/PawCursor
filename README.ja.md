<div align="center">

<img src="docs/banner.png" alt="PawCursor バナー" width="100%" />

# 🐾 PawCursor

**より繊細でなめらかなアニメーションでカーソルを追いかける、軽量・プロシージャル描画の Windows デスクトップペット。**

[![繁體中文](https://img.shields.io/badge/README-繁體中文-64748B?style=flat-square)](README.md)
[![English](https://img.shields.io/badge/README-English-64748B?style=flat-square)](README.en.md)
[![简体中文](https://img.shields.io/badge/README-简体中文-64748B?style=flat-square)](README.zh-CN.md)
[![日本語](https://img.shields.io/badge/README-日本語-2B8AE2?style=flat-square)](README.ja.md)

![Rust](https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat-square&logo=windows&logoColor=white)
![Memory](https://img.shields.io/badge/メモリ-~3.5%20MB%20RAM-10B981?style=flat-square)
![Single Binary](https://img.shields.io/badge/配布形式-単一実行ファイル-2B8AE2?style=flat-square)
![Version](https://img.shields.io/badge/Version-1.1.0-1E293B?style=flat-square)

<br />

<img src="docs/demo.gif" alt="PawCursor ライブデモ" width="760" />

</div>

---

## ✨ 主な特徴

| 機能 | 内容 |
| :--- | :--- |
| **🐾 6種類の動物・12以上のプリセット** | 猫（*Midnight、Marmalade、Tuxedo、Calico、Siamese、Smoke、Santa Paws*）、キツネ、ウサギ、クマ、子犬に加え、自分の **画像 / 絵文字** ステッカーにも対応。すべて HLSL SDF シェーダーでリアルタイム描画されます。 |
| **🏃 より繊細なアニメーション＆走る速さ調整** | よりきめ細かく自然なモーション表現を備え、**走る速さ**を自在にコントロール可能。歩く／走るの滑らかな切替、左・右・中クリックの前足タップ、ドラッグ反応、スクロールで丸まる、ゴロゴロ、目が回る、音量キーでおしゃべり、毛糸玉、放置時の昼寝を搭載。 |
| **⌨️ スマートな入力サポート** | **入力中はどく**：タイピングが始まるとアクティブウィンドウの外で静かに待機。フルスクリーン時や入力キャレットを遮る場合は自動で別コーナーへ退避し、**マルチモニター環境**でのウィンドウ切替（A → B）にも追従します。**入力カーソルを追う** モードも選択可能。 |
| **🎨 内蔵 PawCursor Studio** | リアルタイム Direct3D 11 プレビュー（ドラッグ回転・ボーン表示・全16アクション再生）、模様・配色・体型・アクセサリー・セリフ・**走る速さ**の調整に対応し、**4言語 UI**（`繁體中文`、`English`、`简体中文`、`日本語`）を内蔵。 |
| **⚡ 約 3.5 MB RAM・単一実行ファイル** | タスクトレイで静かに常駐する**単一ポータブル実行ファイル**。メモリ使用量はわずか**約 3.5 MB**——純 Rust + D3D11 プロシージャル描画、純 Rust PCM 効果音（`.wav` 不要）、メモリ生成アイコン（`.ico` 不要）、待機時自動省電力制御。 |

---

## 🎨 PawCursor Studio カスタマイズ画面

<div align="center">
  <img src="docs/studio.png" alt="PawCursor Studio 画面" width="840" />
</div>

タスクトレイの肉球アイコンから **カスタマイズ…** を開くと、**PawCursor Studio** が起動します：
- **スタイルタブ** — 12種類のプリセット選択、**おまかせ** 生成、毛並み模様（単色、キジトラ、タキシード、ぶち、ポイント、斑点）、色、目・耳・しっぽ・ふさふさ度、アクセサリー（首輪と鈴、リボン、サンタ帽）、ふちどり、セリフを自由に調整。
- **カーソルタブ** — サイズ、不透明度、**走る速さ**、標準矢印の非表示、クリック点表示、**入力中はどく**、**入力カーソルを追う**、昼寝、効果音・音量、**Windows 起動時に開く** を設定。

---

## 🎮 デスクトップでのリアクション

| 操作 | リアクション |
| :--- | :--- |
| マウスをゆっくり / 速く動かす | より繊細で自然な **歩く** ↔ **走る** 切替（走る速さの調整に対応） |
| 左 / 右 / 中クリック | **左前足** / **右前足** / **両前足** でタップ（エフェクト付き） |
| 長押しドラッグ（左または右ボタン） | カーソルに追従する豊かな **ドラッグ** アニメーション |
| マウスホイール | くるんと **転がる** |
| やさしく振る / 強く振る | **ゴロゴロ回転** / 目が回って **回転落下** |
| 音量キーを押す | 吹き出しにセリフを表示し、プロシージャル音声で鳴く |
| トレイメニュー → *毛糸玉を投げる* | 物理演算で転がる毛糸玉を追いかけて遊ぶ |
| しばらく操作しない | お座りしたあと **眠る**（自動省電力モード） |
| グローバルショートカット | **`Ctrl + Alt + Win + C`** でどこからでもオン / オフ切替 |

---

## 🚀 クイックスタート

### 動作環境
- **Windows 10 / 11**（x64、Direct3D 11 対応・WARP ソフトウェアフォールバック付き）
- **Rust ツールチェーン**（Edition 2024、MSVC ターゲット）

### ビルド＆起動

```bash
# リリースビルド
cargo build --release

# PawCursor を起動
.\target\release\PawCursor.exe
```

### 自動セルフテストの実行

アニメーション、歩行・走行切替、ドラッグ動作、入力避け、マルチモニター A→B 追従、PCM 音声合成、保存処理を検証する **56項目の自動テスト** を内蔵しています：

```bash
cargo run --release -- --selftest
```

### 設定ファイルの保存先
- 設定とカスタムスタイルは **`%APPDATA%\PawCursor\`**（`settings.json` / `styles.json`）に保存されます。
- 環境変数 `PAWCURSOR_DIR` を設定すると保存先フォルダを変更できます。

---

## 🧱 アーキテクチャ

| ファイル | 役割 |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | 60 FPS / 省電力メインループ、入力避け・マルチモニター制御、トレイ操作 |
| [`src/follower.rs`](src/follower.rs) | カーソル追従物理、走る速さ調整、歩行・走行の滑らかな遷移と状態管理 |
| [`src/pose.rs`](src/pose.rs) | プロシージャル骨格リグ、16種類の繊細なアクション、6動物とアクセサリー形状 |
| [`src/render.rs`](src/render.rs) & [`src/cat.hlsl`](src/cat.hlsl) | Direct3D 11 SDF レンダラー、HLSL バイトコードキャッシュ、乗算済みアルファ描画 |
| [`src/studio.rs`](src/studio.rs) | ネイティブ Win32 高 DPI ちらつきレス Studio UI、リアルタイム D3D11 プレビュー |
| [`src/overlay.rs`](src/overlay.rs) | 透過オーバーレイ＆吹き出しウィンドウ、タスクトレイ、モーダルタイマー、プロシージャルアイコン |
| [`src/platform.rs`](src/platform.rs) | Win32 入力取得、マルチモニター作業領域・ウィンドウ回避、キャレット検出、WASAPI 音量、自動起動 |
| [`src/sound.rs`](src/sound.rs) | 純 Rust 製プロシージャル PCM 効果音シンセサイザー（音量スケーリング＆キャッシュ対応） |
| [`src/yarn.rs`](src/yarn.rs) | インタラクティブ毛糸玉オーバーレイウィンドウ |
| [`src/model.rs`](src/model.rs) | スタイル＆設定データモデル、12プリセットと JSON 永続化 |
| [`src/i18n.rs`](src/i18n.rs) | `zh-TW`・`en`・`zh-CN`・`ja` の4言語ローカライズ |
| [`src/selftest.rs`](src/selftest.rs) | 56項目の自動検証テストスイート（`--selftest`） |

---

## 🙏 参考・クレジット

本プロジェクトは [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor) を参考にしています。

---

## ☕ サポート

**PawCursor** を気に入っていただけたら、ぜひコーヒー1杯で開発を応援してください：

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-zedo-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=000000)](https://buymeacoffee.com/zedo)
