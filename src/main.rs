#![windows_subsystem = "windows"]

use eframe::egui;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

mod audio;
mod eq;
mod lyrics;
mod playlist;
mod session;
mod video;
mod visuals;

use audio::{AudioEngine, NUM_BARS};
use eq::{EQ_BAND_COUNT, EQ_LABELS, PRESETS};
use lyrics::Lyrics;
use playlist::{Playlist, RepeatMode};
use session::SessionData;
use video::VideoBackground;
use visuals::{ParticleSystem, VisStyle};

// ───────────────────── Cyan / Neon Blue Theme ─────────────────────
const ACCENT: egui::Color32 = egui::Color32::from_rgb(0, 200, 255);     // Bright cyan
const ACCENT_DIM: egui::Color32 = egui::Color32::from_rgb(0, 120, 180); // Darker cyan
const BG_DARK: egui::Color32 = egui::Color32::from_rgb(12, 12, 18);     // Near-black with blue tint
const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(230, 235, 240);
const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(160, 170, 185);
const TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(80, 90, 110);
const PINK: egui::Color32 = egui::Color32::from_rgb(255, 64, 129);      // Heart / favorite

fn main() -> eframe::Result<()> {
    // Collect CLI args (skip argv[0] = exe path). Used for file associations.
    let cli_files: Vec<String> = std::env::args().skip(1).collect();

    // Load the app icon from embedded PNG bytes
    let icon_data = {
        let png_bytes = include_bytes!("../kraken_player.png");
        let img = image::load_from_memory(png_bytes).expect("Failed to load icon");
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        egui::IconData {
            rgba: rgba.into_raw(),
            width: w,
            height: h,
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 860.0])
            .with_min_inner_size([860.0, 700.0])
            .with_title("Kraken Player")
            .with_icon(std::sync::Arc::new(icon_data))
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Kraken Player",
        options,
        Box::new(move |cc| Ok(Box::new(KrakenApp::new(cc, cli_files)))),
    )
}

// ───────────────────── App State ─────────────────────
#[allow(dead_code)]
struct KrakenApp {
    audio: AudioEngine,
    playlist: Playlist,
    lyrics: Lyrics,
    video_bg: VideoBackground,
    particles: ParticleSystem,
    session: SessionData,

    // UI state
    vis_style: VisStyle,
    search_text: String,
    status_msg: String,
    status_time: Instant,

    // Seek
    seeking: bool,
    seek_pos_ms: u64,

    // A-B loop
    ab_a_ms: Option<u64>,
    ab_b_ms: Option<u64>,

    // Sleep timer
    sleep_end: Option<Instant>,

    // Crossfade
    crossfade_active: bool,
    crossfade_start_vol: f32,
    crossfade_start_time: Option<Instant>,

    // Mute
    pre_mute_vol: f32,

    // Mini mode
    mini_mode: bool,
    always_on_top: bool,

    // Panels
    show_lyrics: bool,
    show_history: bool,

    // Album art texture
    cover_texture: Option<egui::TextureHandle>,
    cover_path: Option<String>, // track path for which cover is loaded

    // Video background texture
    video_texture: Option<egui::TextureHandle>,

    // Dropped files queue
    dropped_files: Vec<String>,

    // Context menu
    context_menu_track: Option<usize>,

    // EQ panel
    show_eq: bool,
    eq_bands: [f32; EQ_BAND_COUNT],   // local copy of gains for UI sliders
    eq_preset_name: String,
    eq_enabled: bool,
    reverb_mix: f32,
    bass_boost: f32,
    stereo_width: f32,
}

