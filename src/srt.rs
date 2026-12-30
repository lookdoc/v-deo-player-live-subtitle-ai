use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleCue {
    pub index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub original: String,
    pub translated: String,
}

impl SubtitleCue {
    pub fn display_text(&self, dual: bool) -> (String, String) {
        if dual && !self.translated.is_empty() && self.translated != self.original {
            (self.translated.clone(), self.original.clone())
        } else if !self.translated.is_empty() {
            (self.translated.clone(), String::new())
        } else {
            (self.original.clone(), String::new())
        }
    }
}

pub fn format_srt_timestamp(ms: u64) -> String {
    let hrs = ms / 3_600_000;
    let mins = (ms % 3_600_000) / 60_000;
    let secs = (ms % 60_000) / 1_000;
    let rem = ms % 1_000;
    format!("{hrs:02}:{mins:02}:{secs:02},{rem:03}")
}

pub fn parse_srt_timestamp(s: &str) -> Option<u64> {
    let clean = s.trim().replace(',', ".");
    let parts: Vec<&str> = clean.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let hrs: u64 = parts[0].parse().ok()?;
    let mins: u64 = parts[1].parse().ok()?;
    let (secs_s, ms_s) = parts[2].split_once('.').unwrap_or((parts[2], "0"));
    let secs: u64 = secs_s.parse().ok()?;
    let mut ms_norm = ms_s.chars().take(3).collect::<String>();
    while ms_norm.len() < 3 {
        ms_norm.push('0');
    }
    let ms: u64 = ms_norm.parse().ok()?;
    Some(hrs * 3_600_000 + mins * 60_000 + secs * 1_000 + ms)
}

pub fn to_srt(cues: &[SubtitleCue], dual: bool) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        let (primary, secondary) = cue.display_text(dual);
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n",
            i + 1,
            format_srt_timestamp(cue.start_ms),
            format_srt_timestamp(cue.end_ms),
            if secondary.is_empty() {
                primary
            } else {
                format!("{primary}\n{secondary}")
            }
        ));
        out.push('\n');
    }
    out
}

pub fn to_vtt(cues: &[SubtitleCue], dual: bool) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        let (primary, secondary) = cue.display_text(dual);
        let start = format_srt_timestamp(cue.start_ms).replace(',', ".");
        let end = format_srt_timestamp(cue.end_ms).replace(',', ".");
        out.push_str(&format!(
            "{start} --> {end}\n{}\n\n",
            if secondary.is_empty() {
                primary
            } else {
                format!("{primary}\n{secondary}")
            }
        ));
    }
    out
}

pub fn parse_srt(raw: &str) -> Vec<SubtitleCue> {
    let mut cues = Vec::new();
    let normalized = raw.replace("\r\n", "\n");
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.len() < 2 {
            continue;
        }
        let ts_idx = if lines[0].contains("-->") { 0 } else { 1 };
        if ts_idx >= lines.len() || !lines[ts_idx].contains("-->") {
            continue;
        }
        let Some((s_str, e_str)) = lines[ts_idx].split_once("-->") else {
            continue;
        };
        let (Some(start_ms), Some(end_ms)) = (parse_srt_timestamp(s_str), parse_srt_timestamp(e_str)) else {
            continue;
        };
        let text_lines = &lines[ts_idx + 1..];
        let (translated, original) = if text_lines.len() >= 2 {
            (text_lines[0].to_string(), text_lines[1..].join(" "))
        } else {
            (text_lines.join(" "), String::new())
        };
        cues.push(SubtitleCue {
            index: cues.len() + 1,
            start_ms,
            end_ms,
            original,
            translated,
        });
    }
    cues
}

/// Sidecar `.srt` path next to a local movie/episode file (e.g. `Movie.cinesub.pt.srt`).
pub fn sidecar_srt_path(video_path: &Path, target_lang: &str) -> PathBuf {
    let stem = video_path.file_stem().and_then(|s| s.to_str()).unwrap_or("video");
    let parent = video_path.parent().unwrap_or_else(|| Path::new("."));
    parent.join(format!("{stem}.cinesub.{target_lang}.srt"))
}

pub fn save_srt_file(path: &Path, cues: &[SubtitleCue], dual: bool) -> Result<()> {
    let content = to_srt(cues, dual);
    fs::write(path, content).with_context(|| format!("failed to write SRT {}", path.display()))
}

pub fn load_srt_file(path: &Path) -> Result<Vec<SubtitleCue>> {
    let raw = fs::read_to_string(path).with_context(|| format!("failed to read SRT {}", path.display()))?;
    Ok(parse_srt(&raw))
}

pub fn find_active_cue(cues: &[SubtitleCue], pos_ms: u64) -> Option<&SubtitleCue> {
    cues.iter().find(|c| pos_ms >= c.start_ms && pos_ms <= c.end_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt_roundtrip_and_lookup() {
        let cues = vec![
            SubtitleCue {
                index: 1,
                start_ms: 1_250,
                end_ms: 4_500,
                original: "Welcome back, Commander.".into(),
                translated: "Bem-vindo de volta, Comandante.".into(),
            },
        ];
        let srt = to_srt(&cues, true);
        let parsed = parse_srt(&srt);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].start_ms, 1_250);
        assert_eq!(parsed[0].translated, "Bem-vindo de volta, Comandante.");
        assert!(find_active_cue(&parsed, 2_000).is_some());
        assert!(find_active_cue(&parsed, 9_000).is_none());
    }
}
