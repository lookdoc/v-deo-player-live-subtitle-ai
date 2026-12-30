# Third-Party Notices

CineSub AI adapts AI subtitle engine components from:

## erdemozkan/vlc-live-subs
- Source: https://github.com/erdemozkan/vlc-live-subs
- License: MIT License (Copyright (c) 2026 erdemozkan)
- Adapted modules under `src/ai/`: `languages.rs`, `sentence.rs`, `gguf.rs`, and `models.rs`.
- Full upstream license text is available in the `LICENSE` file of the upstream repository.

## Runtime & Ecosystem Dependencies
- **mpv / libmpv** (LGPL-2.1-or-later / GPL-2.0-or-later) — dynamically loaded at runtime via `libloading`.
- **FFmpeg** (LGPL-2.1-or-later / GPL-2.0-or-later) — used for local lookahead audio extraction.
- **Slint** (GPL-3.0-or-later / Royalty-Free Desktop) — declarative native Rust UI toolkit.
- **Quantized AI models (downloaded on demand):** Whisper GGML (`ggerganov/whisper.cpp`), Silero VAD (`ggml-org/whisper-vad`), NLLB-200 (`mijuanlo/nllb-200-distilled-600M-ct2-int8`), and TranslateGemma-4B GGUF.