impl KrakenApp {
    fn new(cc: &eframe::CreationContext<'_>, cli_files: Vec<String>) -> Self {
        // Set dark visuals
        let mut visuals = egui::Visuals::dark();
        visuals.override_text_color = Some(TEXT_PRIMARY);
        visuals.widgets.noninteractive.bg_fill = BG_DARK;
        visuals.window_fill = BG_DARK;
        visuals.panel_fill = BG_DARK;
        cc.egui_ctx.set_visuals(visuals);

        // Request continuous repaint for animations
        cc.egui_ctx.request_repaint();

        // Load session
        let session = SessionData::load();

        // Find video file
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));

        // Also check the script directory (parent of kraken_player)
        let project_dir = exe_dir.parent().unwrap_or(&exe_dir);

        let fallback_dir = PathBuf::from(r"C:\Users\The Kraken\Desktop\test\python_mp3_player");
        let video_path = find_mp4_in_dirs(&[
            exe_dir.as_path(),
            project_dir,
            fallback_dir.as_path(),
        ]);

        let video_bg = if let Some(ref vp) = video_path {
            if session.video_bg_enabled {
                VideoBackground::new(vp)
            } else {
                let vb = VideoBackground::new(vp);
                vb.set_enabled(false);
                vb
            }
        } else {
            VideoBackground::none()
        };

        let mut app = Self {
            audio: AudioEngine::new(),
            playlist: Playlist::new(),
            lyrics: Lyrics::new(),
            video_bg,
            particles: ParticleSystem::new(),
            session: session.clone(),

            vis_style: VisStyle::Bars,
            search_text: String::new(),
            status_msg: "Ready. Drop files or use File > Open.".into(),
            status_time: Instant::now(),

            seeking: false,
            seek_pos_ms: 0,

            ab_a_ms: None,
            ab_b_ms: None,

            sleep_end: None,

            crossfade_active: false,
            crossfade_start_vol: 0.5,
            crossfade_start_time: None,

            pre_mute_vol: 0.5,

            mini_mode: false,
            always_on_top: false,

            show_lyrics: false,
            show_history: false,

            cover_texture: None,
            cover_path: None,

            video_texture: None,

            dropped_files: Vec::new(),

            context_menu_track: None,

            show_eq: false,
            eq_bands: [0.0; EQ_BAND_COUNT],
            eq_preset_name: "flat".into(),
            eq_enabled: false,
            reverb_mix: 0.0,
            bass_boost: 0.0,
            stereo_width: 1.0,
        };

        // Restore session
        app.restore_session(session);

        // Handle files passed via command line (file associations / "Open with")
        // This takes priority over session restore - if the user double-clicked a file,
        // they want THAT file to play, not whatever was playing before.
        if !cli_files.is_empty() {
            let audio_files: Vec<String> = cli_files
                .into_iter()
                .filter(|f| playlist::is_audio_file(f))
                .collect();
            if !audio_files.is_empty() {
                // Clear the restored playlist and load only the requested file(s)
                app.playlist.clear();
                app.playlist.add_paths(&audio_files);
                // Play the first file immediately, skip resume position
                if app.playlist.set_current_by_index(0) {
                    let track = app.playlist.tracks[0].clone();
                    if app.audio.load(&track.path) {
                        app.lyrics.load(&track.path);
                        app.ab_a_ms = None;
                        app.ab_b_ms = None;
                        app.cover_path = None;
                        app.set_status(&format!("Now playing: {}", track.display_name()));
                    }
                }
            }
        }

        app
    }

    fn restore_session(&mut self, session: SessionData) {
        self.audio.set_volume(session.volume);
        self.audio.set_speed(session.speed);
        self.particles.enabled = session.particles_enabled;
        self.session = session.clone();

        if !session.playlist_paths.is_empty() {
            self.playlist.add_paths(&session.playlist_paths);
        }

        self.playlist.shuffle_enabled = session.shuffle;
        match session.repeat_mode.as_str() {
            "all" => self.playlist.repeat_mode = RepeatMode::All,
            "one" => self.playlist.repeat_mode = RepeatMode::One,
            _ => self.playlist.repeat_mode = RepeatMode::Off,
        }

        if let Some(ref cp) = session.current_path {
            self.playlist.set_current_by_path(cp);
        }

        // Restore EQ state
        self.show_eq = session.show_eq;
        self.eq_enabled = session.eq_enabled;
        self.eq_preset_name = session.eq_preset.clone();
        self.reverb_mix = session.reverb_mix;
        self.bass_boost = session.bass_boost;
        self.stereo_width = session.stereo_width;

        // Restore EQ bands
        if session.eq_bands.len() == EQ_BAND_COUNT {
            for (i, &g) in session.eq_bands.iter().enumerate() {
                self.eq_bands[i] = g;
            }
        }

        // Apply to audio engine's EQ processor
        if let Ok(mut eq) = self.audio.eq_processor().lock() {
            eq.enabled = self.eq_enabled;
            eq.gains_db = self.eq_bands;
            eq.reverb_mix = self.reverb_mix;
            eq.bass_boost_amount = self.bass_boost;
            eq.stereo_width = self.stereo_width;
            eq.update_filters();
        }
    }

    fn save_session(&self) {
        let mut session = self.session.clone();
        session.playlist_paths = self.playlist.paths_for_save();
        session.current_path = self.playlist.current_path().map(|s| s.to_string());
        session.volume = self.audio.volume();
        session.speed = self.audio.speed();
        session.shuffle = self.playlist.shuffle_enabled;
        session.repeat_mode = match self.playlist.repeat_mode {
            RepeatMode::Off => "off",
            RepeatMode::All => "all",
            RepeatMode::One => "one",
        }
        .into();
        session.video_bg_enabled = self.video_bg.is_enabled();
        session.particles_enabled = self.particles.enabled;
        session.show_eq = self.show_eq;
        session.eq_enabled = self.eq_enabled;
        session.eq_bands = self.eq_bands.to_vec();
        session.eq_preset = self.eq_preset_name.clone();
        session.reverb_mix = self.reverb_mix;
        session.bass_boost = self.bass_boost;
        session.stereo_width = self.stereo_width;
        session.save();
    }

    fn set_status(&mut self, msg: &str) {
        self.status_msg = msg.to_string();
        self.status_time = Instant::now();
    }

    fn play_track(&mut self, index: usize) {
        if !self.playlist.set_current_by_index(index) {
            return;
        }
        let track = self.playlist.tracks[index].clone();
        if self.audio.load(&track.path) {
            self.lyrics.load(&track.path);
            self.session.increment_play_count(&track.path);

            // Resume position
            if self.session.resume_enabled {
                if let Some(&pos_ms) = self.session.resume_positions.get(&track.path) {
                    if pos_ms > 0 {
                        self.audio
                            .seek(Duration::from_millis(pos_ms));
                    }
                }
            }

            // Clear A-B
            self.ab_a_ms = None;
            self.ab_b_ms = None;

            self.set_status(&format!("Now playing: {}", track.display_name()));
            self.cover_path = None; // Force reload cover
        }
    }

    #[allow(dead_code)]
    fn play_path(&mut self, path: &str) {
        if let Some(idx) = self.playlist.index_of(path) {
            self.play_track(idx);
        }
    }

    fn toggle_play(&mut self) {
        if self.audio.is_playing() {
            self.audio.pause();
        } else if self.audio.is_paused() {
            self.audio.play();
        } else if let Some(idx) = self.playlist.current_index {
            self.play_track(idx);
        } else if !self.playlist.tracks.is_empty() {
            self.play_track(0);
        }
    }

    fn stop(&mut self) {
        // Save resume position
        if let Some(path) = self.playlist.current_path() {
            self.session
                .resume_positions
                .insert(path.to_string(), 0);
        }
        self.audio.stop();
        self.ab_a_ms = None;
        self.ab_b_ms = None;
    }

    fn next_track(&mut self) {
        if let Some(idx) = self.playlist.next() {
            self.play_track(idx);
        } else {
            self.stop();
        }
    }

    fn prev_track(&mut self) {
        if let Some(idx) = self.playlist.prev() {
            self.play_track(idx);
        }
    }

    fn add_files_dialog(&mut self) {
        let files = rfd::FileDialog::new()
            .add_filter(
                "Audio Files",
                &["mp3", "wav", "ogg", "flac", "m4a", "m3u", "m3u8"],
            )
            .pick_files();

        if let Some(files) = files {
            let paths: Vec<String> = files.iter().map(|f| f.to_string_lossy().to_string()).collect();
            let (count, first) = self.playlist.add_paths(&paths);
            if count > 0 {
                self.set_status(&format!("Added {count} track(s)"));
                if !self.audio.is_playing() && !self.audio.is_paused() {
                    if let Some(idx) = first {
                        self.play_track(idx);
                    }
                }
            }
        }
    }

    fn add_folder_dialog(&mut self) {
        let folder = rfd::FileDialog::new().pick_folder();
        if let Some(folder) = folder {
            let paths = vec![folder.to_string_lossy().to_string()];
            let (count, first) = self.playlist.add_paths(&paths);
            if count > 0 {
                self.set_status(&format!("Added {count} track(s)"));
                if !self.audio.is_playing() && !self.audio.is_paused() {
                    if let Some(idx) = first {
                        self.play_track(idx);
                    }
                }
            }
        }
    }

    fn format_time(ms: u64) -> String {
        let total_secs = ms / 1000;
        let mins = total_secs / 60;
        let secs = total_secs % 60;
        format!("{mins}:{secs:02}")
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<String> = ctx
            .input(|i| {
                i.raw.dropped_files
                    .iter()
                    .filter_map(|f| f.path.as_ref().map(|p| p.to_string_lossy().to_string()))
                    .collect()
            });

        if !dropped.is_empty() {
            let was_playing = self.audio.is_playing() || self.audio.is_paused();
            let (count, first) = self.playlist.add_paths(&dropped);
            if count > 0 {
                self.set_status(&format!("Added {count} track(s)"));
                if !was_playing {
                    if let Some(idx) = first {
                        self.play_track(idx);
                    }
                }
            }
        }
    }

    fn update_logic(&mut self) {
        // Check if track finished
        if self.audio.is_finished() {
            // Save resume = 0
            if let Some(path) = self.playlist.current_path() {
                self.session
                    .resume_positions
                    .insert(path.to_string(), 0);
            }

            if self.playlist.repeat_mode == RepeatMode::One {
                if let Some(idx) = self.playlist.current_index {
                    self.play_track(idx);
                    return;
                }
            }
            self.next_track();
        }

        // A-B loop
        if let (Some(a), Some(b)) = (self.ab_a_ms, self.ab_b_ms) {
            let pos = self.audio.position().as_millis() as u64;
            if pos >= b {
                self.audio.seek(Duration::from_millis(a));
            }
        }

        // Sleep timer
        if let Some(end) = self.sleep_end {
            if Instant::now() >= end {
                self.stop();
                self.sleep_end = None;
                self.set_status("Sleep timer: playback stopped");
            }
        }

        // Crossfade
        if self.crossfade_active {
            if let Some(start) = self.crossfade_start_time {
                let elapsed = start.elapsed().as_millis() as u32;
                let total = self.session.crossfade_ms;
                if elapsed >= total {
                    self.crossfade_active = false;
                    self.audio.set_volume(self.crossfade_start_vol);
                } else {
                    let frac = elapsed as f32 / total as f32;
                    self.audio
                        .set_volume(self.crossfade_start_vol * (1.0 - frac));
                }
            }
        } else if self.session.crossfade_ms > 0 && self.audio.is_playing() {
            let dur = self.audio.duration().as_millis() as u64;
            let pos = self.audio.position().as_millis() as u64;
            if dur > 0 {
                let remaining = dur.saturating_sub(pos);
                if remaining > 0 && remaining <= self.session.crossfade_ms as u64 {
                    self.crossfade_active = true;
                    self.crossfade_start_vol = self.audio.volume();
                    self.crossfade_start_time = Some(Instant::now());
                }
            }
        }

        // Save resume position periodically
        if self.audio.is_playing() {
            if let Some(path) = self.playlist.current_path() {
                let pos = self.audio.position().as_millis() as u64;
                self.session
                    .resume_positions
                    .insert(path.to_string(), pos);
            }
        }

        // Update spectrum
        self.audio.update_spectrum();

        // Update lyrics
        if self.audio.is_playing() {
            let pos = self.audio.position().as_millis() as u64;
            self.lyrics.sync(pos);
        }
    }

    fn update_cover_texture(&mut self, ctx: &egui::Context) {
        let current_path = self.playlist.current_path().map(|s| s.to_string());
        if self.cover_path == current_path {
            return; // Already loaded
        }
        self.cover_path = current_path.clone();
        self.cover_texture = None;

        if let Some(track) = self.playlist.current() {
            if let Some(ref art_data) = track.cover_art {
                if let Ok(img) = image::load_from_memory(art_data) {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let pixels = rgba.into_raw();
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
                    self.cover_texture = Some(ctx.load_texture(
                        "album_art",
                        color_image,
                        egui::TextureOptions::LINEAR,
                    ));
                }
            }
        }
    }

    fn update_video_texture(&mut self, ctx: &egui::Context) {
        if let Some(frame) = self.video_bg.get_frame() {
            let size = [frame.width as usize, frame.height as usize];
            let color_image =
                egui::ColorImage::from_rgba_unmultiplied(size, &frame.rgba);
            self.video_texture = Some(ctx.load_texture(
                "video_bg",
                color_image,
                egui::TextureOptions::LINEAR,
            ));
        }
    }
}

