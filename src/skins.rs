use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinTheme {
    pub id: String,
    pub name: String,
    pub description: String,
    pub bg: String,
    pub surface: String,
    pub elevated: String,
    pub accent: String,
    pub accent_strong: String,
    pub text: String,
    pub muted: String,
    pub border: String,
    pub subtitle_fg: String,
    pub subtitle_bg: String,
}

impl SkinTheme {
    pub fn built_in() -> Vec<Self> {
        vec![
            Self {
                id: "windows-fluent".into(),
                name: "Windows 11 Dark Fluent".into(),
                description: "Paleta escura estilo Windows 11 com destaque ciano-azul Fluent.".into(),
                bg: "#0D0F14".into(),
                surface: "#161922".into(),
                elevated: "#1F2430".into(),
                accent: "#4CC2FF".into(),
                accent_strong: "#0078D4".into(),
                text: "#F3F6FA".into(),
                muted: "#98A4B8".into(),
                border: "#2A3140".into(),
                subtitle_fg: "#FFFFFF".into(),
                subtitle_bg: "#000000B0".into(),
            },
            Self {
                id: "midnight-obsidian".into(),
                name: "Midnight Obsidian".into(),
                description: "Preto profundo OLED com destaque violeta-elétrico.".into(),
                bg: "#050609".into(),
                surface: "#0E1016".into(),
                elevated: "#171A24".into(),
                accent: "#9D7BFF".into(),
                accent_strong: "#6D4AFF".into(),
                text: "#F5F7FC".into(),
                muted: "#8A92A6".into(),
                border: "#232836".into(),
                subtitle_fg: "#FFFFFF".into(),
                subtitle_bg: "#000000C8".into(),
            },
            Self {
                id: "arctic-slate".into(),
                name: "Arctic Slate".into(),
                description: "Cinza ardósia moderno com acento esmeralda-gelo.".into(),
                bg: "#11161C".into(),
                surface: "#19212A".into(),
                elevated: "#222D3A".into(),
                accent: "#3FE0C5".into(),
                accent_strong: "#0FA38A".into(),
                text: "#EFF6F8".into(),
                muted: "#95AAB8".into(),
                border: "#2D3B4B".into(),
                subtitle_fg: "#F7FBFC".into(),
                subtitle_bg: "#0A1218BC".into(),
            },
            Self {
                id: "cinema-amber".into(),
                name: "Cinema Amber".into(),
                description: "Visual de sala de cinema com tons âmbar quentes.".into(),
                bg: "#0E0C0B".into(),
                surface: "#181412".into(),
                elevated: "#241E1A".into(),
                accent: "#FFB547".into(),
                accent_strong: "#D97706".into(),
                text: "#FAF5EE".into(),
                muted: "#B4A394".into(),
                border: "#362C26".into(),
                subtitle_fg: "#FFE8B8".into(),
                subtitle_bg: "#000000C0".into(),
            },
        ]
    }

    /// Loads built-in skins plus any user-supplied `*.json` skins placed in `extra_dir`.
    pub fn load_all(extra_dir: Option<&Path>) -> Vec<Self> {
        let mut skins = Self::built_in();
        if let Some(dir) = extra_dir {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("json") {
                        if let Ok(raw) = fs::read_to_string(&path) {
                            if let Ok(theme) = serde_json::from_str::<SkinTheme>(&raw) {
                                if !skins.iter().any(|s| s.id == theme.id) {
                                    skins.push(theme);
                                }
                            }
                        }
                    }
                }
            }
        }
        skins
    }

    pub fn parse_rgba(hex: &str) -> (u8, u8, u8, u8) {
        let clean = hex.trim().trim_start_matches('#');
        match clean.len() {
            6 => {
                let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(13);
                let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(15);
                let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(20);
                (r, g, b, 255)
            }
            8 => {
                let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(0);
                let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(0);
                let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(0);
                let a = u8::from_str_radix(&clean[6..8], 16).unwrap_or(255);
                (r, g, b, a)
            }
            _ => (13, 15, 20, 255),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_and_built_in_skins() {
        let skins = SkinTheme::built_in();
        assert_eq!(skins.len(), 4);
        assert_eq!(SkinTheme::parse_rgba("#4CC2FF"), (76, 194, 255, 255));
        assert_eq!(SkinTheme::parse_rgba("#000000B0"), (0, 0, 0, 176));
    }
}
