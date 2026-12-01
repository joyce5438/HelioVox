<div align="center">

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### 原生 macOS 多轨 AI 语音、配乐与播客广播制作工作室
**7.6 MB 安装包 · 14 MB 原生 Rust/Tauri 应用（零 Electron 臃肿）· Gemini 3.8 TTS & Lyria AI 配乐 · 43 项实时 MCP 工具**

[![Version](https://img.shields.io/badge/release-v1.4.3-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/DMG-7.6%20MB%20%C2%B7%2014%20MB%20App-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20TTS%20%2B%20Lyria-30%20声线%20%C2%B7%20AI%20配乐-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-41%20项实时工具-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/授权-禁止商用%20Non--Commercial-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · **简体中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 核心特色

- **🎙️ Gemini 3.8 Flash TTS 全功能整合（30 种官方声线 · 24+ 国语言）**：所有声线原生支持多语种自动识别发音，内置云端声线克隆、字幕／发音稿双栏分离、全部 **25 种官方人声动作标签**与生成前费用预估。
- **✨ 内置 Google Lyria AI 配乐生成与本地曲库**：复用同一把 `GEMINI_API_KEY` 调用 **Lyria 3 Clip**（30s · $0.04）或 **Lyria 3.5**（完整曲目 · $0.08），支持**自定义目标秒数（3–240 秒自动平滑淡出裁切）**，自动保存本地列表，支持试听／停止切换、★ 收藏、重命名与删除，BGM／音效轨头一键直达 `✨ AI 生成`。
- **🎚️ 专业 DAW 级多轨时间轴与 2D 音量包络线**：片段支持**左右拖动淡入淡出＋上下拖动调整音量（0%–150%）**、**原音高不变声变速（0.5x–2.0x）**、无边框自由拖拽分割面板、**轨道自由上下拖拽排序**、自动切换双分页属性检查器、**60–120fps GPU 播放头**与置顶高精度时间尺，一键导出 **-16 LUFS** 母带、`.srt` 字幕与分轨 Stems。
- **🎵 庞大免 API Key 免费音效与影视配乐库**：64 款内置免版税广播音效／BGM、🇯🇵 日本 效果音实验室（200+ 免 Key）、🎬 Envato Mixkit 影视配乐与转场音效（免 Key）及 Freesound CC0。
- **🤖 43 项全功能实时 MCP 服务器（`heliovox-mcp`）**：覆盖人声、Lyria AI 配乐、音效库、多轨剪辑与导出，Claude / Antigravity / Cursor / Codex 均可实时协作。
- **🌍 原生 7 国语言界面**：English、繁體中文、简体中文、日本語、한국어、Español、Français。

---

## 快速安装（macOS）

1. 前往 [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) 下载 **`HelioVox_1.4.3_aarch64.dmg`**（或 **`HelioVox-1.4.3-macOS-arm64.zip`**）。
2. 将 **HelioVox.app** 拖入「应用程序」文件夹启动。
3. 打开 **偏好设置（`Cmd+,`）→ AI 引擎与密钥** 填入 `GEMINI_API_KEY` 即可使用。

---

## 授权声明 — 严禁商业使用（Non-Commercial Only）

本项目采用 **HelioVox Non-Commercial Source-Available License (NC-1.0)**：仅限个人学习与非商业用途，严禁任何形式的商业使用、转售或收费托管。详见 [LICENSE](../LICENSE)。

<div align="center">

### 作者 Author
由 **Austin** 设计与开发 · [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
