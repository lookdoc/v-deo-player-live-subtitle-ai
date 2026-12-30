use std::cmp::Ordering;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const SUPPORTED_MEDIA_EXTS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "webm", "flv", "wmv", "m4v", "mpg", "mpeg", "ts", "m2ts",
    "ogv", "3gp", "vob", "mp3", "flac", "aac", "ogg", "opus", "wav", "m4a",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl Default for RepeatMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlaylistItem {
    pub title: String,
    pub path: String,
    pub duration_label: String,
}

impl PlaylistItem {
    pub fn from_path(path: &str) -> Self {
        let title = Path::new(path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(path)
            .to_string();
        Self {
            title,
            path: path.to_string(),
            duration_label: "--:--".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlaylistManager {
    pub items: Vec<PlaylistItem>,
    pub current_index: Option<usize>,
    pub shuffle: bool,
    pub repeat: RepeatMode,
}

impl PlaylistManager {
    pub fn add_file(&mut self, path: &str) {
        if !self.items.iter().any(|i| i.path == path) {
            self.items.push(PlaylistItem::from_path(path));
        }
        if self.current_index.is_none() && !self.items.is_empty() {
            self.current_index = Some(0);
        }
    }

    pub fn add_folder(&mut self, dir: &Path) -> usize {
        let Ok(entries) = fs::read_dir(dir) else {
            return 0;
        };
        let mut found = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let is_media = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| SUPPORTED_MEDIA_EXTS.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false);
                if is_media {
                    found.push(path.to_string_lossy().to_string());
                }
            }
        }
        found.sort_by(|a, b| natural_cmp(a, b));
        let count = found.len();
        for f in found {
            self.add_file(&f);
        }
        count
    }

    pub fn sort_natural(&mut self) {
        let current_path = self.current_item().map(|i| i.path.clone());
        self.items.sort_by(|a, b| natural_cmp(&a.title, &b.title));
        if let Some(cp) = current_path {
            self.current_index = self.items.iter().position(|i| i.path == cp);
        }
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.items.len() {
            return;
        }
        self.items.remove(index);
        if self.items.is_empty() {
            self.current_index = None;
        } else if let Some(cur) = self.current_index {
            if cur >= self.items.len() {
                self.current_index = Some(self.items.len() - 1);
            } else if index < cur {
                self.current_index = Some(cur - 1);
            }
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.current_index = None;
    }

    pub fn current_item(&self) -> Option<&PlaylistItem> {
        self.current_index.and_then(|idx| self.items.get(idx))
    }

    pub fn select_next(&mut self) -> Option<&PlaylistItem> {
        if self.items.is_empty() {
            return None;
        }
        let next = match (self.current_index, self.repeat) {
            (Some(idx), RepeatMode::One) => idx,
            (Some(idx), _) if self.shuffle && self.items.len() > 1 => {
                // Deterministic lightweight rotation avoid adding rand crate
                (idx + 3) % self.items.len()
            }
            (Some(idx), RepeatMode::All) => (idx + 1) % self.items.len(),
            (Some(idx), RepeatMode::Off) if idx + 1 < self.items.len() => idx + 1,
            (None, _) => 0,
            _ => return None,
        };
        self.current_index = Some(next);
        self.items.get(next)
    }

    pub fn select_prev(&mut self) -> Option<&PlaylistItem> {
        if self.items.is_empty() {
            return None;
        }
        let prev = match self.current_index {
            Some(0) if self.repeat == RepeatMode::All => self.items.len() - 1,
            Some(0) => 0,
            Some(idx) => idx - 1,
            None => 0,
        };
        self.current_index = Some(prev);
        self.items.get(prev)
    }

    pub fn filter(&self, query: &str) -> Vec<(usize, &PlaylistItem)> {
        let q = query.trim().to_ascii_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| q.is_empty() || item.title.to_ascii_lowercase().contains(&q) || item.path.to_ascii_lowercase().contains(&q))
            .collect()
    }

    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("m3u8")
            .to_ascii_lowercase();
        let content = match ext.as_str() {
            "json" => serde_json::to_string_pretty(&self.items)?,
            "xspf" => self.to_xspf(),
            _ => self.to_m3u8(),
        };
        fs::write(path, content).with_context(|| format!("failed to save playlist {}", path.display()))
    }