impl eframe::App for KrakenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle dropped files
        self.handle_dropped_files(ctx);

        // Logic updates
        self.update_logic();

        // Update textures
        self.update_cover_texture(ctx);
        self.update_video_texture(ctx);

        // Particles
        let screen = ctx.screen_rect();
        self.particles
            .update(screen.width(), screen.height(), self.audio.is_playing());

        // Keyboard shortcuts
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) && !i.modifiers.any() {
                // Defer to avoid borrow issues
            }
        });
        let space_pressed = ctx.input(|i| i.key_pressed(egui::Key::Space) && !i.modifiers.any());
        let escape_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let m_pressed = ctx.input(|i| i.key_pressed(egui::Key::M) && !i.modifiers.ctrl);
        let s_pressed = ctx.input(|i| i.key_pressed(egui::Key::S) && !i.modifiers.ctrl);
        let r_pressed = ctx.input(|i| i.key_pressed(egui::Key::R) && !i.modifiers.ctrl);
        let plus_pressed = ctx.input(|i| {
            i.key_pressed(egui::Key::Plus)
                || i.key_pressed(egui::Key::Equals)
        });
        let minus_pressed = ctx.input(|i| i.key_pressed(egui::Key::Minus));
        let _delete_pressed = ctx.input(|i| i.key_pressed(egui::Key::Delete));
        let e_pressed = ctx.input(|i| i.key_pressed(egui::Key::E) && !i.modifiers.ctrl);
        let ctrl_o = ctx.input(|i| i.key_pressed(egui::Key::O) && i.modifiers.ctrl);
        let _ctrl_f = ctx.input(|i| i.key_pressed(egui::Key::F) && i.modifiers.ctrl);

        if space_pressed { self.toggle_play(); }
        if escape_pressed { self.stop(); }
        if m_pressed {
            // Toggle mute
            let vol = self.audio.volume();
            if vol > 0.0 {
                self.pre_mute_vol = vol;
                self.audio.set_volume(0.0);
            } else {
                self.audio.set_volume(self.pre_mute_vol);
            }
        }
        if s_pressed { self.playlist.toggle_shuffle(); self.set_status(if self.playlist.shuffle_enabled { "Shuffle On" } else { "Shuffle Off" }); }
        if r_pressed { self.playlist.cycle_repeat(); self.set_status(self.playlist.repeat_mode.label()); }
        if plus_pressed {
            let v = (self.audio.volume() + 0.05).min(1.0);
            self.audio.set_volume(v);
        }
        if minus_pressed {
            let v = (self.audio.volume() - 0.05).max(0.0);
            self.audio.set_volume(v);
        }
        if e_pressed { self.show_eq = !self.show_eq; }
        if ctrl_o { self.add_files_dialog(); }

        // ─────────── Menu Bar ───────────
        egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Add Files... (Ctrl+O)").clicked() {
                        ui.close_menu();
                        self.add_files_dialog();
                    }
                    if ui.button("Add Folder...").clicked() {
                        ui.close_menu();
                        self.add_folder_dialog();
                    }
                    ui.separator();
                    if ui.button("Open Playlist (M3U)...").clicked() {
                        ui.close_menu();
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("M3U", &["m3u", "m3u8"])
                            .pick_file()
                        {
                            let paths = vec![file.to_string_lossy().to_string()];
                            self.playlist.add_paths(&paths);
                        }
                    }
                    if ui.button("Save Playlist (M3U)...").clicked() {
                        ui.close_menu();
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("M3U8", &["m3u8"])
                            .save_file()
                        {
                            let paths = self.playlist.paths_for_save();
                            playlist::save_m3u(&file.to_string_lossy(), &paths).ok();
                            self.set_status("Playlist saved");
                        }
                    }
                    ui.separator();
                    if ui.button("Clear Playlist").clicked() {
                        ui.close_menu();
                        self.playlist.clear();
                        self.lyrics.clear();
                        self.stop();
                        self.cover_texture = None;
                        self.cover_path = None;
                        self.set_status("Playlist cleared");
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        self.save_session();
                        std::process::exit(0);
                    }
                });

                ui.menu_button("Playback", |ui| {
                    if ui.button("Play/Pause (Space)").clicked() { ui.close_menu(); self.toggle_play(); }
                    if ui.button("Stop (Esc)").clicked() { ui.close_menu(); self.stop(); }
                    ui.separator();
                    if ui.button("Previous").clicked() { ui.close_menu(); self.prev_track(); }
                    if ui.button("Next").clicked() { ui.close_menu(); self.next_track(); }
                    ui.separator();
                    let shuffle_label = if self.playlist.shuffle_enabled { "✓ Shuffle (S)" } else { "  Shuffle (S)" };
                    if ui.button(shuffle_label).clicked() { ui.close_menu(); self.playlist.toggle_shuffle(); }
                    if ui.button(format!("  {} (R)", self.playlist.repeat_mode.label())).clicked() {
                        ui.close_menu();
                        self.playlist.cycle_repeat();
                    }
                    ui.separator();
                    let resume_label = if self.session.resume_enabled { "✓ Resume Playback" } else { "  Resume Playback" };
                    if ui.button(resume_label).clicked() {
                        ui.close_menu();
                        self.session.resume_enabled = !self.session.resume_enabled;
                    }
                    if ui.button("Crossfade...").clicked() {
                        ui.close_menu();
                        // Simple toggle between 0 and 3000ms
                        if self.session.crossfade_ms > 0 {
                            self.session.crossfade_ms = 0;
                            self.set_status("Crossfade off");
                        } else {
                            self.session.crossfade_ms = 3000;
                            self.set_status("Crossfade: 3000ms");
                        }
                    }
                });

                ui.menu_button("Tools", |ui| {
                    if ui.button("Sleep Timer...").clicked() {
                        ui.close_menu();
                        if self.sleep_end.is_some() {
                            self.sleep_end = None;
                            self.set_status("Sleep timer cancelled");
                        } else {
                            self.sleep_end = Some(Instant::now() + Duration::from_secs(30 * 60));
                            self.set_status("Sleep timer: 30 minutes");
                        }
                    }
                    ui.separator();
                    if ui.button("Set A (loop start)").clicked() {
                        ui.close_menu();
                        let pos = self.audio.position().as_millis() as u64;
                        self.ab_a_ms = Some(pos);
                        if let Some(b) = self.ab_b_ms { if b <= pos { self.ab_b_ms = None; } }
                        self.set_status(&format!("A set: {}", Self::format_time(pos)));
                    }
                    if ui.button("Set B (loop end)").clicked() {
                        ui.close_menu();
                        let pos = self.audio.position().as_millis() as u64;
                        if let Some(a) = self.ab_a_ms {
                            if pos > a {
                                self.ab_b_ms = Some(pos);
                                self.set_status(&format!("B set: {}", Self::format_time(pos)));
                            } else {
                                self.set_status("B must be after A");
                            }
                        } else {
                            self.set_status("Set A first");
                        }
                    }
                    if ui.button("Clear A-B Loop").clicked() {
                        ui.close_menu();
                        self.ab_a_ms = None;
                        self.ab_b_ms = None;
                        self.set_status("A-B loop cleared");
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button(format!("{} Lyrics Panel", if self.show_lyrics { "✓" } else { " " })).clicked() {
                        ui.close_menu();
                        self.show_lyrics = !self.show_lyrics;
                    }
                    if ui.button(format!("{} Recently Played", if self.show_history { "✓" } else { " " })).clicked() {
                        ui.close_menu();
                        self.show_history = !self.show_history;
                    }
                    if ui.button(format!("{} Equalizer & FX (E)", if self.show_eq { "✓" } else { " " })).clicked() {
                        ui.close_menu();
                        self.show_eq = !self.show_eq;
                    }
                    if ui.button(format!("{} Mini Mode", if self.mini_mode { "✓" } else { " " })).clicked() {
                        ui.close_menu();
                        self.mini_mode = !self.mini_mode;
                    }
                    ui.separator();
                    let vbg = self.video_bg.is_enabled();
                    if ui.button(format!("{} Video Background", if vbg { "✓" } else { " " })).clicked() {
                        ui.close_menu();
                        self.video_bg.set_enabled(!vbg);
                        if !vbg { self.video_texture = None; }
                    }
                    if ui.button(format!("{} Particle Effects", if self.particles.enabled { "✓" } else { " " })).clicked() {
                        ui.close_menu();
                        self.particles.enabled = !self.particles.enabled;
                    }
                });
            });
        });

        // ─────────── Status Bar ───────────
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Status fades after 5 seconds
                    let age = self.status_time.elapsed().as_secs_f32();
                    let alpha = if age < 5.0 { 1.0 } else { (8.0 - age).max(0.0) / 3.0 };
                    let color = TEXT_DIM.linear_multiply(alpha);
                    ui.colored_label(color, &self.status_msg);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{} tracks", self.playlist.tracks.len()));
                        if let Some(end) = self.sleep_end {
                            let remaining = end.duration_since(Instant::now()).as_secs();
                            let mm = remaining / 60;
                            let ss = remaining % 60;
                            ui.colored_label(ACCENT, format!("Sleep: {mm:02}:{ss:02}"));
                        }
                    });
                });
            });

        // ─────────── Lyrics Side Panel ───────────
        if self.show_lyrics {
            egui::SidePanel::right("lyrics_panel")
                .min_width(200.0)
                .max_width(300.0)
                .show(ctx, |ui| {
                    ui.heading("Lyrics");
                    ui.separator();
                    if self.lyrics.is_loaded() {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (i, line) in self.lyrics.lines.iter().enumerate() {
                                let is_current = self.lyrics.current_index == Some(i);
                                let color = if is_current { ACCENT } else { TEXT_SECONDARY };
                                let text = egui::RichText::new(&line.text)
                                    .color(color)
                                    .size(if is_current { 16.0 } else { 14.0 });
                                if ui.add(egui::Label::new(text).sense(egui::Sense::click())).clicked() {
                                    self.audio
                                        .seek(Duration::from_millis(line.time_ms));
                                }
                            }
                        });
                    } else {
                        ui.colored_label(TEXT_DIM, "No lyrics loaded.\nPlace a .lrc file next to your audio file.");
                    }
                });
        }

        // ─────────── History Bottom Panel ───────────
        if self.show_history {
            egui::TopBottomPanel::bottom("history_panel")
                .min_height(100.0)
                .max_height(200.0)
                .show(ctx, |ui| {
                    ui.heading("Recently Played");
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let history = self.playlist.history().to_vec();
                        for path in history.iter().rev().take(30) {
                            let name = Path::new(path)
                                .file_stem()
                                .unwrap_or_default()
                                .to_string_lossy();
                            if ui
                                .add(egui::Label::new(
                                    egui::RichText::new(name.as_ref()).color(TEXT_SECONDARY),
                                ).sense(egui::Sense::click()))
                                .clicked()
                            {
                                if let Some(idx) = self.playlist.index_of(path) {
                                    self.play_track(idx);
                                }
                            }
                        }
                    });
                });
        }

        // ─────────── Central Panel ───────────
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG_DARK))
            .show(ctx, |ui| {
                // Draw video background
                if let Some(ref tex) = self.video_texture {
                    let rect = ui.max_rect();
                    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                    ui.painter().image(
                        tex.id(),
                        rect,
                        uv,
                        egui::Color32::WHITE,
                    );
                    // Dark overlay for readability
                    ui.painter().rect_filled(
                        rect,
                        0.0,
                        egui::Color32::from_black_alpha(120),
                    );
                }

                // Draw particles
                self.draw_particles(ui);

                // Main UI content
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(12.0);
                    self.draw_now_playing_card(ui, ctx);
                    ui.add_space(8.0);

                    if !self.mini_mode {
                        self.draw_visualizer(ui);
                        ui.add_space(8.0);
                        self.draw_search(ui);
                        ui.add_space(4.0);
                        self.draw_playlist(ui);
                        ui.add_space(8.0);
                    }

                    self.draw_seek_bar(ui);
                    ui.add_space(8.0);
                    self.draw_transport_controls(ui);
                    ui.add_space(4.0);
                    self.draw_secondary_controls(ui);
                    ui.add_space(4.0);

                    if self.show_eq {
                        self.draw_eq_panel(ui);
                    }

                    ui.add_space(12.0);
                });
            });

        // Request continuous repaint for animations
        ctx.request_repaint();
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_session();
    }
}

