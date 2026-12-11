<div align="center">

- v1.8.0: Canvas and viewport-culled timeline for 5,000+ clips, virtualized script list, and instant vocal cleanup A/B audition.

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### 네이티브 macOS·Windows 멀티트랙 AI 보이스·배경음악·팟캐스트 제작 스튜디오
**14 MB Universal macOS DMG · 네이티브 Rust/Tauri 앱 (Zero Electron) · Gemini 3.8, Seed TTS 3.0, Fish Audio S3, ElevenLabs & Lyria AI 음악 · 52개 실시간 MCP 도구**

[![Version](https://img.shields.io/badge/release-v1.8.0-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/macOS%20Universal-14%20MB%20DMG-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20%2B%20Seed%203.0%20%2B%20Fish%20S3-70%20Voices%20%C2%B7%20Lyria%20BGM-4285F4?style=for-the-badge)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-52%20Live%20Tools-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## 주요 기능

- 음성 생성용 **ElevenLabs v4**와 음악 생성용 **ElevenLabs Music v2**.
- **언어 간 발음 검사기**: 대만／중국 본토 용어 차이 28,729개가 담긴 내장 사전, 연도 감지와 개인 규칙 지원. TTS 텍스트만 수정하며 자막은 변경하지 않습니다.
- 표지 이미지와 전체 ID3／MP4 메타데이터를 포함한 **M4A 내보내기**. WAV에 맞춘 스마트 SRT 분할은 간결／표준 모드와 끝 문장부호 제거 옵션을 지원합니다.
- **네이티브 macOS Universal 및 Windows x64**: Windows에 FFmpeg가 포함되며 콘솔 창이 뜨지 않습니다.

### 🌐 원클릭 다국어 대본 번역 ＋ 다국어 보이스 클로닝 (하나의 대본 → 24+ 언어 발성)
- **원클릭 다국어 프로젝트 변환**: 스튜디오 또는 프로젝트 허브에서 **`🌐 다국어 변환`** 클릭 한 번으로 기존 `GEMINI_API_KEY`와 **Gemini 3.8 Flash**를 통해 전체 대본을 **24+ Gemini TTS 언어**로 자연스럽게 번역합니다.
- **동일한 복제 보이스로 다국어 더빙**: 원본을 덮어쓰지 않고 새 프로젝트로 복제하며, 기존 화자 보이스(**복제 보이스 포함**)·BGM/효과음 트랙·`<chuckle>` 등 감정 태그를 모두 유지하고 원클릭 일괄 더빙＋`.srt` 자막까지 생성합니다.

### 🎙️ 4대 메인 TTS 스튜디오: Gemini 3.8 ＋ Seed TTS 3.0 ＋ Fish Audio S3 ＋ ElevenLabs
- **트랙별 4엔진 공존**: 한 프로젝트 안에서 **Google Gemini 3.8 Flash TTS**, **ByteDance Seed TTS 3.0**, **Fish Audio S3 Pro**, **ElevenLabs**를 화자 트랙별로 동시 혼합 사용(`[Gemini]` / `[Seed]` / `[Fish]` / `[EL]` 표시 및 인스펙터 자동 연동).
- **Google Gemini 3.8 Flash TTS (30 보이스 · 24+ 언어)**: 공식 30종 다국어 보이스, 클라우드 보이스 클로닝, 25종 감정 태그(`<chuckle>`, `<laugh>`, `<short pause>`, `<sigh>` 등).
- **ByteDance Seed TTS 3.0 (공식 40 보이스 · BytePlus & Volcengine)**: 공식 `v3/tts/unidirectional` API, 40종 공식 보이스 + 커스텀 `SpeakerID`, **82종 공식 `[bracket]` 감정 태그**, Gemini `<tag>` ↔ Seed `[tag]` 양방향 자동 변환.
- **Fish Audio S3 Pro (`s3-pro-free` 무료 API / `s3-pro` / `drama-3`)**: 68개 언어 S3 Pro 엔진, 수만 개 커뮤니티 보이스 실시간 검색·인기 차트·7개 카테고리 보이스 스튜디오 및 자동 태그 변환 지원.
- **ElevenLabs (`eleven_v3` / `eleven_multilingual_v2` / `eleven_flash_v2_5` / `eleven_turbo_v2_5`)**: 공식 프리셋 **12종 보이스**, 내 클론 보이스 동기화(`/v1/voices`), 커뮤니티 보이스 라이브러리 검색(`/v1/shared-voices`), **Eleven v3 `[bracket]` 오디오 태그** 및 모델별 Voice Settings 지원.
- **확장 가능한 로컬/클라우드 엔진 (`＋ 엔진 추가`)**: **Kokoro-FastAPI**, **MLX-Audio (IndexTTS 2.5 지원)**, **Qwen TTS Flash (Alibaba Cloud DashScope 네이티브 · 싱가포르/베이징 리전 전환)** 및 OpenAI 호환 `/v1/audio/speech` 서버를 자유롭게 추가할 수 있습니다.
- **보이스 스튜디오 퀵슬롯 & 듀얼 텍스트**: 엔진별 최대 8개 즐겨찾기 퀵슬롯, 카드별 **`Apply ▾`** 트랙 바로 적용/새 트랙 생성, `display_text`/`tts_text` 분리 편집 및 한 줄/일괄 생성＋사전 비용 예측.

### ✨ 내장 Google Lyria AI 음악 생성기 & 로컬 라이브러리
- 동일한 `GEMINI_API_KEY`로 **Lyria 3 Clip**(\$0.04) / **Lyria 3.5**(\$0.08) 44.1 kHz 스테레오 BGM 생성, 3–240초 맞춤 길이, 즐겨찾기 및 로컬 관리 지원.

### 🎚️ 프로 DAW 멀티트랙 타임라인, 스마트 편집 & 마스터링
- **✨ 스마트 편집**: 클립별 **앞뒤 무음 자동 트리밍**(클립 간 자연 간격 유지), **원클릭 스마트 BGM 오토 더킹**, 자동 교차 재배치 및 리플 편집.
- **2D 볼륨 엔벨로프 & 페이드 핸들**, **음높이 유지 배속(`0.5x–2.0x`)**, **60–120fps GPU 플레이헤드**, **100단계 Undo/Redo**, **-16 LUFS** MP3/WAV＋`.srt`＋Stems 내보내기.

### 🎵 API 키 없는 무료 효과음 & BGM 라이브러리
- **내장 64종 CC0**, **🇯🇵 일본 효과음 연구소(200+)**, **🎬 Envato Mixkit**, **🎧 Unminus**, **🌐 Openverse CC0** 무료 제공.

### 🤖 52개 실시간 MCP 도구 & 라이브 AI Co-Pilot
- `HelioVox.app`에 네이티브 Rust **`heliovox-mcp`** 내장. Claude·Antigravity·Cursor·Codex에서 52개 도구를 실시간 제어하며, 편집 시 상단 **`✦ AI Co-Pilot`** 알림과 1.4초 골드 글로우가 표시됩니다.

---

## 빠른 시작 (macOS / Windows)

**Windows:** [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest)에서 **`HelioVox_1.8.0_x64-setup.exe`**를 다운로드하여 실행하세요. FFmpeg가 포함되어 있습니다. 처음 실행할 때 Windows SmartScreen 경고가 나타나면 **「추가 정보」→「실행」**을 선택하세요.

**macOS:**

1. [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest)에서 **`HelioVox_1.8.0_universal.dmg`** (또는 **`HelioVox-1.8.0-macOS-universal.zip`**) 다운로드.
2. **HelioVox.app**을 `/Applications`로 드래그 후 실행.
3. **환경설정 (`Cmd+,`) → AI 엔진 & 키**에 `GEMINI_API_KEY` 입력.

---

## 라이선스 — 비상업적 용도 한정 (Non-Commercial Only)

**HelioVox Non-Commercial Source-Available License (NC-1.0)**에 따라 개인·교육·비상업 연구용으로 무료 제공되며 상업적 이용 및 재판매는 금지됩니다([LICENSE](../LICENSE)).

<div align="center">

Created with ☀️ by **Austin** · X: [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
