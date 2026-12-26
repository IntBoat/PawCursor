<div align="center">

<img src="docs/banner.png" alt="PawCursor 宣传横幅" width="100%" />

# 🐾 PawCursor

**一款轻量、纯程序实时渲染的 Windows 桌面宠物，以更细腻生动的动画随时陪伴你的鼠标光标。**

[![繁體中文](https://img.shields.io/badge/README-繁體中文-64748B?style=flat-square)](README.md)
[![English](https://img.shields.io/badge/README-English-64748B?style=flat-square)](README.en.md)
[![简体中文](https://img.shields.io/badge/README-简体中文-2B8AE2?style=flat-square)](README.zh-CN.md)
[![日本語](https://img.shields.io/badge/README-日本語-64748B?style=flat-square)](README.ja.md)

![Rust](https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat-square&logo=windows&logoColor=white)
![Memory](https://img.shields.io/badge/内存-~3.5%20MB%20RAM-10B981?style=flat-square)
![Single Binary](https://img.shields.io/badge/发行形式-单一可执行文件-2B8AE2?style=flat-square)
![Version](https://img.shields.io/badge/版本-1.1.0-1E293B?style=flat-square)

<br />

<img src="docs/demo.gif" alt="PawCursor 动态展示" width="760" />

</div>

---

## ✨ 核心特性

| 功能亮点 | 详细说明 |
| :--- | :--- |
| **🐾 6 种角色 × 12+ 内置造型** | 内置猫咪（*Midnight、Marmalade、Tuxedo、Calico、Siamese、Smoke、Santa Paws*）、狐狸、兔子、熊、小狗，以及自定义 **图片 / 表情符号** 贴纸，全部由 HLSL SDF 着色器实时程序化渲染。 |
| **🏃 更细腻的动画显示与跑步速度控制** | 提供更加细腻流畅的动作过渡与姿态细节，并可自由控制**跑步速度**。支持走路／跑步平滑切换、左／右／中键爪子拍击、长按拖拽、滚轮翻滚、轻摇呼噜、猛摇头晕、音量键气泡说话、毛线球玩具与闲置小睡。 |
| **⌨️ 贴心的打字陪伴模式** | **打字时先让开**：打字时自动离开当前窗口到一旁安静休息；遇到全屏或挡住输入光标时会主动避让；切换不同窗口或**多显示器环境**（窗口 A → 窗口 B）会自动跟随换位。也可切换为 **跟随输入光标** 模式。 |
| **🎨 内置 PawCursor Studio 自定义界面** | 实时 Direct3D 11 预览舞台（拖拽转向、显示骨架、试播全部 16 种动作），自由定制花纹、毛色、眼睛、体型、配件、口头禅与**跑步速度**，内置 **4 国语言界面**（`繁體中文`、`English`、`简体中文`、`日本語`）。 |
| **⚡ 仅约 3.5 MB RAM・单一可执行文件** | 以**单一免安装可执行文件**在系统托盘后台静默运行，仅占用约 **3.5 MB 内存**——纯原生 Rust + D3D11 程序化渲染、纯代码实时合成 PCM 音效（无需 `.wav`）、内存实时生成图标（无需 `.ico`），闲置自动降频省电。 |

---

## 🎨 PawCursor Studio 设置界面

<div align="center">
  <img src="docs/studio.png" alt="PawCursor Studio 设置界面" width="840" />
</div>

点击系统托盘中的蓝色爪印图标并选择 **自定义…** 即可打开 **PawCursor Studio**：
- **造型标签页** — 从 12 种内置风格中挑选，点击 **惊喜一下** 随机生成，或微调毛色花纹（单色、虎斑、奶牛、斑块、重点色、斑点）、瞳孔与体型比例、配件（项圈铃铛、蝴蝶结、圣诞帽）、贴纸边框与说话内容。
- **光标标签页** — 自由调整大小、不透明度与**跑步速度**，并可设置隐藏原始箭头、点击圆点、**打字时先让开**、**跟随输入光标**、离开小睡、合成音效音量与 **开机时启动**。

---

## 🎮 桌面交互一览

| 操作触发 | 宠物反应 |
| :--- | :--- |
| 慢速 / 快速移动鼠标 | 更细腻流畅的 **走路** ↔ **跑步** 姿态切换，并可自由控制跑步速度 |
| 左键 / 右键 / 中键点击 | **左掌** / **右掌** / **双掌** 拍击并附带动态拍地笔触 |
| 长按拖拽（左键或右键） | 紧跟鼠标呈现生动的 **拖拽** 互动动画 |
| 滚动滚轮 | 蜷缩成一团 **翻滚** |
| 轻轻摇晃 / 用力摇晃鼠标 | **呼噜转身** / 头晕 **旋转跌落** |
| 调整系统音量键 | 弹出专属对话气泡并播放程序合成的动物叫声 |
| 系统托盘 → *丢一颗毛线球* | 丢出可交互的物理毛线球让宠物追逐玩耍 |
| 闲置不动 | 先坐下等待，随后安稳 **睡着**（自动降频省电） |
| 全局快捷键 | **`Ctrl + Alt + Win + C`** 随时在任意窗口开关 PawCursor |

---

## 🚀 快速开始

### 系统要求
- **Windows 10 / 11**（x64，支持 Direct3D 11，并提供 WARP 软件渲染回退）
- **Rust 工具链**（Edition 2024，MSVC 目标）

### 编译与运行

```bash
# 编译优化发行版
cargo build --release

# 启动 PawCursor
.\target\release\PawCursor.exe
```

### 运行内置自动化自测

PawCursor 内置 **56 项逻辑与交互行为自测**（动作状态机、走路／跑步切换、拖拽动作、打字避让、多显示器窗口 A→B 跟随、PCM 合成音效与配置持久化）：

```bash
cargo run --release -- --selftest
```

### 配置存储
- 设置与自定义造型保存于 **`%APPDATA%\PawCursor\`**（`settings.json` 与 `styles.json`）。
- 可通过环境变量 `PAWCURSOR_DIR` 自定义配置目录路径。

---

## 🧱 项目架构

| 文件 | 职责说明 |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | 60 FPS / 闲置降频主循环、打字避让与多显示器调度、托盘命令分发 |
| [`src/follower.rs`](src/follower.rs) | 光标追随物理、可调跑步速度、走路／跑步平滑过渡与交互状态机 |
| [`src/pose.rs`](src/pose.rs) | 程序化骨架系统、16 种细腻动作片段、6 种动物外观与配件几何 |
| [`src/render.rs`](src/render.rs) & [`src/cat.hlsl`](src/cat.hlsl) | Direct3D 11 SDF 渲染引擎、HLSL 字节码缓存与预乘 Alpha 分层窗口输出 |
| [`src/studio.rs`](src/studio.rs) | 原生 Win32 高 DPI 无闪烁自定义界面、实时 D3D11 预览与渐进缩略图缓存 |
| [`src/overlay.rs`](src/overlay.rs) | 穿透点击分层窗口与对话气泡、系统托盘菜单、模态定时器与程序化应用图标 |
| [`src/platform.rs`](src/platform.rs) | Win32 输入轮询、多显示器工作区与窗口避让、输入光标检测、WASAPI 音量与开机自启 |
| [`src/sound.rs`](src/sound.rs) | 纯 Rust 程序化 PCM 音效合成器（支持实时音量缩放与内存缓存） |
| [`src/yarn.rs`](src/yarn.rs) | 交互式物理毛线球覆盖窗口 |
| [`src/model.rs`](src/model.rs) | 造型与设置数据模型、12 组内置预设与 JSON 持久化 |
| [`src/i18n.rs`](src/i18n.rs) | `zh-TW`、`en`、`zh-CN`、`ja` 四语言界面本地化 |
| [`src/selftest.rs`](src/selftest.rs) | 56 项自动化逻辑自测套件（`--selftest`） |

---

## 🙏 参考与致谢

本项目参考自 [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor)。

---

## ☕ 支持作者

如果你喜欢 **PawCursor**，欢迎请我喝杯咖啡支持开发：

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-zedo-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=000000)](https://buymeacoffee.com/zedo)
