# CineSub AI — Standalone Rust Video Player with Local Live AI Subtitles

**Date:** 2026-12-30
**Repository:** `lookdoc/v-deo-player-live-subtitle-ai`
**Origin / Attribution:** Evolved from [`erdemozkan/vlc-live-subs`](https://github.com/erdemozkan/vlc-live-subs) (MIT License) into a standalone professional desktop video player — zero VLC dependency.

## 1. Intent & Goals
Provide a fast, modern, Windows 11 Dark Fluent-style desktop video player built in **Rust + Slint + `libmpv`**, tailored for daily watching of **local series and movies**, with:
- Universal video/audio playback via dynamically loaded `libmpv` (`mpv-2.dll` on Windows, `libmpv.so` on Linux) with hardware decoding (`d3d11va`, `nvdec`, `vaapi`, `auto-safe`).
- Local, offline **lookahead AI subtitle generation & translation** (no VLC required, no artificial 7–10s live delay for local files): reads audio ahead via `ffmpeg`, segments speech with Silero VAD, transcribes with quantized Whisper (`whisper-rs`), and translates with **NLLB-200 INT8 (`ct2rs`)** or **TranslateGemma-4B (`Q4_K_M`, pure-Rust `wgpu`)** — plus automatic `.srt`/`.vtt` caching/export next to the media file.
- Automatic **hardware detection** (CPU cores, RAM, GPU adapter, VRAM estimate, SIMD/backend) recommending the optimal quantized model tier.
- Full **GOM Player Pro–style** feature set:
  - 10-band Audio Equalizer with presets + preamp (via `libmpv` `lavfi` filter chain)
  - Video & Audio Control Panel (brightness, contrast, saturation, gamma, hue, speed 0.25x–4x, A-B loop, aspect ratio, zoom, pan, audio/sub delay, HW accel toggle, frame capture)
  - Customizable keyboard shortcuts (interactive rebind, conflict detection, reset defaults)
  - Modern dark skins engine (4 built-in themes + runtime custom `skin.json`/PNG skin loader)
  - Original brand logo & PNG UI assets with tactile hover/press/active states
  - Floating detachable Playlist window + docked drawer mode, Open/Save `.m3u`/`.m3u8`/`.xspf`/`.json`, natural episode sorting, search, shuffle, repeat
  - Per-file playback resume (series/movies) & recent history
- Unsigned **Windows `.exe` Setup Wizard** (Inno Setup 6) built automatically via GitHub Actions (`windows-latest`), bundling `libmpv-2.dll`, PNG assets, skins, file associations, and clean uninstaller.
- Professional **GitHub README** + **GitHub Pages** showcase site (`docs/`).

## 2. Approaches Considered
1. **Slint (100% Rust) + `libmpv` + Inno Setup `.exe` *(Selected)***: Native GPU-composited declarative UI without WebView overhead, seamless controls/subtitles/HUD over 4K video without Windows HWND z-order/click-through issues, multi-window floating playlist (Slint 1.7+/1.17+), clean PNG asset binding and press animations, proven Inno Setup CI pipeline.
2. **Tauri 2 (Rust + HTML/CSS/TS) + `libmpv` + NSIS `.exe` *(Rejected)***: Extra WebView2 RAM overhead and notorious Windows `WS_CLIPCHILDREN` / click-through complexity overlaying translucent controls on a native `libmpv` child `HWND`.
3. **egui / `eframe` + `libmpv` + Inno Setup `.exe` *(Rejected)***: Immediate-mode default look feels too utilitarian compared to a polished Windows 11 Dark Fluent media player.

## 3. Architecture
```text
cinesub-player/
├── src/
│   ├── main.rs            # Entrypoint, Slint MainWindow + floating PlaylistWindow wiring
│   ├── config.rs          # Persistent JSON settings, shortcuts, per-file resume, history
│   ├── hardware.rs        # CPU/RAM/GPU/VRAM probe & quantized model recommendation engine
│   ├── player.rs          # Dynamic libloading libmpv engine (HW accel, EQ, filters, subs, mock fallback)
│   ├── playlist.rs        # M3U/M3U8/XSPF/JSON load/save, natural episode sort, shuffle/repeat
│   ├── skins.rs           # Built-in Windows Dark Fluent + 3 themes + runtime skin.json/PNG loader
│   ├── shortcuts.rs       # Customizable action->keybind registry & conflict validator
│   ├── srt.rs             # SRT/VTT serializer, parser, sidecar cache & dual-track merge
│   ├── ai/                # Ported/adapted from erdemozkan/vlc-live-subs (MIT)
│   │   ├── mod.rs         # Lookahead subtitle orchestrator for local files + live mode hook
│   │   ├── languages.rs   # 200+ language catalog (PT-BR default)
│   │   ├── models.rs      # Pinned SHA-256 Hugging Face model downloader & cache
│   │   ├── sentence.rs    # Sentence-complete accumulator & repeat-loop dedup
│   │   ├── gguf.rs        # Pure-Rust GGUF parser & exact RAM/VRAM fit guard
│   │   ├── vad.rs         # Streaming Silero VAD (feature-gated with `ai-whisper`)
│   │   ├── transcriber.rs # whisper-rs in-process ASR (feature-gated with `ai-whisper`)
│   │   ├── translator.rs  # ct2rs NLLB-200 INT8 CPU translator (feature-gated with `ai-nllb`)
│   │   ├── llm_translator.rs # TranslateGemma-4B prompt & lifecycle (feature-gated with `ai-llm`)
│   │   ├── wgpu_llm.rs    # Pure-Rust wgpu quantized LLM runtime (feature-gated with `ai-llm`)
│   │   └── wgsl_kernels.rs# Quantized WGSL matvec/attention kernels (feature-gated with `ai-llm`)
│   └── lib.rs             # Shared library exports for unit tests
├── ui/
│   ├── theme.slint        # Reactive skin tokens (Windows 11 Dark Fluent defaults)
│   ├── components.slint   # PNG icon buttons with hover/press scale & glow, sliders, toggles
│   ├── main.slint         # Primary player window, HUD, subtitles, EQ/Control/AI/Skin/Shortcut drawers
│   └── playlist.slint     # Standalone floating PlaylistWindow
├── assets/
│   ├── branding/          # Original logo PNG, hero banner PNG, app.ico (16..256)
│   ├── icons/             # Crisp RGBA PNG button sprites (normal/hover/active/pressed)
│   └── skins/             # Preview banners + built-in skin JSON definitions
├── packaging/
│   └── windows/
│       └── cinesub-player.iss # Inno Setup 6 unsigned installer script
├── .github/workflows/
│   ├── build.yml          # Linux + Windows CI build & artifact upload (.exe setup)
│   ├── release.yml        # Tagged release publishing + SHA256SUMS
│   └── pages.yml          # GitHub Pages deployment from docs/
├── docs/                  # GitHub Pages website (Windows Dark Fluent interactive showcase)
└── .agents/               # Antigravity project rules & skills (/agy-customizations)
```

## 4. Feature-Gate Strategy for Fast Reliable Builds
- **Default (`cargo build --release`)**: Builds the complete player UI, `libmpv` dynamic engine, hardware detector, lookahead `ffmpeg` + SRT manager, GGUF parser/fit guard, model downloader, skins, EQ, shortcuts, and floating playlist — zero heavy C++ CUDA/OpenSSL/libclang build failures on baseline machines.
- **Full AI features (`--features ai-full`)**: Enables `ai-whisper` (`whisper-rs`), `ai-nllb` (`ct2rs`), and `ai-llm` (`wgpu` + `TranslateGemma-4B`).
- **Windows release workflow**: Builds the Windows binary with Inno Setup 6, downloads & bundles `libmpv-2.dll`, assets, skins, and outputs `CineSubAI-Setup-x86_64.exe` (plus portable `.zip`). Also includes a full-AI build matrix job (`ai-llm` pure-Rust `wgpu` works out of the box on Windows DX12/Vulkan without CUDA SDK!).

## 5. License & Attribution
- CineSub AI player code: **GPL-3.0-or-later** (compatible with Slint's open-source license and bundling `libmpv`).
- AI engine modules derived from `erdemozkan/vlc-live-subs`: retained under **MIT License** notice in `THIRD_PARTY_NOTICES.md`.
