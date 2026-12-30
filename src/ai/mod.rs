//! Local, offline AI subtitle engine adapted from `erdemozkan/vlc-live-subs` (MIT).
//!
//! For daily movie & series playback, CineSub AI uses a **lookahead** pipeline on local files:
//! audio is extracted ahead of the current playback timestamp via `ffmpeg`, segmented into
//! complete sentences with `sentence::SentenceAccumulator`, cached as sidecar `.srt` files,
//! and served instantaneously on seek or rewatch without imposing a 7–10s live buffer delay.

pub mod gguf;
pub mod languages;
pub mod sentence;

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::srt::SubtitleCue;

/// Pinned quantized Whisper & VAD model definitions (SHA-256 verified, same upstream pins as vlc-live-subs).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub filename: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub size_bytes: u64,
    pub min_ram_gb: f32,
}

const HF_WHISPER_BASE: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1";

pub const WHISPER_MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "tiny",
        display_name: "Whisper Tiny (q5_1)",
        filename: "ggml-tiny-q5_1.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-tiny-q5_1.bin",
        sha256: "818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7",
        size_bytes: 32_152_673,
        min_ram_gb: 3.0,
    },
    ModelSpec {
        id: "base",
        display_name: "Whisper Base (q5_1)",
        filename: "ggml-base-q5_1.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base-q5_1.bin",
        sha256: "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898",
        size_bytes: 59_707_625,
        min_ram_gb: 4.5,
    },
    ModelSpec {
        id: "small",
        display_name: "Whisper Small (q5_1)",
        filename: "ggml-small-q5_1.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-small-q5_1.bin",
        sha256: "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
        size_bytes: 190_085_487,
        min_ram_gb: 8.0,
    },
    ModelSpec {
        id: "medium",
        display_name: "Whisper Medium (q5_0)",
        filename: "ggml-medium-q5_0.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-medium-q5_0.bin",
        sha256: "19fea4b380c3a618ec4723c3eef2eb785ffba0d0538cf43f8f235e7b3b34220f",
        size_bytes: 539_212_467,
        min_ram_gb: 12.0,
    },
    ModelSpec {
        id: "large-v3-turbo",
        display_name: "Whisper Large-v3 Turbo (q5_0)",
        filename: "ggml-large-v3-turbo-q5_0.bin",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-large-v3-turbo-q5_0.bin",
        sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2",
        size_bytes: 574_041_195,
        min_ram_gb: 15.0,
    },
];

pub fn models_cache_dir() -> Result<PathBuf> {
    let base = dirs::cache_dir()
        .or_else(dirs::data_local_dir)
        .context("could not locate user cache directory")?;
    Ok(base.join("CineSubAI").join("models"))
}

pub fn find_model_spec(id: &str) -> Option<&'static ModelSpec> {
    let needle = id.trim().to_ascii_lowercase();
    WHISPER_MODELS.iter().find(|m| needle.starts_with(m.id))
}

pub fn is_model_cached(spec: &ModelSpec) -> bool {
    let Ok(dir) = models_cache_dir() else {
        return false;
    };
    let path = dir.join(spec.filename);
    std::fs::metadata(path)
        .map(|m| m.is_file() && m.len() == spec.size_bytes)
        .unwrap_or(false)
}

pub fn verify_sha256(path: &Path, expected_hex: &str) -> Result<bool> {
    let bytes = std::fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let actual = format!("{:x}", hasher.finalize());
    Ok(actual.eq_ignore_ascii_case(expected_hex))
}

/// Extract a 16 kHz mono f32 PCM slice starting at `start_secs` for `window_secs` using `ffmpeg`.
/// Enables lookahead subtitle generation on local movies/series with zero playback delay.
pub fn extract_lookahead_pcm(video_path: &Path, start_secs: f64, window_secs: f64) -> Result<Vec<f32>> {
    let output = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &format!("{:.2}", start_secs.max(0.0)),
            "-t",
            &format!("{:.2}", window_secs.clamp(5.0, 120.0)),
            "-i",
            &video_path.to_string_lossy(),
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-f",
            "f32le",
            "pipe:1",
        ])
        .output()
        .context("failed to launch ffmpeg for lookahead audio extraction")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("ffmpeg audio extraction failed: {stderr}");
    }

    let mut samples = Vec::with_capacity(output.stdout.len() / 4);
    for chunk in output.stdout.chunks_exact(4) {
        samples.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }
    Ok(samples)
}

/// Demo preview cues shown when previewing the player UI without an active media file.
pub fn preview_demo_cues() -> Vec<SubtitleCue> {
    vec![
        SubtitleCue {
            index: 1,
            start_ms: 0,
            end_ms: 4_500,
            original: "Welcome to CineSub AI — local neural subtitles in real time.".into(),
            translated: "Bem-vindo ao CineSub AI — legendas neurais locais em tempo real.".into(),
        },
        SubtitleCue {
            index: 2,
            start_ms: 4_500,
            end_ms: 9_500,
            original: "Hardware detected automatically with quantized Whisper models.".into(),
            translated: "Hardware detectado automaticamente com modelos Whisper quantizados.".into(),
        },
        SubtitleCue {
            index: 3,
            start_ms: 9_500,
            end_ms: 15_000,
            original: "Open any movie or series and export synchronized .SRT sidecars.".into(),
            translated: "Abra qualquer filme ou série e exporte legendas .SRT sincronizadas.".into(),
        },
    ]
}

#[allow(dead_code)]
pub fn whisper_base_url() -> &'static str {
    HF_WHISPER_BASE
}