// ───────────────────── Drawing Methods ─────────────────────
impl KrakenApp {
    fn draw_particles(&self, ui: &mut egui::Ui) {
        let painter = ui.painter();
        for p in &self.particles.particles {
            let frac = (p.life / p.max_life).max(0.0);
            let alpha = (p.alpha * frac * 255.0) as u8;
            // Cyan particles matching the accent theme
            let color = egui::Color32::from_rgba_unmultiplied(0, 200, 255, alpha);
            let center = egui::pos2(p.x, p.y);

            // Glow (larger, more transparent)
            let glow_alpha = alpha / 4;
            let glow_color = egui::Color32::from_rgba_unmultiplied(0, 160, 255, glow_alpha);
            painter.circle_filled(center, p.radius * 3.0, glow_color);

            // Core
            painter.circle_filled(center, p.radius, color);
        }
    }

    fn draw_now_playing_card(&mut self, ui: &mut egui::Ui, _ctx: &egui::Context) {
        let card_frame = egui::Frame::NONE
            .fill(egui::Color32::from_rgba_premultiplied(10, 14, 22, 180))
            .corner_radius(16.0)
            .stroke(egui::Stroke::new(
                1.0,
                egui::Color32::from_rgba_unmultiplied(0, 150, 220, 30),
            ))
            .inner_margin(16.0);

        card_frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                // Album art
                let art_size = egui::vec2(120.0, 120.0);
                if let Some(ref tex) = self.cover_texture {
                    let img = egui::Image::new(tex)
                        .fit_to_exact_size(art_size)
                        .corner_radius(12.0);
                    ui.add(img);
                } else {
                    // Placeholder
                    let (rect, _) = ui.allocate_exact_size(art_size, egui::Sense::hover());
                    ui.painter().rect_filled(rect, 12.0, ACCENT_DIM);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "♫",
                        egui::FontId::proportional(48.0),
                        egui::Color32::from_white_alpha(200),
                    );
                }

