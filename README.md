<p align="center">
  <img src="kraken_player.png" alt="Kraken Player" width="200"/>
</p>

<h1 align="center">Kraken Player</h1>

<p align="center">
  <b>A fast, native desktop audio player built in Rust with a 10-band graphical equalizer, real-time FFT visualizations, and video backgrounds.</b>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-2.0.0-cyan" alt="Version"/>
  <img src="https://img.shields.io/badge/platform-Windows-blue" alt="Platform"/>
  <img src="https://img.shields.io/badge/built_with-Rust-orange" alt="Built with Rust"/>
  <img src="https://img.shields.io/badge/license-MIT-green" alt="License"/>
</p>

---

![Kraken Player Screenshot](screenshot/Kraken%20mp3%20player.png)

## Features

### Audio Playback
- Supports **MP3, WAV, FLAC, OGG, M4A, AAC, AIFF, WMA, OPUS**
- Drag & drop files and folders
- M3U/M3U8 playlist import and export
- Crossfade between tracks
- A-B loop for repeating sections
- Playback speed control (0.5x - 2.0x)
- Resume playback from where you left off
- Sleep timer

### 10-Band Graphical Equalizer
- Interactive click-and-drag EQ bands from 31Hz to 16kHz
- **12 built-in presets**: Flat, Bass Boost, Treble Boost, V-Shape, Vocal, Rock, Electronic, Jazz, Classical, Hip Hop, Loudness, Night Mode
- Real-time biquad filter processing
- Bass boost effect
- Reverb mix
- Stereo width control
- Double-click any band to reset it

### Visualizations
- Real-time FFT spectrum analyzer
- Multiple visualization styles (Bars, Wave, Circle)
- Animated particle effects
- Looping MP4 video backgrounds

### Interface
- Dark cyan/neon theme
- Mini mode for compact view
- Lyrics panel with auto-scroll
- Recently played history
- Playlist search with Ctrl+F
- Right-click context menu on tracks
- Always-on-top option
- File associations for all supported audio formats

## Installation

### Installer (Recommended)
Download **KrakenPlayerSetup.exe** from the [Releases](../../releases) page. The installer lets you:
- Choose which audio file types to associate with Kraken Player
- Create a desktop shortcut
- Set Kraken Player as your default audio player

### Build from Source
Requires [Rust](https://rustup.rs/) (stable toolchain).

```bash
git clone https://github.com/krakenunbound/kraken-player.git
cd kraken-player
cargo build --release
```

The binary will be at `target/release/kraken_player.exe`.

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Space` | Play / Pause |
| `Escape` | Stop |
| `S` | Toggle Shuffle |
| `R` | Cycle Repeat Mode (Off → All → One) |
| `M` | Mute / Unmute |
| `E` | Toggle Equalizer Panel |
| `+` / `-` | Volume Up / Down |
| `Ctrl+O` | Open Files |
| `Ctrl+F` | Search Playlist |

## Tech Stack

- **[Rust](https://www.rust-lang.org/)** — Performance and safety
- **[egui / eframe](https://github.com/emilk/egui)** — Immediate-mode GUI
- **[rodio](https://github.com/RustAudio/rodio)** (with Symphonia codecs) — Audio decoding and playback
- **[rustfft](https://github.com/ejmahler/RustFFT)** — Real-time FFT for spectrum visualization
- **Custom biquad filters** — 10-band parametric EQ processing
- **[lofty](https://github.com/Serial-ATA/lofty-rs)** — Audio metadata / tags
- **[openh264](https://github.com/niclas-aspect-ratio/openh264-rs)** — H.264 video decoding for backgrounds

## License

MIT License. See [LICENSE](LICENSE) for details.

---

<p align="center">Built with 🦑 by <a href="https://github.com/krakenunbound">krakenunbound</a></p>
