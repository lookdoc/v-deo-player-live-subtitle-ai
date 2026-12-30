<div align="center">

<img src="assets/branding/logo-256.png" width="116" height="116" alt="CineSub AI Logo" />

# CineSub AI

### Player de vídeo profissional em **Rust + Slint + libmpv** com legendas IA **100% locais e offline**

*Estilo Windows 11 Dark Fluent • Feito para maratonar séries e filmes com hardware-detection automático, equalizador de 10 bandas, skins personalizáveis, playlist flutuante e instalador Windows `.exe`.*

<p>
  <a href="https://lookdoc.github.io/v-deo-player-live-subtitle-ai/"><strong>🌐 Abrir Site Oficial (GitHub Pages)</strong></a>
  &nbsp;•&nbsp;
  <a href="https://github.com/lookdoc/v-deo-player-live-subtitle-ai/actions/workflows/build.yml"><strong>⬇️ Baixar Instalador `.exe` (Actions)</strong></a>
  &nbsp;•&nbsp;
  <a href="https://github.com/lookdoc/v-deo-player-live-subtitle-ai/releases"><strong>🚀 Releases</strong></a>
</p>

<p>
  <img src="https://img.shields.io/badge/Rust-100%25_Native-0078D4?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/UI-Slint_1.19-4CC2FF?style=for-the-badge" alt="Slint" />
  <img src="https://img.shields.io/badge/Engine-libmpv_HW_Accel-161922?style=for-the-badge" alt="libmpv" />
  <img src="https://img.shields.io/badge/AI-Whisper_+_TranslateGemma-0FA38A?style=for-the-badge" alt="Local AI" />
  <img src="https://img.shields.io/badge/Windows-.exe_Installer-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows" />
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue?style=for-the-badge" alt="GPL-3.0" />
</p>

<br/>

<img src="assets/branding/hero-banner.png" width="100%" alt="CineSub AI — Windows 11 Dark Fluent Showcase" />

</div>

---

## ✨ Por que o CineSub AI?

