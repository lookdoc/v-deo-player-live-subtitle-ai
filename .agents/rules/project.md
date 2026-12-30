# CineSub AI — Project Rules

- **Language & Stack:** Rust (`edition = "2024"` or `"2021"` for wide crate compat), Slint declarative UI (`ui/*.slint`), dynamic `libmpv` loading via `libloading` (no hard compile-time `mpv.lib` dependency).
- **Attribution:** Always preserve MIT attribution to `erdemozkan/vlc-live-subs` in `THIRD_PARTY_NOTICES.md` when updating files inside `src/ai/`.
- **Visual Design:** Default theme is **Windows 11 Dark Fluent** (`#0D0F14` canvas, `#161922` surface, `#1F2430` elevated, `#4CC2FF` accent, `#0078D4` primary Windows blue, `#F3F6FA` foreground). All interactive buttons must show clear hover, pressed (scale/darken), and active glow states using PNG assets under `assets/icons/`.
- **Feature Gates:** Keep heavy native AI backends behind `ai-whisper`, `ai-nllb`, and `ai-llm` Cargo features so `cargo check` and `cargo test` always succeed cleanly without CUDA/LLVM SDKs.
- **Verification:** Before pushing changes, run `cargo test` and verify `packaging/windows/cinesub-player.iss` paths match `assets/` and `.github/workflows/build.yml`.
- **Language Policy:** Code, identifiers, and commit messages in English; user-facing UI strings default to Brazilian Portuguese (`PT-BR`) with clean `EN` labels where technical.