    pub fn load_from_file(&mut self, path: &Path) -> Result<usize> {
        let raw = fs::read_to_string(path).with_context(|| format!("failed to read playlist {}", path.display()))?;
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let loaded = if ext == "json" {
            serde_json::from_str::<Vec<PlaylistItem>>(&raw)?
        } else if ext == "xspf" {
            parse_xspf(&raw)
        } else {
            parse_m3u(&raw)
        };
        let count = loaded.len();
        if count > 0 {
            self.items = loaded;
            self.current_index = Some(0);
        }
        Ok(count)
    }

    pub fn to_m3u8(&self) -> String {
        let mut out = String::from("#EXTM3U\n");
        for item in &self.items {
            out.push_str(&format!("#EXTINF:-1,{}\n{}\n", item.title, item.path));
        }
        out
    }

    pub fn to_xspf(&self) -> String {
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<playlist version=\"1\" xmlns=\"http://xspf.org/ns/0/\">\n  <trackList>\n",
        );
        for item in &self.items {
            out.push_str(&format!(
                "    <track><title>{}</title><location>{}</location></track>\n",
                xml_escape(&item.title),
                xml_escape(&item.path)
            ));
        }
        out.push_str("  </trackList>\n</playlist>\n");
        out
    }
}

fn parse_m3u(raw: &str) -> Vec<PlaylistItem> {
    let mut items = Vec::new();
    let mut pending_title: Option<String> = None;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("#EXTINF:") {
            pending_title = rest.split_once(',').map(|(_, t)| t.trim().to_string());
        } else if !trimmed.starts_with('#') {
            let mut item = PlaylistItem::from_path(trimmed);
            if let Some(t) = pending_title.take() {
                if !t.is_empty() {
                    item.title = t;
                }
            }
            items.push(item);
        }
    }
    items
}

fn parse_xspf(raw: &str) -> Vec<PlaylistItem> {
    let mut items = Vec::new();
    for chunk in raw.split("<track>").skip(1) {
        let loc = extract_tag(chunk, "location");
        if let Some(path) = loc {
            let mut item = PlaylistItem::from_path(&path);
            if let Some(title) = extract_tag(chunk, "title") {
                item.title = title;
            }
            items.push(item);
        }
    }
    items
}

fn extract_tag(s: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let start = s.find(&open)? + open.len();
    let end = s[start..].find(&close)? + start;
    Some(s[start..end].trim().to_string())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Natural numeric sort so "Ep 2" comes before "Ep 10".
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ia = a.chars().peekable();
    let mut ib = b.chars().peekable();
    while let (Some(&ca), Some(&cb)) = (ia.peek(), ib.peek()) {
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let mut na = String::new();
            while ia.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                na.push(ia.next().unwrap());
            }
            let mut nb = String::new();
            while ib.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                nb.push(ib.next().unwrap());
            }
            let va: u128 = na.parse().unwrap_or(0);
            let vb: u128 = nb.parse().unwrap_or(0);
            match va.cmp(&vb) {
                Ordering::Equal => continue,
                ord => return ord,
            }
        }
        match ca.to_ascii_lowercase().cmp(&cb.to_ascii_lowercase()) {
            Ordering::Equal => {
                ia.next();
                ib.next();
            }
            ord => return ord,
        }
    }
    ia.count().cmp(&ib.count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m3u8_roundtrip_and_natural_sort() {
        let mut pl = PlaylistManager::default();
        pl.add_file("/series/Show S01E10.mkv");
        pl.add_file("/series/Show S01E2.mkv");
        pl.add_file("/series/Show S01E1.mkv");
        pl.sort_natural();
        assert_eq!(pl.items[0].title, "Show S01E1");
        assert_eq!(pl.items[1].title, "Show S01E2");
        assert_eq!(pl.items[2].title, "Show S01E10");

        let serialized = pl.to_m3u8();
        let parsed = parse_m3u(&serialized);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].title, "Show S01E1");
    }
}
