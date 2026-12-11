<div align="center">

- v1.8.0: Canvas and viewport-culled timeline for 5,000+ clips, virtualized script list, and instant vocal cleanup A/B audition.

<img src="assets/logo.png" alt="HelioVox Logo" width="96" />

# HelioVox

### Estudio nativo para macOS y Windows multipista para voz IA, música y pódcast
**DMG Universal macOS de 14 MB · App nativa (Rust/Tauri, sin Electron) · Gemini 3.8, Seed TTS 3.0, Fish Audio S3, ElevenLabs & Lyria · 52 herramientas MCP**

[![Version](https://img.shields.io/badge/release-v1.8.0-F59E0B?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Size](https://img.shields.io/badge/macOS%20Universal-14%20MB%20DMG-0EA5E9?style=for-the-badge&logo=apple)](https://github.com/joyce5438/HelioVox/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=for-the-badge)](https://github.com/joyce5438/HelioVox/releases/latest)
[![TTS](https://img.shields.io/badge/Gemini%203.8%20%2B%20Seed%203.0%20%2B%20Fish%20S3-70%20Voces%20%C2%B7%20Lyria%20BGM-4285F4?style=for-the-badge)](https://ai.google.dev/)
[![MCP](https://img.shields.io/badge/MCP%20Server-52%20Herramientas-10B981?style=for-the-badge)](../MCP_GUIDE.md)
[![License](https://img.shields.io/badge/License-Non--Commercial%20Only-EF4444?style=for-the-badge)](../LICENSE)

[English](../README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español** · [Français](README.fr.md)

<br />

<img src="assets/hero-banner.png" alt="HelioVox Studio Banner" width="100%" />

</div>

---

## Características principales

- **ElevenLabs v4 y ElevenLabs Music v2** para generar voz y música.
- **Corrector de pronunciación entre idiomas**: diccionario integrado de 28.729 diferencias entre Taiwán y China continental, detección de años y reglas personales; solo modifica el texto TTS, sin alterar los subtítulos.
- **Exportación M4A** con portada y metadatos ID3/MP4 completos; segmentación inteligente de SRT alineada con WAV, con modos compacto/estándar y eliminación opcional de puntuación final.
- **macOS Universal y Windows x64 nativos**: Windows incluye FFmpeg y no abre ventanas de consola.

### 🌐 Traducción multilingüe en un clic ＋ Clonación de voz multilingüe
- **Un guion → 24+ idiomas con las mismas voces**: Haz clic en **`🌐 Traducir`** desde el estudio o el centro de proyectos para traducir todo tu guion a **24+ idiomas compatibles con Gemini 3.8 TTS** mediante **Gemini 3.8 Flash** usando tu misma `GEMINI_API_KEY`.
- **Mismas voces clonadas en todos los idiomas**: Duplica el proyecto sin sobrescribir el original, conserva todas las voces (**incluidas tus voces clonadas**), pistas BGM/SFX y etiquetas vocales (`<chuckle>`, `<short pause>`, etc.), y permite sintetizar el episodio doblado + `.srt` en un clic.

### 🎙️ Estudio TTS de 4 Motores Principales: Gemini 3.8 ＋ Seed TTS 3.0 ＋ Fish Audio S3 ＋ ElevenLabs
- **Coexistencia de 4 motores por pista**: Combina **Google Gemini 3.8 Flash TTS** (30 voces · 24+ idiomas), **ByteDance Seed TTS 3.0** (40 voces · 82 etiquetas `[bracket]`), **Fish Audio S3 Pro** (`s3-pro-free` gratis / `s3-pro` · búsqueda en vivo de 50,000+ voces) y **ElevenLabs** (`eleven_v3` con etiquetas `[bracket]` y 3 modos de estabilidad, `multilingual_v2`, `flash_v2_5`, 12 voces oficiales + clones + Voice Library) en distintas pistas (`[Gemini]` / `[Seed]` / `[Fish]` / `[EL]`).
- **Motores locales y en la nube extensibles (`+ Añadir motor`)**: Conecta **Kokoro-FastAPI**, **MLX-Audio (incluido IndexTTS 2.5)**, **Qwen TTS Flash** (Alibaba Cloud DashScope nativo con nodos Singapur/Pekín) o cualquier endpoint compatible con OpenAI `/v1/audio/speech`.
- **Voice Studio, Quick-Slots y doble texto**: Hasta 8 favoritos rápidos por motor, menú **`Apply ▾`** en cada tarjeta para asignar a cualquier pista o crear una nueva, arquitectura de doble texto (`display_text` / `tts_text`) y síntesis línea por línea o por lotes con estimación de costos.

### ✨ Generador de música IA Google Lyria y biblioteca local
- Crea BGM estéreo a 44.1 kHz con **Lyria 3 Clip** (\$0.04) o **Lyria 3.5** (\$0.08), duración personalizada (3–240s), favoritos y guardado local automático.

### 🎚️ Línea de tiempo DAW, Edición IA y masterización
- **✨ Edición IA**: **Recorte automático de silencio por clip** (respetando las pausas naturales entre clips), **auto-ducking de BGM en un clic** y reorganización automática.
- **Envolvente de volumen 2D**, velocidad sin alterar el tono (`0.5x–2.0x`), 100 pasos de deshacer/rehacer y exportación **-16 LUFS** MP3/WAV + `.srt` + Stems.

### 🎵 Enorme biblioteca gratuita de SFX y BGM sin clave API
- **64 sonidos CC0 integrados**, **🇯🇵 SoundEffect-Lab (200+)**, **🎬 Envato Mixkit**, **🎧 Unminus** y **🌐 Openverse CC0** sin API key.

### 🤖 52 herramientas MCP en vivo y presencia AI Co-Pilot
- Incluye el binario nativo Rust **`heliovox-mcp`** dentro de `HelioVox.app` para control total desde Claude, Antigravity, Cursor o Codex, con indicador visual **`✦ AI Co-Pilot`** y pulso dorado en tiempo real.

---

## Inicio rápido (macOS / Windows)

**Windows:** Descarga y ejecuta **`HelioVox_1.8.0_x64-setup.exe`** desde [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest); incluye FFmpeg. Si Windows SmartScreen muestra una advertencia al iniciar por primera vez, haz clic en **Más información → Ejecutar de todas formas**.

**macOS:**

1. Descarga **`HelioVox_1.8.0_universal.dmg`** (o **`HelioVox-1.8.0-macOS-universal.zip`**) desde [**Latest Release**](https://github.com/joyce5438/HelioVox/releases/latest).
2. Arrastra **HelioVox.app** a `/Applications` y ábrela.
3. Configura tu `GEMINI_API_KEY` en **Preferencias (`Cmd+,`)**.

---

## Licencia — Solo uso no comercial (Non-Commercial Only)

Distribuido bajo **HelioVox Non-Commercial Source-Available License (NC-1.0)** — gratis para uso personal y educativo; uso comercial prohibido ([LICENSE](../LICENSE)).

<div align="center">

Created with ☀️ by **Austin** · X: [**https://x.com/austinsayhi**](https://x.com/austinsayhi)

</div>
