<div align="center">

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### 네이티브 macOS 멀티트랙 AI 보이스·배경음악·팟캐스트 제작 스튜디오
**7.6 MB DMG · 14 MB 네이티브 Rust/Tauri 앱 (Zero Electron) · Gemini 3.8 TTS & Lyria AI 음악 · 43개 실시간 MCP 도구**

[![Version](https://img.shields.io/badge/release-v1.4.3-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/DMG-7.6%20MB%20%C2%B7%2014%20MB%20App-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20TTS%20%2B%20Lyria-30%20Voices%20%C2%B7%20AI%20BGM-4285F4?style=for-the-badge&logo=google)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-41%20Live%20Tools-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 주요 기능

- **🎙️ Gemini 3.8 Flash TTS（공식 보이스 30종 · 24개 이상 언어）**：모든 보이스가 다국어 자동 인식을 지원하며, 클라우드 보이스 클로닝, 자막/발음 대본 분리, **25종 공식 음성 태그**, 생성 전 비용 예측을 제공합니다.
- **✨ Google Lyria AI 배경음악 생성 및 로컬 라이브러리**：동일한 `GEMINI_API_KEY`로 **Lyria 3 Clip**(30초 · $0.04) 및 **Lyria 3.5**(풀 트랙 · $0.08) 맞춤 BGM을 생성하며, **목표 초 입력(3–240초 자동 페이드아웃 트리밍)**, 로컬 저장, 재생/정지 전환, ★ 즐겨찾기, 이름 변경·삭제를 지원합니다.
- **🎚️ 프로 DAW급 멀티트랙 타임라인 & 2D 볼륨 엔벨로프**：클립 핸들을 **좌우 드래그(페이드 인/아웃) + 상하 드래그(볼륨 0%–150%)**로 직관 제어하고, **피치 유지 배속(0.5x–2.0x)**, 경계선 없는 패널 리사이징, **트랙 상하 드래그 재정렬**, 자동 전환 2탭 인스펙터, **60–120fps GPU 플레이헤드**, **-16 LUFS** 마스터링 및 `.srt` 자막 내보내기를 지원합니다.
- **🎵 API 키 불필요 무료 효과음·BGM 라이브러리**：내장 64종, 🇯🇵 일본 효과음연구소(200+ 무료·키 불필요), 🎬 Envato Mixkit 음악/효과음(키 불필요), Freesound CC0 지원.
- **🤖 43개 실시간 MCP 도구 내장（`heliovox-mcp`）**：Claude / Antigravity / Cursor / Codex에서 Lyria AI 음악 생성을 포함한 모든 기능을 실시간으로 제어할 수 있습니다.
- **🌍 7개 언어 네이티브 UI**：English, 繁體中文, 简体中文, 日本語, 한국어, Español, Français.

## 빠른 시작（macOS）
1. [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest)에서 **`HelioVox_1.4.3_aarch64.dmg`**(또는 `.zip`) 다운로드 후 실행.
2. **환경설정(`Cmd+,`) → AI 엔진 및 키**에 `GEMINI_API_KEY`를 입력하면 바로 시작할 수 있습니다.

---

## 라이선스 — 비상업적 용도 전용（Non-Commercial Only）
**HelioVox Non-Commercial Source-Available License (NC-1.0)**：개인·교육·비영리 연구 전용이며 모든 상업적 이용 및 재판매를 금지합니다([LICENSE](../LICENSE)).

<div align="center">

### Author
Created by **Austin** · [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