Inspirado na experiência completa de players clássicos como **GOM Player Pro**, **SMPlayer**, **Haruna** e **MPC-BE**, o **CineSub AI** transforma o motor de legendas IA do [`erdemozkan/vlc-live-subs`](https://github.com/erdemozkan/vlc-live-subs) (MIT) em um **player de vídeo desktop independente** — **zero dependência do VLC**, sem atraso artificial de 7–10s em arquivos locais e com interface nativa moderna.

- **🎬 Todos os formatos com aceleração por hardware:** Carregamento dinâmico de `libmpv` (`mpv-2.dll` / `libmpv.so`) com suporte a **MKV, MP4, AVI, MOV, WebM, FLV, WMV, TS, M2TS, FLAC, MP3** e decodificação GPU (`auto-safe`, `D3D11VA`, `NVDEC`, `VAAPI`).
- **🧠 Legendas IA 100% locais (com Lookahead):** Extrai áudio **adiantado** via `ffmpeg`, segmenta frases completas (`sentence.rs`), detecta automaticamente o hardware do PC (CPU, núcleos, RAM, AVX2, GPU) e recomenda o **melhor modelo quantizado**. Salva/carrega **`.srt` em cache ao lado do episódio** para nunca reprocessar ao rever!
- **🎛️ Equalizador de áudio de 10 bandas:** Presets (`Flat`, `Cinema`, `Diálogo / Voz`, `Bass Boost`, `Modo Noturno`, `Rock`, `Eletrônica`), pré-amplificador (`-12 dB` a `+12 dB`) e faders arrastáveis em tempo real via filtro `lavfi`.
- **🖼️ Painel de controle completo:** Brilho, contraste, saturação, gama, matiz (*hue*), velocidade (`0.25x`–`3.0x`), proporção de tela (`Auto`, `16:9`, `21:9`, `4:3`), loop **A-B**, atraso independente de áudio/legenda e captura de frame.
- **🗂️ Playlist integrada + janela flutuante destacável:** Abrir/salvar `.m3u`, `.m3u8`, `.xspf` e `.json`, adicionar pasta inteira com **ordenação natural de episódios** (`Ep 2` antes de `Ep 10`), busca rápida, aleatório (*shuffle*) e repetição (*Off / Tudo / Um*).
- **🎨 Skins modernas & assets PNG originais:** 4 temas embutidos + suporte a skins `.json` do usuário em `%APPDATA%\CineSubAI\skins\`, com **124 sprites PNG originais** (estados *normal*, *hover*, *pressed* e *active* com escala e brilho ciano Fluent ao clique).
- **⌨️ Atalhos personalizáveis:** Edite qualquer atalho diretamente na interface com **detecção de conflitos** e restauração de padrões.
- **🔖 Retomada automática por episódio:** Lembra exatamente onde você parou em cada filme ou série (e limpa automaticamente ao chegar nos créditos finais).

---

## 🏗️ Arquitetura

```mermaid
flowchart LR
    UI["Slint 1.19 UI (Rust Native)<br/>MainWindow + PlaylistWindow"] --> Player["VideoEngine<br/>libloading libmpv"]
    UI --> Skins["Skins & Assets PNG<br/>4 temas + JSON runtime"]
    UI --> Config["AppConfig & Shortcuts<br/>Resume + EQ 10 Bandas"]
    UI --> AI["AI Subtitle Hub<br/>Lookahead ffmpeg + SRT Cache"]
    AI --> HW["HardwareProfile<br/>CPU / RAM / AVX2 / GPU"]
    AI --> Core["vlc-live-subs Core (MIT)<br/>GGUF • Sentence • Languages • Models"]
    Player --> GPU["D3D11VA / NVDEC / VAAPI"]
```

---

## 🧠 Matriz de Hardware → Modelos Quantizados Recomendados

O detector em `src/hardware.rs` analisa seu PC automaticamente na inicialização:

| Perfil | Hardware Típico | Whisper (ASR Local) | Tradutor Offline | Consumo Estimado |
| :--- | :--- | :--- | :--- | :---: |
| **Ultra (GPU + LLM)** | ≥ 15 GB RAM + GPU ≥ 4 GB VRAM | `large-v3-turbo (q5_0)` (547 MB) | `TranslateGemma-4B (Q4_K_M wgpu)` (2.4 GB) | ~3.0–4.0 GB |
| **Balanceado** | ≥ 11.5 GB RAM + ≥ 6 núcleos | `small (q5_1)` (181 MB) | `TranslateGemma-4B` ou `NLLB-200 INT8` | ~0.9–2.6 GB |
| **Leve (CPU)** | ≥ 6 GB RAM | `base (q5_1)` (57 MB) | `NLLB-200 600M (INT8 CPU)` (616 MB) | ~0.7 GB |
| **Econômico** | < 6 GB RAM | `tiny (q5_1)` (31 MB) | `NLLB-200 600M (INT8 CPU)` (616 MB) | ~0.65 GB |

---

## 🎨 Skins Integradas

| Windows 11 Dark Fluent | Midnight Obsidian | Arctic Slate | Cinema Amber |
| :---: | :---: | :---: | :---: |
| ![Windows Fluent](assets/skins/windows-fluent.png) | ![Midnight Obsidian](assets/skins/midnight-obsidian.png) | ![Arctic Slate](assets/skins/arctic-slate.png) | ![Cinema Amber](assets/skins/cinema-amber.png) |
| `#0D0F14` • `#4CC2FF` *(Padrão)* | `#050609` • `#9D7BFF` *(OLED)* | `#11161C` • `#3FE0C5` *(Ardósia)* | `#0E0C0B` • `#FFB547` *(Cinema)* |

---

## ⌨️ Atalhos Padrão (todos editáveis no player)

| Ação | Atalho | Ação | Atalho |
| :--- | :---: | :--- | :---: |
| Reproduzir / Pausar | `Space` | Tela cheia | `F` |
| Parar | `S` | Equalizador 10 bandas | `E` |
| Voltar / Avançar 5s | `←` / `→` | Painel de Controle | `G` |
| Voltar / Avançar 30s | `Shift+←` / `Shift+→` | Legendas IA Local | `J` |
| Vídeo anterior / próximo | `PgUp` / `PgDn` | Skins / Temas | `K` |
| Volume ± | `↑` / `↓` | Editor de Atalhos | `F1` |
| Silenciar / Som | `M` | Playlist / Flutuante | `L` / `Ctrl+L` |
| Abrir arquivo | `Ctrl+O` | Capturar frame | `Ctrl+S` |
| Loop A-B | `A` | Exportar `.SRT` | `Ctrl+E` |
| Velocidade − / + / 1.0x | `[` / `]` / `Backspace` | | |

---

## 📦 Download & Instalação (Windows `.exe`)

O instalador Windows (`CineSubAI-Setup-x86_64.exe`, **Inno Setup 6**, sem assinatura digital) é compilado automaticamente pelo **GitHub Actions**:

1. Acesse a aba **[Actions → Build CineSub AI](https://github.com/lookdoc/v-deo-player-live-subtitle-ai/actions/workflows/build.yml)** (ou **[Releases](https://github.com/lookdoc/v-deo-player-live-subtitle-ai/releases)** nas tags `v*`).
2. Baixe o artefato **`cinesub-ai-windows-x86_64`** (`CineSubAI-Setup-x86_64.exe` ou `CineSubAI-portable-x86_64.zip`).
3. Na primeira execução de um `.exe` sem assinatura, clique em **Mais informações → Executar assim mesmo** no Windows SmartScreen.

> **Nota sobre `libmpv-2.dll`:** O workflow de CI tenta embutir automaticamente a `libmpv-2.dll` mais recente (`shinchiro/mpv-winbuild-cmake`). Caso ela não esteja presente em um ambiente local, o CineSub AI inicia em **Modo Preview** sem travar.

---

## 🛠️ Compilar do Código-Fonte

```bash
# Clonar repositório
git clone https://github.com/lookdoc/v-deo-player-live-subtitle-ai.git
cd v-deo-player-live-subtitle-ai

# Testes unitários e build padrão (rápido, sem exigir CUDA/LLVM)
cargo test --lib
cargo build --release

# Com detecção real de GPU via wgpu:
cargo build --release --features gpu-probe

# Com backends nativos completos de IA (requer LLVM/CMake/SDK):
cargo build --release --features ai-full
```

Para gerar o instalador Windows localmente (Windows + Inno Setup 6):

```powershell
cargo build --release
iscc packaging\windows\cinesub-player.iss
```

---

## 🤝 Créditos & Licenças

- **CineSub AI:** Licenciado sob **GPL-3.0-or-later**.
- **Motor de IA adaptado de [`erdemozkan/vlc-live-subs`](https://github.com/erdemozkan/vlc-live-subs)** (MIT License, Copyright © 2026 erdemozkan) — veja [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
- **Inspiração de recursos:** `mpv` / `libmpv`, **Haruna**, **SMPlayer**, **MPC-BE** e **vivi**.