                ui.add_space(16.0);

                ui.vertical(|ui| {
                    // Title
                    if let Some(track) = self.playlist.current() {
                        ui.label(
                            egui::RichText::new(&track.title)
                                .size(20.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );

                        let artist_line = if !track.artist.is_empty() && !track.album.is_empty() {
                            format!("{} • {}", track.artist, track.album)
                        } else if !track.artist.is_empty() {
                            track.artist.clone()
                        } else {
                            String::new()
                        };
                        if !artist_line.is_empty() {
                            ui.label(
                                egui::RichText::new(&artist_line)
                                    .size(14.0)
                                    .color(TEXT_SECONDARY),
                            );
                        }

                        // Current lyric
                        if let Some(lyric) = self.lyrics.current_text() {
                            ui.label(
                                egui::RichText::new(lyric)
                                    .size(14.0)
                                    .italics()
                                    .color(ACCENT),
                            );
                        }

                        // Star rating + favorite
                        ui.horizontal(|ui| {
                            let path = track.path.clone();
                            let mut stats = self.session.get_stats(&path);

                            // Stars
                            for star in 0..5 {
                                let filled = star < stats.rating;
                                let text = if filled { "★" } else { "☆" };
                                let color = if filled { ACCENT } else { TEXT_DIM };
                                if ui
                                    .add(
                                        egui::Label::new(
                                            egui::RichText::new(text).size(18.0).color(color),
                                        )
                                        .sense(egui::Sense::click()),
                                    )
                                    .clicked()
                                {
                                    let new_rating = star + 1;
                                    stats.rating = if stats.rating == new_rating {
                                        0
                                    } else {
                                        new_rating
                                    };
                                    self.session.set_stats(&path, stats.clone());
                                }
                            }

                            ui.add_space(8.0);

                            // Favorite
                            let fav_text = if stats.is_favorite { "♥" } else { "♡" };
                            let fav_color = if stats.is_favorite { PINK } else { TEXT_DIM };
                            if ui
                                .add(
                                    egui::Label::new(
                                        egui::RichText::new(fav_text).size(18.0).color(fav_color),
                                    )
                                    .sense(egui::Sense::click()),
                                )
                                .clicked()
                            {
                                stats.is_favorite = !stats.is_favorite;
                                self.session.set_stats(&path, stats);
                            }
                        });

                        // Play count
                        let stats = self.session.get_stats(&track.path);
                        if stats.play_count > 0 {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Played {} time{}",
                                    stats.play_count,
                                    if stats.play_count != 1 { "s" } else { "" }
                                ))
                                .size(11.0)
                                .color(TEXT_DIM),
                            );
                        }

                        // A-B label
                        if self.ab_a_ms.is_some() || self.ab_b_ms.is_some() {
                            let a = Self::format_time(self.ab_a_ms.unwrap_or(0));
                            let b = Self::format_time(self.ab_b_ms.unwrap_or(0));
                            ui.label(
                                egui::RichText::new(format!("A-B Loop: {a} → {b}"))
                                    .size(12.0)
                                    .color(ACCENT),
                            );
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("Drop audio files here...")
                                .size(20.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.label(
                            egui::RichText::new("or use File > Add Files")
                                .size(14.0)
                                .color(TEXT_DIM),
                        );
                    }
                });
            });
        });
    }

    fn draw_visualizer(&self, ui: &mut egui::Ui) {
        let spec = self.audio.spectrum();
        let bars = spec.lock().unwrap().bars;
        let desired_height = 80.0;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), desired_height),
            egui::Sense::click(),
        );

        let painter = ui.painter_at(rect);

        match self.vis_style {
            VisStyle::Bars => {
                let n = NUM_BARS;
                let gap = 2.0;
                let bar_w = (rect.width() - gap * (n as f32 - 1.0)) / n as f32;
                for i in 0..n {
                    let val = bars[i];
                    let bar_h = (val * rect.height() * 0.95).max(1.0);
                    let x = rect.left() + i as f32 * (bar_w + gap);
                    let y = rect.bottom() - bar_h;

                    // Cyan -> Blue -> Purple gradient across bars
                    let ratio = i as f32 / n as f32;
                    let hue = 0.5 + ratio * 0.2; // 0.5 (cyan) to 0.7 (blue-purple)
                    let brightness = 0.55 + val * 0.45;
                    let color = hsv_to_rgb(hue, 0.9, brightness);

                    painter.rect_filled(
                        egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(bar_w, bar_h)),
                        2.0,
                        color,
                    );
                }
            }
            VisStyle::Wave => {
                let n = NUM_BARS;
                let mid = rect.center().y;
                let mut points_top = Vec::new();
                let mut points_bot = Vec::new();
                for i in 0..n {
                    let x = rect.left() + (i as f32 / (n - 1) as f32) * rect.width();
                    let amp = bars[i] * rect.height() * 0.45;
                    points_top.push(egui::pos2(x, mid - amp));
                    points_bot.push(egui::pos2(x, mid + amp));
                }
                let stroke = egui::Stroke::new(2.0, ACCENT);
                let stroke_dim = egui::Stroke::new(1.5, ACCENT.linear_multiply(0.4));
                if points_top.len() >= 2 {
                    painter.add(egui::Shape::line(points_top, stroke));
                    painter.add(egui::Shape::line(points_bot, stroke_dim));
                }
            }
            VisStyle::Circle => {
                let center = rect.center();
                let base_r = rect.height().min(rect.width()) * 0.25;
                let n = NUM_BARS;
                for i in 0..n {
                    let angle = std::f32::consts::TAU * i as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
                    let val = bars[i];
                    let r_inner = base_r;
                    let r_outer = base_r + val * base_r * 1.2;

                    let p1 = egui::pos2(
                        center.x + r_inner * angle.cos(),
                        center.y + r_inner * angle.sin(),
                    );
                    let p2 = egui::pos2(
                        center.x + r_outer * angle.cos(),
                        center.y + r_outer * angle.sin(),
                    );

                    let ratio = i as f32 / n as f32;
                    let hue = 0.5 + ratio * 0.2; // Cyan -> Blue -> Purple
                    let color = hsv_to_rgb(hue, 0.9, 0.55 + val * 0.45);
                    painter.line_segment([p1, p2], egui::Stroke::new(2.5, color));
                }
            }
        }
    }

    fn draw_search(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("🔍");
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.playlist.search_filter)
                    .hint_text("Search playlist (Ctrl+F)...")
                    .desired_width(ui.available_width()),
            );
            // Ctrl+F focuses search
            let ctrl_f = ui.input(|i| i.key_pressed(egui::Key::F) && i.modifiers.ctrl);
            if ctrl_f {
                resp.request_focus();
            }
        });
    }

    fn draw_playlist(&mut self, ui: &mut egui::Ui) {
        let indices = self.playlist.filtered_indices();
        let current_idx = self.playlist.current_index;

        let available_height = (ui.available_height() - 200.0).max(100.0);
        egui::ScrollArea::vertical()
            .max_height(available_height)
            .show(ui, |ui| {
                let mut play_idx: Option<usize> = None;
                let mut remove_idx: Option<usize> = None;
                let mut queue_idx: Option<usize> = None;

                for &idx in &indices {
                    let track = &self.playlist.tracks[idx];
                    let is_current = current_idx == Some(idx);
                    let name = track.display_name();

                    let text = if is_current {
                        egui::RichText::new(format!("▶ {name}"))
                            .strong()
                            .color(ACCENT)
                    } else {
                        egui::RichText::new(&name).color(TEXT_PRIMARY)
                    };

                    let resp = ui.add(
                        egui::Label::new(text)
                            .sense(egui::Sense::click()),
                    );

                    if resp.double_clicked() {
                        play_idx = Some(idx);
                    }

                    resp.context_menu(|ui| {
                        if ui.button("▶  Play").clicked() {
                            play_idx = Some(idx);
                            ui.close_menu();
                        }
                        if ui.button("⏭  Queue Next").clicked() {
                            queue_idx = Some(idx);
                            ui.close_menu();
                        }
                        if ui.button("✖  Remove").clicked() {
                            remove_idx = Some(idx);
                            ui.close_menu();
                        }
                        #[cfg(target_os = "windows")]
                        if ui.button("📂  Reveal in Explorer").clicked() {
                            ui.close_menu();
                            let path = track.path.clone();
                            std::process::Command::new("explorer")
                                .args(["/select,", &path])
                                .spawn()
                                .ok();
                        }
                    });
                }

                if let Some(idx) = play_idx {
                    self.play_track(idx);
                }
                if let Some(idx) = queue_idx {
                    let path = self.playlist.tracks[idx].path.clone();
                    self.playlist.queue_next(&path);
                    self.set_status(&format!(
                        "Queued: {}",
                        Path::new(&path)
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                    ));
                }
                if let Some(idx) = remove_idx {
                    let was_current = self.playlist.current_index == Some(idx);
                    self.playlist.remove(idx);
                    if was_current {
                        self.stop();
                    }
                }
            });
    }

    fn draw_seek_bar(&mut self, ui: &mut egui::Ui) {
        let pos_ms = self.audio.position().as_millis() as u64;
        let dur_ms = self.audio.duration().as_millis() as u64;

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(Self::format_time(if self.seeking { self.seek_pos_ms } else { pos_ms }))
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );

            let slider_val = if self.seeking {
                self.seek_pos_ms as f64
            } else {
                pos_ms as f64
            };

            let mut val = slider_val;
            let resp = ui.add(
                egui::Slider::new(&mut val, 0.0..=(dur_ms.max(1) as f64))
                    .show_value(false)
                    .trailing_fill(true),
            );

            if resp.dragged() {
                self.seeking = true;
                self.seek_pos_ms = val as u64;
            }
            if resp.drag_stopped() {
                self.seeking = false;
                self.audio.seek(Duration::from_millis(val as u64));
            }

            ui.label(
                egui::RichText::new(Self::format_time(dur_ms))
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
        });
    }

    fn draw_transport_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // Add Files button
            let add_btn = egui::Button::new(
                egui::RichText::new("+ Add Files").color(BG_DARK).strong(),
            )
            .fill(ACCENT)
            .corner_radius(12.0);
            if ui.add(add_btn).clicked() {
                self.add_files_dialog();
            }

            let folder_btn = egui::Button::new(
                egui::RichText::new("+ Folder").color(BG_DARK).strong(),
            )
            .fill(ACCENT)
            .corner_radius(12.0);
            if ui.add(folder_btn).clicked() {
                self.add_folder_dialog();
            }

            ui.add_space(ui.available_width() * 0.05);

            // Shuffle
            let shuffle_text = if self.playlist.shuffle_enabled {
                egui::RichText::new("Shuffle").color(ACCENT).strong()
            } else {
                egui::RichText::new("Shuffle").color(TEXT_SECONDARY)
            };
            if ui.button(shuffle_text).clicked() {
                self.playlist.toggle_shuffle();
                self.set_status(if self.playlist.shuffle_enabled {
                    "Shuffle On"
                } else {
                    "Shuffle Off"
                });
            }

            // Prev
            if ui.button("⏮").clicked() {
                self.prev_track();
            }

            // Play/Pause (large green button)
            let play_text = if self.audio.is_playing() { "⏸" } else { "▶" };
            let play_btn = egui::Button::new(
                egui::RichText::new(play_text).size(24.0).color(BG_DARK),
            )
            .fill(ACCENT)
            .min_size(egui::vec2(56.0, 56.0))
            .corner_radius(28.0);
            if ui.add(play_btn).clicked() {
                self.toggle_play();
            }

            // Stop
            if ui.button("⏹").clicked() {
                self.stop();
            }

            // Next
            if ui.button("⏭").clicked() {
                self.next_track();
            }

            // Repeat
            let repeat_text = egui::RichText::new(self.playlist.repeat_mode.label())
                .color(if self.playlist.repeat_mode != RepeatMode::Off {
                    ACCENT
                } else {
                    TEXT_SECONDARY
                });
            if ui.button(repeat_text).clicked() {
                self.playlist.cycle_repeat();
                self.set_status(self.playlist.repeat_mode.label());
            }

            ui.add_space(ui.available_width() * 0.05);

            // Lyrics
            let lyrics_text = if self.show_lyrics {
                egui::RichText::new("Lyrics").color(ACCENT)
            } else {
                egui::RichText::new("Lyrics").color(TEXT_SECONDARY)
            };
            if ui.button(lyrics_text).clicked() {
                self.show_lyrics = !self.show_lyrics;
            }

            // Vis style
            if ui.button(egui::RichText::new("Vis").color(TEXT_SECONDARY)).clicked() {
                self.vis_style = self.vis_style.cycle();
                self.set_status(&format!("Visualizer: {}", self.vis_style.label()));
            }

            // Mini
            let mini_text = if self.mini_mode {
                egui::RichText::new("Full").color(ACCENT)
            } else {
                egui::RichText::new("Mini").color(TEXT_SECONDARY)
            };
            if ui.button(mini_text).clicked() {
                self.mini_mode = !self.mini_mode;
            }
        });
    }

    fn draw_secondary_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // A-B controls
            if ui.button("A").clicked() {
                let pos = self.audio.position().as_millis() as u64;
                self.ab_a_ms = Some(pos);
                if let Some(b) = self.ab_b_ms {
                    if b <= pos {
                        self.ab_b_ms = None;
                    }
                }
                self.set_status(&format!("A set: {}", Self::format_time(pos)));
            }
            if ui.button("B").clicked() {
                let pos = self.audio.position().as_millis() as u64;
                if let Some(a) = self.ab_a_ms {
                    if pos > a {
                        self.ab_b_ms = Some(pos);
                        self.set_status(&format!("B set: {}", Self::format_time(pos)));
                    } else {
                        self.set_status("B must be after A");
                    }
                } else {
                    self.set_status("Set A first");
                }
            }
            if ui.button("A-B").clicked() {
                self.ab_a_ms = None;
                self.ab_b_ms = None;
                self.set_status("A-B loop cleared");
            }

            ui.add_space(8.0);

            // Sleep
            if ui.button("Sleep").clicked() {
                if self.sleep_end.is_some() {
                    self.sleep_end = None;
                    self.set_status("Sleep timer cancelled");
                } else {
                    self.sleep_end = Some(Instant::now() + Duration::from_secs(30 * 60));
                    self.set_status("Sleep timer: 30 minutes");
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Volume
                let mut vol = self.audio.volume();
                ui.add(egui::Slider::new(&mut vol, 0.0..=1.0).show_value(false).text("🔊"));
                if vol != self.audio.volume() {
                    self.audio.set_volume(vol);
                }

                ui.add_space(12.0);

                // Speed
                let mut speed = self.audio.speed();
                let speed_text = format!("{speed:.2}x");
                ui.label(egui::RichText::new(&speed_text).size(12.0).color(TEXT_SECONDARY));
                ui.add(egui::Slider::new(&mut speed, 0.5..=2.0).show_value(false).text("Speed"));
                if (speed - self.audio.speed()).abs() > 0.01 {
                    self.audio.set_speed(speed);
                }
            });
        });
    }

    fn draw_eq_panel(&mut self, ui: &mut egui::Ui) {
        let panel_frame = egui::Frame::NONE
            .fill(egui::Color32::from_rgba_premultiplied(8, 12, 20, 200))
            .corner_radius(12.0)
            .stroke(egui::Stroke::new(
                1.0,
                egui::Color32::from_rgba_unmultiplied(0, 150, 220, 40),
            ))
            .inner_margin(12.0);

        panel_frame.show(ui, |ui| {
            // ── Header row: title + enable toggle ──
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("EQUALIZER & FX")
                        .size(14.0)
                        .strong()
                        .color(ACCENT),
                );

                ui.add_space(12.0);

                // Enable toggle
                let toggle_text = if self.eq_enabled { "ON" } else { "OFF" };
                let toggle_color = if self.eq_enabled { ACCENT } else { TEXT_DIM };
                let btn = egui::Button::new(
                    egui::RichText::new(toggle_text).size(12.0).strong().color(
                        if self.eq_enabled { BG_DARK } else { TEXT_SECONDARY },
                    ),
                )
                .fill(toggle_color)
                .corner_radius(8.0);
                if ui.add(btn).clicked() {
                    self.eq_enabled = !self.eq_enabled;
                    if let Ok(mut eq) = self.audio.eq_processor().lock() {
                        eq.enabled = self.eq_enabled;
                    }
                }
            });

            ui.add_space(4.0);

            // ── Preset row (wraps to two lines if needed) ──
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(
                    egui::RichText::new("Preset:").size(11.0).color(TEXT_SECONDARY),
                );

                for preset in PRESETS {
                    let is_active = self.eq_preset_name == preset.name;
                    let text_color = if is_active { BG_DARK } else { TEXT_SECONDARY };
                    let fill = if is_active {
                        ACCENT
                    } else {
                        egui::Color32::from_rgba_unmultiplied(40, 50, 70, 180)
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(preset.label).size(10.0).color(text_color),
                    )
                    .fill(fill)
                    .corner_radius(6.0);

                    if ui.add(btn).clicked() {
                        self.eq_preset_name = preset.name.to_string();
                        self.eq_bands = preset.gains;
                        if let Ok(mut eq) = self.audio.eq_processor().lock() {
                            eq.gains_db = preset.gains;
                            eq.update_filters();
                        }
                    }
                }
            });

            ui.add_space(6.0);

            // ── 10-Band Graphical EQ ──
            // Use full available width so bands stretch edge to edge
            let full_width = ui.available_width();
            let band_width = (full_width - 20.0) / EQ_BAND_COUNT as f32;
            let eq_height = 140.0;

            // Draw the band area
            let (eq_rect, _) = ui.allocate_exact_size(
                egui::vec2(full_width, eq_height + 24.0),
                egui::Sense::hover(),
            );

            let painter = ui.painter_at(eq_rect);

            // Background gradient
            painter.rect_filled(
                eq_rect,
                8.0,
                egui::Color32::from_rgba_premultiplied(4, 8, 16, 180),
            );

            // Draw zero line
            let zero_y = eq_rect.top() + eq_height * 0.5;
            painter.line_segment(
                [
                    egui::pos2(eq_rect.left() + 10.0, zero_y),
                    egui::pos2(eq_rect.right() - 10.0, zero_y),
                ],
                egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(100, 120, 150, 60)),
            );

            // Draw +12 and -12 reference lines
            let top_ref_y = eq_rect.top() + 8.0;
            let bot_ref_y = eq_rect.top() + eq_height - 8.0;
            painter.text(
                egui::pos2(eq_rect.left() + 2.0, top_ref_y),
                egui::Align2::LEFT_TOP,
                "+12",
                egui::FontId::proportional(9.0),
                TEXT_DIM,
            );
            painter.text(
                egui::pos2(eq_rect.left() + 2.0, bot_ref_y),
                egui::Align2::LEFT_BOTTOM,
                "-12",
                egui::FontId::proportional(9.0),
                TEXT_DIM,
            );

            // Draw dashed grid lines at +6 and -6
            let plus6_y = zero_y - eq_height * 0.25;
            let minus6_y = zero_y + eq_height * 0.25;
            for &y in &[plus6_y, minus6_y] {
                painter.line_segment(
                    [
                        egui::pos2(eq_rect.left() + 10.0, y),
                        egui::pos2(eq_rect.right() - 10.0, y),
                    ],
                    egui::Stroke::new(
                        0.5,
                        egui::Color32::from_rgba_unmultiplied(60, 70, 90, 40),
                    ),
                );
            }

            // Now overlay interactive band controls using child UI
            // We need to use a separate response for each band
            let mut eq_changed = false;
            let bands_copy = self.eq_bands;

            for i in 0..EQ_BAND_COUNT {
                let band_x = eq_rect.left() + 10.0 + i as f32 * band_width + band_width * 0.5;
                let gain = bands_copy[i];

                // Map gain (-12..+12) to Y position
                let frac = (gain + 12.0) / 24.0; // 0 = -12dB, 1 = +12dB
                let knob_y = eq_rect.top() + eq_height * (1.0 - frac);

                // Color based on band position (cyan -> purple gradient)
                let ratio = i as f32 / (EQ_BAND_COUNT - 1) as f32;
                let hue = 0.5 + ratio * 0.2;
                let bar_color = hsv_to_rgb(hue, 0.8, 0.7);
                let bar_color_dim = hsv_to_rgb(hue, 0.5, 0.3);

                // Draw bar from zero line to knob
                let bar_top = knob_y.min(zero_y);
                let bar_bot = knob_y.max(zero_y);
                painter.rect_filled(
                    egui::Rect::from_min_max(
                        egui::pos2(band_x - band_width * 0.2, bar_top),
                        egui::pos2(band_x + band_width * 0.2, bar_bot),
                    ),
                    3.0,
                    bar_color_dim,
                );

                // Draw knob
                painter.circle_filled(egui::pos2(band_x, knob_y), 6.0, bar_color);
                painter.circle_stroke(
                    egui::pos2(band_x, knob_y),
                    6.0,
                    egui::Stroke::new(1.5, egui::Color32::WHITE),
                );

                // Glow behind knob
                painter.circle_filled(
                    egui::pos2(band_x, knob_y),
                    12.0,
                    egui::Color32::from_rgba_unmultiplied(
                        bar_color.r(),
                        bar_color.g(),
                        bar_color.b(),
                        30,
                    ),
                );

                // Label below
                painter.text(
                    egui::pos2(band_x, eq_rect.top() + eq_height + 4.0),
                    egui::Align2::CENTER_TOP,
                    EQ_LABELS[i],
                    egui::FontId::proportional(10.0),
                    TEXT_SECONDARY,
                );

                // dB value above knob (only if non-zero)
                if gain.abs() > 0.5 {
                    painter.text(
                        egui::pos2(band_x, knob_y - 12.0),
                        egui::Align2::CENTER_BOTTOM,
                        format!("{:+.0}", gain),
                        egui::FontId::proportional(9.0),
                        bar_color,
                    );
                }
            }

            // Handle drag interactions on the EQ area
            let eq_response = ui.interact(eq_rect, egui::Id::new("eq_bands_interact"), egui::Sense::click_and_drag());
            if eq_response.dragged() || eq_response.clicked() {
                if let Some(pos) = eq_response.interact_pointer_pos() {
                    // Find which band
                    let rel_x = pos.x - eq_rect.left() - 10.0;
                    let band_idx = ((rel_x / band_width) as usize).min(EQ_BAND_COUNT - 1);
                    // Map Y to gain
                    let rel_y = (pos.y - eq_rect.top()).clamp(0.0, eq_height);
                    let frac = 1.0 - rel_y / eq_height;
                    let gain = frac * 24.0 - 12.0;
                    self.eq_bands[band_idx] = gain.clamp(-12.0, 12.0);
                    self.eq_preset_name = "custom".into();
                    eq_changed = true;
                }
            }

            // Double-click to reset band to 0
            if eq_response.double_clicked() {
                if let Some(pos) = eq_response.interact_pointer_pos() {
                    let rel_x = pos.x - eq_rect.left() - 10.0;
                    let band_idx = ((rel_x / band_width) as usize).min(EQ_BAND_COUNT - 1);
                    self.eq_bands[band_idx] = 0.0;
                    eq_changed = true;
                }
            }

            if eq_changed {
                if let Ok(mut eq) = self.audio.eq_processor().lock() {
                    eq.gains_db = self.eq_bands;
                    eq.update_filters();
                }
            }

            ui.add_space(8.0);

            // ── Effects Row ──
            ui.horizontal(|ui| {
                // Reset button
                let reset_btn = egui::Button::new(
                    egui::RichText::new("Reset All").size(11.0).color(TEXT_SECONDARY),
                )
                .fill(egui::Color32::from_rgba_unmultiplied(40, 30, 30, 180))
                .corner_radius(6.0);
                if ui.add(reset_btn).clicked() {
                    self.eq_bands = [0.0; EQ_BAND_COUNT];
                    self.eq_preset_name = "flat".into();
                    self.reverb_mix = 0.0;
                    self.bass_boost = 0.0;
                    self.stereo_width = 1.0;
                    if let Ok(mut eq) = self.audio.eq_processor().lock() {
                        eq.gains_db = [0.0; EQ_BAND_COUNT];
                        eq.reverb_mix = 0.0;
                        eq.bass_boost_amount = 0.0;
                        eq.stereo_width = 1.0;
                        eq.update_filters();
                    }
                }

                ui.add_space(20.0);

                // Bass Boost
                ui.label(egui::RichText::new("Bass+").size(11.0).color(TEXT_SECONDARY));
                let mut bb = self.bass_boost;
                ui.add(
                    egui::Slider::new(&mut bb, 0.0..=1.0)
                        .show_value(false)
                        .text("")
                );
                if bb != self.bass_boost {
                    self.bass_boost = bb;
                    if let Ok(mut eq) = self.audio.eq_processor().lock() {
                        eq.bass_boost_amount = bb;
                        eq.update_filters();
                    }
                }

                ui.add_space(12.0);

                // Reverb
                ui.label(egui::RichText::new("Reverb").size(11.0).color(TEXT_SECONDARY));
                let mut rv = self.reverb_mix;
                ui.add(
                    egui::Slider::new(&mut rv, 0.0..=1.0)
                        .show_value(false)
                        .text("")
                );
                if rv != self.reverb_mix {
                    self.reverb_mix = rv;
                    if let Ok(mut eq) = self.audio.eq_processor().lock() {
                        eq.reverb_mix = rv;
                    }
                }

                ui.add_space(12.0);

                // Stereo Width
                ui.label(egui::RichText::new("Width").size(11.0).color(TEXT_SECONDARY));
                let mut sw = self.stereo_width;
                ui.add(
                    egui::Slider::new(&mut sw, 0.0..=2.0)
                        .show_value(false)
                        .text("")
                );
                if sw != self.stereo_width {
                    self.stereo_width = sw;
                    if let Ok(mut eq) = self.audio.eq_processor().lock() {
                        eq.stereo_width = sw;
                    }
                }
            });
        });
    }
}

// ───────────────────── Helpers ─────────────────────
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> egui::Color32 {
    let h = ((h % 1.0) + 1.0) % 1.0;
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 1.0 / 6.0 {
        (c, x, 0.0)
    } else if h < 2.0 / 6.0 {
        (x, c, 0.0)
    } else if h < 3.0 / 6.0 {
        (0.0, c, x)
    } else if h < 4.0 / 6.0 {
        (0.0, x, c)
    } else if h < 5.0 / 6.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    egui::Color32::from_rgb(
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

fn find_mp4_in_dirs(dirs: &[&Path]) -> Option<String> {
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    if ext.to_string_lossy().to_lowercase() == "mp4" {
                        return Some(path.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    None
}
