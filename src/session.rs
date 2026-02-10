use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Track statistics (play count, rating, favorite, etc.)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackStats {
    pub play_count: u32,
    pub rating: u8, // 0-5
    pub is_favorite: bool,
    pub last_played: f64, // unix timestamp
}

impl Default for TrackStats {
    fn default() -> Self {
        Self {
            play_count: 0,
            rating: 0,
            is_favorite: false,
            last_played: 0.0,
        }
    }
}

/// Full session state persisted to disk
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionData {
    pub playlist_paths: Vec<String>,
    pub current_path: Option<String>,
    pub volume: f32,
    pub speed: f32,
    pub shuffle: bool,
    pub repeat_mode: String, // "off", "all", "one"
    pub resume_positions: HashMap<String, u64>, // path -> ms
    pub track_stats: HashMap<String, TrackStats>,
    pub crossfade_ms: u32,
    pub video_bg_enabled: bool,
    pub particles_enabled: bool,
    pub resume_enabled: bool,
    // EQ
    pub eq_enabled: bool,
    pub eq_bands: Vec<f32>,       // 10-band gain values in dB (-12.0 to +12.0)
    pub eq_preset: String,        // "flat", "bass_boost", "treble_boost", etc.
    pub show_eq: bool,
    // Effects
    pub reverb_mix: f32,          // 0.0 - 1.0
    pub bass_boost: f32,          // 0.0 - 1.0
    pub stereo_width: f32,        // 0.0 - 2.0 (1.0 = normal)
}

impl Default for SessionData {
    fn default() -> Self {
        Self {
            playlist_paths: Vec::new(),
            current_path: None,
            volume: 0.5,
            speed: 1.0,
            shuffle: false,
            repeat_mode: "off".into(),
            resume_positions: HashMap::new(),
            track_stats: HashMap::new(),
            crossfade_ms: 0,
            video_bg_enabled: true,
            particles_enabled: true,
            resume_enabled: true,
            eq_enabled: false,
            eq_bands: vec![0.0; 10],
            eq_preset: "flat".into(),
            show_eq: false,
            reverb_mix: 0.0,
            bass_boost: 0.0,
            stereo_width: 1.0,
        }
    }
}

impl SessionData {
    pub fn save_path() -> PathBuf {
        let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("KrakenPlayer");
        std::fs::create_dir_all(&path).ok();
        path.push("session.json");
        path
    }

    pub fn load() -> Self {
        let path = Self::save_path();
        if !path.exists() {
            return Self::default();
        }
        match std::fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let path = Self::save_path();
        if let Ok(content) = serde_json::to_string_pretty(self) {
            std::fs::write(&path, content).ok();
        }
    }

    pub fn get_stats(&self, path: &str) -> TrackStats {
        self.track_stats.get(path).cloned().unwrap_or_default()
    }

    pub fn set_stats(&mut self, path: &str, stats: TrackStats) {
        self.track_stats.insert(path.to_string(), stats);
    }

    pub fn increment_play_count(&mut self, path: &str) {
        let mut stats = self.get_stats(path);
        stats.play_count += 1;
        stats.last_played = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();
        self.set_stats(path, stats);
    }
}
