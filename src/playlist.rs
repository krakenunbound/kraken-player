use lofty::file::AudioFile;
use lofty::prelude::TaggedFileExt;
use lofty::probe::Probe;
use lofty::tag::Accessor;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "ogg", "flac", "m4a", "aac", "aiff", "wma", "opus"];

// ───────────────────── Track ─────────────────────
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Track {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u64,
    #[serde(skip)]
    pub cover_art: Option<Vec<u8>>, // raw image bytes
}

impl Track {
    pub fn from_path(path: &str) -> Self {
        let pb = PathBuf::from(path);
        let mut title = pb
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let mut artist = String::new();
        let mut album = String::new();
        let mut duration_secs = 0u64;
        let mut cover_art = None;

        if let Ok(tagged_file) = Probe::open(&pb).and_then(|p| p.read()) {
            if let Some(tag) = tagged_file.primary_tag().or_else(|| tagged_file.first_tag()) {
                if let Some(t) = tag.title() {
                    title = t.to_string();
                }
                if let Some(a) = tag.artist() {
                    artist = a.to_string();
                }
                if let Some(al) = tag.album() {
                    album = al.to_string();
                }
                // Extract album art
                if let Some(pic) = tag.pictures().first() {
                    cover_art = Some(pic.data().to_vec());
                }
            }
            duration_secs = tagged_file.properties().duration().as_secs();
        }

        Self {
            path: path.to_string(),
            title,
            artist,
            album,
            duration_secs,
            cover_art,
        }
    }

    pub fn display_name(&self) -> String {
        if !self.artist.is_empty() {
            format!("{} — {}", self.title, self.artist)
        } else {
            self.title.clone()
        }
    }
}

// ───────────────────── RepeatMode ─────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepeatMode {
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn cycle(self) -> Self {
        match self {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            RepeatMode::Off => "Repeat: Off",
            RepeatMode::All => "Repeat: All",
            RepeatMode::One => "Repeat: One",
        }
    }
}

// ───────────────────── Playlist ─────────────────────
pub struct Playlist {
    pub tracks: Vec<Track>,
    pub current_index: Option<usize>,
    pub shuffle_enabled: bool,
    pub repeat_mode: RepeatMode,
    paths_set: HashSet<String>,
    shuffle_bag: Vec<usize>,
    play_history: Vec<String>,
    play_queue: Vec<String>,
    pub search_filter: String,
}

