use regex::Regex;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub time_ms: u64,
    pub text: String,
}

pub struct Lyrics {
    pub lines: Vec<LyricLine>,
    pub current_index: Option<usize>,
}

impl Lyrics {
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            current_index: None,
        }
    }

    pub fn load(&mut self, audio_path: &str) {
        self.lines.clear();
        self.current_index = None;

        let lrc_path = Path::new(audio_path).with_extension("lrc");
        if !lrc_path.exists() {
            return;
        }

        if let Ok(content) = std::fs::read_to_string(&lrc_path) {
            self.parse(&content);
        }
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.current_index = None;
    }

    fn parse(&mut self, content: &str) {
        let re = Regex::new(r"\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\]").unwrap();

        for line in content.lines() {
            let stamps: Vec<_> = re.captures_iter(line).collect();
            if stamps.is_empty() {
                continue;
            }

            let text = re.replace_all(line, "").trim().to_string();

            for cap in &stamps {
                let mm: u64 = cap[1].parse().unwrap_or(0);
                let ss: u64 = cap[2].parse().unwrap_or(0);
                let frac_str = cap.get(3).map(|m| m.as_str()).unwrap_or("0");
                let frac_ms = if frac_str.len() == 3 {
                    frac_str.parse::<u64>().unwrap_or(0)
                } else {
                    // centiseconds or single digit
                    let val: u64 = frac_str.parse().unwrap_or(0);
                    val * (10u64.pow(3 - frac_str.len() as u32))
                };

                let time_ms = mm * 60_000 + ss * 1_000 + frac_ms;
                self.lines.push(LyricLine {
                    time_ms,
                    text: text.clone(),
                });
            }
        }

        self.lines.sort_by_key(|l| l.time_ms);
    }

    /// Update current lyric line based on playback position.
    /// Returns true if the index changed.
    pub fn sync(&mut self, position_ms: u64) -> bool {
        if self.lines.is_empty() {
            let changed = self.current_index.is_some();
            self.current_index = None;
            return changed;
        }

        // Find the last line <= position
        let new_idx = self
            .lines
            .partition_point(|l| l.time_ms <= position_ms)
            .checked_sub(1);

        let changed = self.current_index != new_idx;
        self.current_index = new_idx;
        changed
    }

    pub fn current_text(&self) -> Option<&str> {
        self.current_index
            .and_then(|i| self.lines.get(i))
            .map(|l| l.text.as_str())
    }

    pub fn is_loaded(&self) -> bool {
        !self.lines.is_empty()
    }
}
