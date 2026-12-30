use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::shortcuts::ShortcutBindings;

pub const EQ_BANDS_HZ: [u32; 10] = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioEqSettings {
    pub enabled: bool,
    pub preset: String,
    pub preamp_db: f32,
    pub bands_db: [f32; 10],
}

impl Default for AudioEqSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: "Flat".to_string(),
            preamp_db: 0.0,
            bands_db: [0.0; 10],
        }
    }
}

impl AudioEqSettings {
    pub fn presets() -> &'static [(&'static str, [f32; 10])] {
        &[
            ("Flat", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            ("Cinema", [4.0, 3.5, 2.0, 0.5, -0.5, 0.0, 1.5, 3.0, 3.5, 2.5]),
            ("Diálogo / Voz", [-2.0, -1.5, -0.5, 2.0, 4.5, 5.0, 3.5, 1.5, 0.0, -1.0]),
            ("Bass Boost", [6.0, 5.5, 4.5, 2.5, 0.5, 0.0, 0.0, 0.5, 1.0, 1.0]),
            ("Modo Noturno", [-3.0, -2.0, 0.0, 2.0, 3.5, 3.0, 1.5, 0.0, -2.0, -3.5]),
            ("Rock", [4.5, 3.5, 1.5, -1.0, -1.5, 0.5, 2.5, 3.5, 4.0, 4.0]),
            ("Eletrônica", [5.0, 4.0, 1.5, 0.0, -1.5, 1.5, 1.0, 2.5, 4.0, 4.5]),
        ]
    }

    pub fn apply_preset(&mut self, name: &str) -> bool {
        for (preset_name, values) in Self::presets() {
            if preset_name.eq_ignore_ascii_case(name) {
                self.preset = (*preset_name).to_string();
                self.bands_db = *values;
                self.enabled = *preset_name != "Flat";
                return true;
            }
        }
        false
    }

    /// Build an FFmpeg/mpv `lavfi` equalizer filter string using 10 cascaded peaking EQ bands.
    pub fn to_mpv_af(&self) -> String {
        if !self.enabled {
            return String::new();
        }
        let mut chain = Vec::new();
        if self.preamp_db.abs() > 0.05 {
            chain.push(format!("volume={:.1}dB", self.preamp_db.clamp(-12.0, 12.0)));
        }
        for (freq, gain) in EQ_BANDS_HZ.iter().zip(self.bands_db.iter()) {
            let g = gain.clamp(-12.0, 12.0);
            if g.abs() > 0.05 {
                chain.push(format!(
                    "equalizer=f={}:width_type=o:width=1.0:g={:.1}",
                    freq, g
                ));
            }
        }
        if chain.is_empty() {
            String::new()
        } else {
            format!("lavfi=[{}]", chain.join(","))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoControlSettings {
    pub hwdec: String,
    pub speed: f32,
    pub brightness: i32,
    pub contrast: i32,
    pub saturation: i32,
    pub gamma: i32,
    pub hue: i32,
    pub aspect_ratio: String,
    pub audio_delay_ms: i32,
    pub sub_delay_ms: i32,
}

impl Default for VideoControlSettings {
    fn default() -> Self {
        Self {
            hwdec: "auto-safe".to_string(),
            speed: 1.0,
            brightness: 0,
            contrast: 0,
            saturation: 0,
            gamma: 0,
            hue: 0,
            aspect_ratio: "auto".to_string(),
            audio_delay_ms: 0,
            sub_delay_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleAiSettings {
    pub enabled: bool,
    pub auto_detect_hw: bool,
    pub whisper_model: String,
    pub translator_engine: String,
    pub source_lang: String,
    pub target_lang: String,
    pub dual_subtitles: bool,
    pub auto_export_srt: bool,
    pub font_size: u32,
    pub lookahead_secs: u64,
}

impl Default for SubtitleAiSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_detect_hw: true,
            whisper_model: "auto".to_string(),
            translator_engine: "auto".to_string(),
            source_lang: "auto".to_string(),
            target_lang: "pt".to_string(),
            dual_subtitles: true,
            auto_export_srt: true,
            font_size: 26,
            lookahead_secs: 25,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_skin: String,
    pub volume: i32,
    pub muted: bool,
    pub remember_positions: bool,
    pub auto_hide_hud_ms: u64,
    pub floating_playlist_open: bool,
    pub audio_eq: AudioEqSettings,
    pub video: VideoControlSettings,
    pub ai: SubtitleAiSettings,
    pub shortcuts: ShortcutBindings,
    pub resume_positions: BTreeMap<String, f64>,
    pub recent_files: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_skin: "windows-fluent".to_string(),
            volume: 85,
            muted: false,
            remember_positions: true,
            auto_hide_hud_ms: 2600,
            floating_playlist_open: false,
            audio_eq: AudioEqSettings::default(),
            video: VideoControlSettings::default(),
            ai: SubtitleAiSettings::default(),
            shortcuts: ShortcutBindings::default(),
            resume_positions: BTreeMap::new(),
            recent_files: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn config_dir() -> Result<PathBuf> {
        let base = dirs::config_dir()
            .or_else(dirs::data_local_dir)
            .context("could not locate user config directory")?;
        Ok(base.join("CineSubAI"))
    }

    pub fn config_path() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("config.json"))
    }

    pub fn load() -> Self {
        let Ok(path) = Self::config_path() else {
            return Self::default();
        };
        Self::load_from(&path).unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)?;
        let cfg = serde_json::from_str(&raw)?;
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn record_position(&mut self, file_path: &str, position_secs: f64, duration_secs: f64) {
        if !self.remember_positions || file_path.is_empty() {
            return;
        }
        if duration_secs > 15.0 && position_secs > 3.0 && position_secs < (duration_secs - 10.0) {
            self.resume_positions.insert(file_path.to_string(), position_secs);
        } else if duration_secs > 0.0 && position_secs >= (duration_secs - 10.0) {
            self.resume_positions.remove(file_path);
        }
    }

    pub fn add_recent(&mut self, file_path: &str) {
        self.recent_files.retain(|p| p != file_path);
        self.recent_files.insert(0, file_path.to_string());
        self.recent_files.truncate(25);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_filter_formats_cleanly() {
        let mut eq = AudioEqSettings::default();
        assert_eq!(eq.to_mpv_af(), "");
        eq.apply_preset("Cinema");
        let af = eq.to_mpv_af();
        assert!(af.starts_with("lavfi=["));
        assert!(af.contains("equalizer=f=31"));
        assert!(af.contains("equalizer=f=16000"));
    }

    #[test]
    fn resume_tracks_and_clears_near_end() {
        let mut cfg = AppConfig::default();
        cfg.record_position("/movies/ep1.mkv", 120.0, 2400.0);
        assert_eq!(cfg.resume_positions.get("/movies/ep1.mkv"), Some(&120.0));
        cfg.record_position("/movies/ep1.mkv", 2395.0, 2400.0);
        assert!(!cfg.resume_positions.contains_key("/movies/ep1.mkv"));
    }
}
