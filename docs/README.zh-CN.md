<div align="center">

- v1.8.0: Canvas and viewport-culled timeline for 5,000+ clips, virtualized script list, and instant vocal cleanup A/B audition.

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### 原生 macOS 与 Windows 多轨 AI 语音、配乐与播客广播制作工作室
**14 MB Universal macOS 安装包 · 原生 Rust/Tauri 应用（零 Electron 臃肿）· Gemini 3.8、Seed TTS 3.0、Fish Audio S3、ElevenLabs & Lyria AI 配乐 · 52 项实时 MCP 工具**

[![Version](https://img.shields.io/badge/release-v1.8.0-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/macOS%20Universal-14%20MB%20DMG-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/4%20大主力%20TTS%20引擎-Gemini%20%C2%B7%20Seed%20%C2%B7%20Fish%20%C2%B7%20ElevenLabs-4285F4?style=for-the-badge)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-52%20项实时工具-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/授权-禁止商用%20Non--Commercial-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · **简体中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 为什么选择 HelioVox？

制作演播室级 AI 播客、配音解说与视频旁白，不该在零散的 API 脚本、杂乱的 WAV 文件夹和错位字幕之间反复折腾。

**HelioVox** 是一款极速轻量的 **原生 macOS 与 Windows（Rust + Tauri v2）** 多轨广播工作站，深度集成 **Google Gemini 3.8 Flash TTS**、**ByteDance Seed TTS 3.0**、**Fish Audio S3 Pro**、**ElevenLabs**、**Google Lyria AI 音乐生成** 与 **Model Context Protocol（MCP）** —— 在精致的 **Apple Liquid Glass + Y2K 广播控台** 界面中直观剪辑，同时让 Claude、Antigravity、Cursor、Codex 等 AI 代理在同一条时间轴上实时协同制作。

---

## 核心功能

- **ElevenLabs v4 与 ElevenLabs Music v2**：生成语音和配乐。
- **跨语言发音检查**：内置 28,729 条台湾／中国大陆用语差异词典、年份检测和个人规则；只修改 TTS 发音稿，不影响字幕。
- **M4A 导出**支持封面和完整 ID3／MP4 元数据；智能 WAV 对齐 SRT 分段提供紧凑／标准模式，可选移除句尾标点。
- **原生 macOS Universal 与 Windows x64**：Windows 内置 FFmpeg，运行时不弹出控制台窗口。

### 🌐 一键剧本多语翻译 ＋ 多语语音克隆（同一份剧本，24+ 国语言发声）
- **一键转换为其他语言**：在**编辑区**或**项目大厅**点击 **`🌐 多语版`**，即可共用同一把 `GEMINI_API_KEY` 通过 **Gemini 3.8 Flash** 将整份剧本翻译成 **24+ 种 Gemini TTS 原生支持语言**（英、中、日、韩、西、法、德、泰、越等）。
- **原班克隆声线跨语发声**：自动另存为全新项目（绝不覆盖原档），完整保留所有角色声线（**含你的克隆声线**）与 BGM／音效轨，保留 `<chuckle>`、`<short pause>` 等情绪标签，并可一键批量生成整集外语配音与精准对齐的 `.srt` 字幕。

### 🎙️ 四大主力 TTS 语音工作室：Gemini 3.8 ＋ Seed TTS 3.0 ＋ Fish Audio S3 ＋ ElevenLabs
- **多轨道四引擎共存**：同一项目内不同说话轨道可同时混用 **Google Gemini 3.8 Flash TTS**、**ByteDance Seed TTS 3.0**、**Fish Audio S3 Pro** 与 **ElevenLabs**（轨道下拉明确标注 `[Gemini]` / `[Seed]` / `[Fish]` / `[EL]`），右侧检视器引擎切换列、情绪标签库与语音控制项自动跟随选中台词的轨道引擎。
- **Google Gemini 3.8 Flash TTS（30 声线 · 24+ 语言）**：全部 30 款官方多语内置声线、云端 **声线克隆**，以及全部 **25 种官方情绪标签**（`<chuckle>`、`<laugh>`、`<short pause>`、`<sigh>` 等）。
- **ByteDance Seed TTS 3.0（40 官方声线 · BytePlus 国际版 & 火山引擎中国版）**：支持 `v3/tts/unidirectional` API、40 款官方音色与自定义克隆 `SpeakerID`、全部 **82 种官方 `[bracket]` 情绪／人声标签**，并支持 Gemini `<tag>` ↔ Seed `[tag]` 双向自动转换。
- **Fish Audio S3 Pro（`s3-pro-free` 免费 API / `s3-pro` / `drama-3`）**：直连 Fish Audio 68 国语言 S3 Pro 引擎（默认支持免费 Fair-Use API），内置 7 大分类声线库（全部／预设女声／预设男声／常用／克隆／社群声线／热门声线）、实时在线搜索官网数万个社群音色＋翻页加载，并自动与 Gemini／Seed 双向转换情绪标签。
- **ElevenLabs（`eleven_v3` / `eleven_multilingual_v2` / `eleven_flash_v2_5` / `eleven_turbo_v2_5`）**：原生内置 **12 组官方音色**、账号克隆音色同步（`/v1/voices`）与**社群声线库实时搜索**（`/v1/shared-voices`）；支持 **Eleven v3 `[方括号]` 情绪标签**与三段稳定度（`Creative / Natural / Robust`）＋语速控制，以及 v2/v2.5 完整 Stability / Similarity / Style / Speed 滑块。
- **可扩展本机与云端引擎（`＋ 新增引擎`）**：内置 **Kokoro-FastAPI（本机）**、**MLX-Audio（本机，支持 IndexTTS 2.5）**、**Qwen TTS Flash（阿里云 DashScope 原生，支持国际站新加坡与中国站北京切换）** 及通用 OpenAI 兼容 `/v1/audio/speech` 自定义服务器。
- **声线库快捷槽与双文本架构**：统一 4 栏多语音色卡、每引擎最多 **8 组常用快捷**、每卡自带 **`Apply ▾`** 指定轨道或新建轨道；`display_text` 与 `tts_text` 分离管理，支持逐句重抽（Take 历史）与批量合成及费用预估。

### ✨ 内置 Google Lyria AI 音乐生成器与本地曲库
- 共用同一把 `GEMINI_API_KEY`，通过 **Lyria 3 Clip**（30 秒 · \$0.04）或 **Lyria 3.5**（完整曲目 · \$0.08）生成 **44.1 kHz 立体声专属 BGM、片头与氛围垫乐**。
- **自定义目标时长（3–240 秒）**：输入精确秒数，较短片段自动以 FFmpeg 平滑淡出裁切。
- **持久化本地 AI 曲库**：自动本地保存，支持单通道**试听／停止**、**一键插入时间轴**、**★ 收藏**、**就地重命名**与删除，BGM／音效轨头自带 **`✨ AI 生成`** 快捷按钮。

### 🎚️ 专业 DAW 多轨时间轴、智能剪辑与母带导出
- **✨ 智能剪辑套件**：
  - **单片段自动去句首尾空白**：精准裁剪每个独立语音片段自身的句首句尾空白，绝不破坏片段之间自然的对话间隔。
  - **一键智能压低 BGM（Auto-Ducking）**：自动检测人声段落并平滑压低背景音乐音量。
  - **自动交错重排与联动推移（Ripple Edit）**：按自定义间距一键重排多说话者对话轨。
- **2D 可视化音量包络与淡入淡出控点**：水平拖动调节淡入／淡出斜坡、垂直拖动或拖动音量线实时调节 0%–150% 音量并显示 HUD。
- **保音高变速（`0.5x–2.0x`）**：单个片段或整条轨道均可加速／减速不变调。
- **弹性工作区与母带导出（`Cmd+E`）**：无边框拖拽调面板、轨道拖拽排序、**60–120fps GPU 播放头**、**100 步撤销／重做**、分割（`Cmd+B`），一键 **-16 LUFS** 广播级 MP3／WAV 导出（附精准 `.srt` 字幕与可选分轨 Stems）。

### 🎵 海量免密钥免费音效与视频配乐库
- **★ 常用收藏**：永久收藏来自任意来源（含 AI 配乐）的常用音效。
- **64 组内置免版税广播音效与 BGM**：100% 离线 CC0。
- **🇯🇵 日本 効果音ラボ（SoundEffect-Lab）**：6 大分类 200+ 款商用免费日系音效 —— **免 API Key**。
- **🎬 Envato Mixkit 视频配乐与音效**、**🎧 Unminus 精选免费配乐**、**🌐 Openverse CC0 官方音频 API** —— **全部免 API Key**，另支持选填 Freesound。

### 🤖 内置 52 项实时 MCP 工具，100% AI 可操作
- 内置原生 Rust **`heliovox-mcp`** 二进制（`HelioVox.app/Contents/MacOS/heliovox-mcp`）。
- **52 项全功能 MCP 工具 ＋ 2 项资源 ＋ 2 组提示词模板**：项目、轨道、片段、声线、免费音效、**Lyria AI 配乐**、**自动去空白**、**智能压低 BGM**、**实时播放控制**与导出均可由 **Claude Desktop、Antigravity、Cursor、Windsurf 或 Codex** 实时驱动。
- **✦ Live AI Co-Pilot 实时光晕追踪**：外部 AI 通过 MCP 编辑时间轴时，顶部滑出毛玻璃 `✦ AI Co-Pilot` 提示，同时被编辑的片段或台词卡片闪烁 1.4 秒金色流光边框。

### 🌍 原生 7 国语言界面
支持 **English（默认）**、**繁體中文**、**简体中文**、**日本語**、**한국어**、**Español**、**Français** 无缝切换。

---

## 快速开始（macOS／Windows）

**Windows：** 从 [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) 下载并运行 **`HelioVox_1.8.0_x64-setup.exe`**，内含 FFmpeg。首次启动若出现 Windows SmartScreen 警告，请点击 **“更多信息”→“仍要运行”**。

**macOS:**

1. 前往 [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest) 下载 **`HelioVox_1.8.0_universal.dmg`**（或 **`HelioVox-1.8.0-macOS-universal.zip`**）。
2. 将 **HelioVox.app** 拖入 `/Applications` 并启动。
3. 打开 **偏好设置（`Cmd+,`）→ AI 引擎与密钥** 填入 `GEMINI_API_KEY`。
4. 可选：在 **偏好设置 → MCP 与 AI 代理** 一键复制 `mcp_config.json` 接入 Claude／Cursor／Antigravity！

---

## 从源码构建

```bash
git clone https://github.com/joyce5438/HelioVox.git
cd HelioVox
npm install
cargo build --release --manifest-path src-tauri/Cargo.toml --bin heliovox-mcp
npx tauri build --bundles app,dmg
```

---

## 授权协议 — 禁止商用（Non-Commercial Only）

本项目采用 **HelioVox Non-Commercial Source-Available License (NC-1.0)**：
- ✅ 免费供**个人、教育与非商业研究**使用。
- ❌ 未经作者事先书面许可，**严禁商业使用、转售、付费 SaaS 托管或商业再分发**。详见 [LICENSE](../LICENSE)。

---

<div align="center">

### 作者

Created with ☀️ by **Austin**  
关注 X（Twitter）：[**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