impl Playlist {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            current_index: None,
            shuffle_enabled: false,
            repeat_mode: RepeatMode::Off,
            paths_set: HashSet::new(),
            shuffle_bag: Vec::new(),
            play_history: Vec::new(),
            play_queue: Vec::new(),
            search_filter: String::new(),
        }
    }

    /// Add paths (files or directories), returns number added and index of first new track
    pub fn add_paths(&mut self, paths: &[String]) -> (usize, Option<usize>) {
        let first_new_idx = self.tracks.len();
        let mut count = 0;

        for p in paths {
            let path = Path::new(p);

            if path.is_dir() {
                let mut sub: Vec<String> = Vec::new();
                if let Ok(entries) = std::fs::read_dir(path) {
                    for entry in entries.flatten() {
                        sub.push(entry.path().to_string_lossy().to_string());
                    }
                }
                sub.sort();
                let (c, _) = self.add_paths(&sub);
                count += c;
                continue;
            }

            // Handle M3U
            if let Some(ext) = path.extension() {
                let ext_lower = ext.to_string_lossy().to_lowercase();
                if ext_lower == "m3u" || ext_lower == "m3u8" {
                    let entries = read_m3u(p);
                    let (c, _) = self.add_paths(&entries);
                    count += c;
                    continue;
                }
            }

            if !is_audio_file(p) {
                continue;
            }

            let canonical = match std::fs::canonicalize(path) {
                Ok(c) => c.to_string_lossy().to_string(),
                Err(_) => p.clone(),
            };

            if self.paths_set.contains(&canonical) {
                continue;
            }
            if !path.exists() {
                continue;
            }

            let track = Track::from_path(&canonical);
            self.tracks.push(track);
            self.paths_set.insert(canonical);
            count += 1;
        }

        self.reset_shuffle_bag();
        let first = if count > 0 { Some(first_new_idx) } else { None };
        (count, first)
    }

    pub fn remove(&mut self, index: usize) {
        if index >= self.tracks.len() {
            return;
        }
        let path = self.tracks[index].path.clone();
        self.paths_set.remove(&path);
        self.tracks.remove(index);

        // Fix current_index
        if let Some(ci) = self.current_index {
            if ci == index {
                self.current_index = None;
            } else if ci > index {
                self.current_index = Some(ci - 1);
            }
        }
        self.reset_shuffle_bag();
    }

    pub fn clear(&mut self) {
        self.tracks.clear();
        self.paths_set.clear();
        self.current_index = None;
        self.shuffle_bag.clear();
        self.play_history.clear();
        self.play_queue.clear();
    }

    pub fn current(&self) -> Option<&Track> {
        self.current_index.and_then(|i| self.tracks.get(i))
    }

    pub fn current_path(&self) -> Option<&str> {
        self.current().map(|t| t.path.as_str())
    }

    pub fn set_current_by_index(&mut self, idx: usize) -> bool {
        if idx < self.tracks.len() {
            self.current_index = Some(idx);
            let path = self.tracks[idx].path.clone();
            self.push_history(&path);
            true
        } else {
            false
        }
    }

    pub fn set_current_by_path(&mut self, path: &str) -> bool {
        if let Some(idx) = self.index_of(path) {
            self.set_current_by_index(idx)
        } else {
            false
        }
    }

    pub fn index_of(&self, path: &str) -> Option<usize> {
        self.tracks.iter().position(|t| t.path == path)
    }

    pub fn next(&mut self) -> Option<usize> {
        if self.tracks.is_empty() {
            return None;
        }

        // Queue first
        if let Some(queued) = self.play_queue.first().cloned() {
            self.play_queue.remove(0);
            if let Some(idx) = self.index_of(&queued) {
                self.current_index = Some(idx);
                self.push_history(&queued);
                return Some(idx);
            }
        }

        // Shuffle
        if self.shuffle_enabled {
            if self.shuffle_bag.is_empty() {
                if self.repeat_mode == RepeatMode::All {
                    self.reset_shuffle_bag();
                } else {
                    return None;
                }
            }
            if let Some(idx) = self.shuffle_bag.pop() {
                self.current_index = Some(idx);
                self.push_history(&self.tracks[idx].path.clone());
                return Some(idx);
            }
            return None;
        }

        // Sequential
        let next_idx = match self.current_index {
            Some(i) => {
                if i + 1 < self.tracks.len() {
                    i + 1
                } else if self.repeat_mode == RepeatMode::All {
                    0
                } else {
                    return None;
                }
            }
            None => 0,
        };
        self.current_index = Some(next_idx);
        self.push_history(&self.tracks[next_idx].path.clone());
        Some(next_idx)
    }

    pub fn prev(&mut self) -> Option<usize> {
        if self.tracks.is_empty() {
            return None;
        }

        // Shuffle: go back in history
        if self.shuffle_enabled && self.play_history.len() >= 2 {
            self.play_history.pop(); // remove current
            if let Some(prev_path) = self.play_history.last().cloned() {
                if let Some(idx) = self.index_of(&prev_path) {
                    self.current_index = Some(idx);
                    return Some(idx);
                }
            }
        }

        let prev_idx = match self.current_index {
            Some(i) => {
                if i > 0 {
                    i - 1
                } else if self.repeat_mode == RepeatMode::All {
                    self.tracks.len() - 1
                } else {
                    return None;
                }
            }
            None => 0,
        };
        self.current_index = Some(prev_idx);
        self.push_history(&self.tracks[prev_idx].path.clone());
        Some(prev_idx)
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle_enabled = !self.shuffle_enabled;
        self.reset_shuffle_bag();
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat_mode = self.repeat_mode.cycle();
    }

    pub fn queue_next(&mut self, path: &str) {
        self.play_queue.retain(|p| p != path);
        self.play_queue.insert(0, path.to_string());
    }

    pub fn history(&self) -> &[String] {
        &self.play_history
    }

    pub fn filtered_indices(&self) -> Vec<usize> {
        if self.search_filter.is_empty() {
            return (0..self.tracks.len()).collect();
        }
        let term = self.search_filter.to_lowercase();
        self.tracks
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.title.to_lowercase().contains(&term)
                    || t.artist.to_lowercase().contains(&term)
                    || t.path.to_lowercase().contains(&term)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn paths_for_save(&self) -> Vec<String> {
        self.tracks.iter().map(|t| t.path.clone()).collect()
    }

    fn push_history(&mut self, path: &str) {
        if self.play_history.last().map(|s| s.as_str()) != Some(path) {
            self.play_history.push(path.to_string());
            // Keep last 50
            if self.play_history.len() > 50 {
                self.play_history.remove(0);
            }
        }
    }

    fn reset_shuffle_bag(&mut self) {
        if !self.shuffle_enabled || self.tracks.is_empty() {
            self.shuffle_bag.clear();
            return;
        }

        let current_path = self.current().map(|t| t.path.clone());
        let mut indices: Vec<usize> = (0..self.tracks.len())
            .filter(|i| {
                current_path
                    .as_ref()
                    .map_or(true, |cp| self.tracks[*i].path != *cp)
            })
            .collect();
        let mut rng = rand::thread_rng();
        indices.shuffle(&mut rng);
        self.shuffle_bag = indices;
    }
}

// ───────────────────── Helpers ─────────────────────
pub fn is_audio_file(path: &str) -> bool {
    let path = Path::new(path);
    path.extension()
        .map(|ext| {
            let e = ext.to_string_lossy().to_lowercase();
            AUDIO_EXTENSIONS.contains(&e.as_str())
        })
        .unwrap_or(false)
}

pub fn read_m3u(path: &str) -> Vec<String> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };
    let base = Path::new(path).parent().unwrap_or(Path::new("."));
    content
        .lines()
        .filter(|l| {
            let l = l.trim();
            !l.is_empty() && !l.starts_with('#')
        })
        .map(|l| {
            let p = Path::new(l.trim());
            if p.is_absolute() {
                l.trim().to_string()
            } else {
                base.join(p).to_string_lossy().to_string()
            }
        })
        .collect()
}

pub fn save_m3u(path: &str, tracks: &[String]) -> Result<(), std::io::Error> {
    let content = tracks.join("\n") + "\n";
    std::fs::write(path, content)
}
