use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PlayerAction {
    PlayPause,
    Stop,
    SeekBack,
    SeekForward,
    SeekBackLong,
    SeekForwardLong,
    PrevItem,
    NextItem,
    VolumeUp,
    VolumeDown,
    Mute,
    Fullscreen,
    TogglePlaylist,
    ToggleFloatingPlaylist,
    ToggleEqualizer,
    ToggleControls,
    ToggleAiSubs,
    ToggleSkins,
    ToggleShortcuts,
    OpenFile,
    Screenshot,
    SpeedUp,
    SpeedDown,
    SpeedReset,
    LoopAB,
    ExportSrt,
}

impl PlayerAction {
    pub const ALL: &'static [PlayerAction] = &[
        Self::PlayPause,
        Self::Stop,
        Self::SeekBack,
        Self::SeekForward,
        Self::SeekBackLong,
        Self::SeekForwardLong,
        Self::PrevItem,
        Self::NextItem,
        Self::VolumeUp,
        Self::VolumeDown,
        Self::Mute,
        Self::Fullscreen,
        Self::TogglePlaylist,
        Self::ToggleFloatingPlaylist,
        Self::ToggleEqualizer,
        Self::ToggleControls,
        Self::ToggleAiSubs,
        Self::ToggleSkins,
        Self::ToggleShortcuts,
        Self::OpenFile,
        Self::Screenshot,
        Self::SpeedUp,
        Self::SpeedDown,
        Self::SpeedReset,
        Self::LoopAB,
        Self::ExportSrt,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            Self::PlayPause => "play_pause",
            Self::Stop => "stop",
            Self::SeekBack => "seek_back",
            Self::SeekForward => "seek_forward",
            Self::SeekBackLong => "seek_back_long",
            Self::SeekForwardLong => "seek_forward_long",
            Self::PrevItem => "prev_item",
            Self::NextItem => "next_item",
            Self::VolumeUp => "volume_up",
            Self::VolumeDown => "volume_down",
            Self::Mute => "mute",
            Self::Fullscreen => "fullscreen",
            Self::TogglePlaylist => "toggle_playlist",
            Self::ToggleFloatingPlaylist => "toggle_floating_playlist",
            Self::ToggleEqualizer => "toggle_equalizer",
            Self::ToggleControls => "toggle_controls",
            Self::ToggleAiSubs => "toggle_ai_subs",
            Self::ToggleSkins => "toggle_skins",
            Self::ToggleShortcuts => "toggle_shortcuts",
            Self::OpenFile => "open_file",
            Self::Screenshot => "screenshot",
            Self::SpeedUp => "speed_up",
            Self::SpeedDown => "speed_down",
            Self::SpeedReset => "speed_reset",
            Self::LoopAB => "loop_ab",
            Self::ExportSrt => "export_srt",
        }
    }

    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::PlayPause => "Reproduzir / Pausar",
            Self::Stop => "Parar",
            Self::SeekBack => "Voltar 5s",
            Self::SeekForward => "Avançar 5s",
            Self::SeekBackLong => "Voltar 30s",
            Self::SeekForwardLong => "Avançar 30s",
            Self::PrevItem => "Vídeo anterior",
            Self::NextItem => "Próximo vídeo",
            Self::VolumeUp => "Aumentar volume",
            Self::VolumeDown => "Diminuir volume",
            Self::Mute => "Silenciar / Som",
            Self::Fullscreen => "Tela cheia",
            Self::TogglePlaylist => "Painel de Playlist",
            Self::ToggleFloatingPlaylist => "Playlist Flutuante",
            Self::ToggleEqualizer => "Equalizador de Áudio",
            Self::ToggleControls => "Painel de Controle",
            Self::ToggleAiSubs => "Legendas IA Local",
            Self::ToggleSkins => "Skins / Temas",
            Self::ToggleShortcuts => "Editor de Atalhos",
            Self::OpenFile => "Abrir arquivo",
            Self::Screenshot => "Capturar frame",
            Self::SpeedUp => "Aumentar velocidade",
            Self::SpeedDown => "Diminuir velocidade",
            Self::SpeedReset => "Velocidade 1.0x",
            Self::LoopAB => "Repetição A-B",
            Self::ExportSrt => "Exportar legenda .SRT",
        }
    }

    pub fn default_key(&self) -> &'static str {
        match self {
            Self::PlayPause => "Space",
            Self::Stop => "S",
            Self::SeekBack => "Left",
            Self::SeekForward => "Right",
            Self::SeekBackLong => "Shift+Left",
            Self::SeekForwardLong => "Shift+Right",
            Self::PrevItem => "PageUp",
            Self::NextItem => "PageDown",
            Self::VolumeUp => "Up",
            Self::VolumeDown => "Down",
            Self::Mute => "M",
            Self::Fullscreen => "F",
            Self::TogglePlaylist => "L",
            Self::ToggleFloatingPlaylist => "Ctrl+L",
            Self::ToggleEqualizer => "E",
            Self::ToggleControls => "G",
            Self::ToggleAiSubs => "J",
            Self::ToggleSkins => "K",
            Self::ToggleShortcuts => "F1",
            Self::OpenFile => "Ctrl+O",
            Self::Screenshot => "Ctrl+S",
            Self::SpeedUp => "]",
            Self::SpeedDown => "[",
            Self::SpeedReset => "Backspace",
            Self::LoopAB => "A",
            Self::ExportSrt => "Ctrl+E",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|a| a.id() == id)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutBindings {
    pub map: BTreeMap<String, String>,
}

impl Default for ShortcutBindings {
    fn default() -> Self {
        let mut map = BTreeMap::new();
        for action in PlayerAction::ALL {
            map.insert(action.id().to_string(), action.default_key().to_string());
        }
        Self { map }
    }
}

impl ShortcutBindings {
    pub fn key_for(&self, action: PlayerAction) -> &str {
        self.map
            .get(action.id())
            .map(String::as_str)
            .unwrap_or_else(|| action.default_key())
    }

    /// Rebind an action to a normalized key string. Returns conflicting action IDs if any.
    pub fn set_binding(&mut self, action_id: &str, new_key: &str) -> Vec<String> {
        let normalized = new_key.trim().to_string();
        let conflicts: Vec<String> = self
            .map
            .iter()
            .filter(|(k, v)| k.as_str() != action_id && !normalized.is_empty() && v.eq_ignore_ascii_case(&normalized))
            .map(|(k, _)| k.clone())
            .collect();
        self.map.insert(action_id.to_string(), normalized);
        conflicts
    }

    pub fn resolve_action(&self, pressed_key: &str) -> Option<PlayerAction> {
        let needle = pressed_key.trim();
        for (id, binding) in &self.map {
            if !binding.is_empty() && binding.eq_ignore_ascii_case(needle) {
                return PlayerAction::from_id(id);
            }
        }
        None
    }

    pub fn reset_defaults(&mut self) {
        *self = Self::default();
    }

    pub fn rows(&self) -> Vec<(String, String, String)> {
        PlayerAction::ALL
            .iter()
            .map(|a| (a.id().to_string(), a.label_pt().to_string(), self.key_for(*a).to_string()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebind_and_conflict_detection() {
        let mut s = ShortcutBindings::default();
        assert_eq!(s.resolve_action("Space"), Some(PlayerAction::PlayPause));
        let conflicts = s.set_binding("mute", "Space");
        assert!(conflicts.contains(&"play_pause".to_string()));
        s.reset_defaults();
        assert_eq!(s.key_for(PlayerAction::Mute), "M");
    }
}
