# Kraken Player — User Guide

<p align="center">
  <img src="kraken_player.png" alt="Kraken Player" width="150"/>
</p>

## Table of Contents
1. [Getting Started](#getting-started)
2. [Adding Music](#adding-music)
3. [Playback Controls](#playback-controls)
4. [Equalizer & Effects](#equalizer--effects)
5. [Playlists](#playlists)
6. [Visualizations](#visualizations)
7. [Tools & Extras](#tools--extras)
8. [Keyboard Shortcuts](#keyboard-shortcuts)
9. [File Associations](#file-associations)
10. [Settings & Session](#settings--session)
11. [Troubleshooting](#troubleshooting)

---

## Getting Started

### Installation
1. Run **KrakenPlayerSetup.exe**
2. Choose your install location
3. Select which audio file types to associate with Kraken Player (`.mp3`, `.wav`, `.flac` are selected by default)
4. Check **"Open Windows Settings to set Kraken Player as default"** to make it your system default player
5. Click Install

### First Launch
When you first open Kraken Player, you'll see the main window with:
- **Menu bar** at the top (File, Playback, Tools, View)
- **Now Playing** area with album art and track info
- **Transport controls** (previous, play/pause, next, shuffle, repeat)
- **Volume and speed sliders**
- **Playlist** on the right side
- **Equalizer** at the bottom (toggle with `E` key)
- **Status bar** at the very bottom

![Kraken Player](screenshot/Kraken%20mp3%20player.png)

---

## Adding Music

### Drag & Drop
The easiest way — just drag audio files or entire folders onto the Kraken Player window.

### File Menu
- **Add Files (Ctrl+O)** — Open a file picker to select individual audio files
- **Add Folder** — Select a folder to add all audio files within it

### Double-Click from Explorer
If you associated file types during installation, double-clicking any `.mp3`, `.wav`, `.flac` (etc.) file in Windows Explorer will open it directly in Kraken Player and start playing immediately.

### Supported Formats
| Format | Extension |
|--------|-----------|
| MPEG Audio Layer 3 | `.mp3` |
| Waveform Audio | `.wav` |
| Free Lossless Audio | `.flac` |
| Ogg Vorbis | `.ogg` |
| MPEG-4 Audio | `.m4a` |
| Advanced Audio Coding | `.aac` |
| Audio Interchange | `.aiff` |
| Windows Media Audio | `.wma` |
| Opus | `.opus` |

---

## Playback Controls

### Transport Bar
The transport bar is located below the album art / visualization area:

- **⏮ Previous** — Go to the previous track
- **⏯ Play/Pause** — Start or pause playback (also `Space`)
- **⏭ Next** — Skip to the next track
- **🔀 Shuffle** — Randomize play order (also `S`)
- **🔁 Repeat** — Cycle through Off → All → One (also `R`)

### Seek Bar
Click or drag anywhere on the progress bar to jump to that position in the track.

### Volume
The volume slider is on the right side of the transport. Press `M` to mute/unmute. Use `+`/`-` keys to adjust.

### Speed Control
Adjust playback speed from **0.5x** to **2.0x** using the speed slider. Great for podcasts, audiobooks, or practicing music.

### Crossfade
Enable crossfade from the **Playback** menu. When on, tracks will smoothly fade into each other over 3 seconds.

### Resume Playback
Enable from **Playback → Resume Playback**. When enabled, Kraken Player remembers where you stopped and resumes from that position next time.

---

## Equalizer & Effects

Press **E** or go to **View → Equalizer & FX** to open the equalizer panel.

### 10-Band Graphical EQ
The EQ has 10 frequency bands:

| Band | Frequency |
|------|-----------|
| 1 | 31 Hz |
| 2 | 62 Hz |
| 3 | 125 Hz |
| 4 | 250 Hz |
| 5 | 500 Hz |
| 6 | 1 kHz |
| 7 | 2 kHz |
| 8 | 4 kHz |
| 9 | 8 kHz |
| 10 | 16 kHz |

**How to use:**
- **Click and drag** a band up or down to boost or cut that frequency (±12 dB range)
- **Double-click** a band to reset it to 0 dB
- Click the **ON/OFF** button to toggle the EQ
- Click **Reset All** to flatten all bands

### Presets
Choose from 12 built-in presets:

| Preset | Best For |
|--------|----------|
| **Flat** | No EQ modification |
| **Bass Boost** | Extra low-end punch |
| **Treble Boost** | Brighter, crisper highs |
| **V-Shape** | Boosted bass and treble, scooped mids |
| **Vocal** | Vocal clarity and presence |
| **Rock** | Guitar-forward rock and metal |
| **Electronic** | EDM, synth, and bass music |
| **Jazz** | Warm mids, smooth highs |
| **Classical** | Natural, balanced orchestral sound |
| **Hip Hop** | Deep bass, punchy mids |
| **Loudness** | Overall volume boost |
| **Night Mode** | Reduced bass, softer for quiet listening |

### Effects

- **Bass+** — Extra bass boost beyond the EQ (slider)
- **Reverb** — Adds a reverb/echo tail to the audio (slider)
- **Width** — Adjust stereo width from mono (0.0) to extra wide (2.0), with 1.0 being normal

---

## Playlists

### Managing Tracks
- **Right-click** any track for options (play, remove, show in folder)
- **Search** your playlist with **Ctrl+F**
- Tracks display artist, title, and duration from metadata tags

### Saving & Loading
- **File → Save Playlist (M3U)** — Export your current playlist
- **File → Open Playlist (M3U)** — Import an M3U or M3U8 playlist file
- **File → Clear Playlist** — Remove all tracks

### Automatic Session Save
Your playlist, current track position, volume, EQ settings, and all preferences are automatically saved when you close the app and restored on next launch.

---

## Visualizations

Kraken Player includes several real-time visualization modes driven by FFT analysis of the playing audio.

### Spectrum Styles
- **Bars** — Classic frequency bar display
- **Wave** — Flowing waveform
- **Circle** — Circular frequency display

### Video Backgrounds
If an MP4 video file is present in the application directory, it will loop as an animated background behind the visualizations. Toggle from **View → Video Background**.

### Particle Effects
Floating animated particles react to the music. Toggle from **View → Particle Effects**.

---

## Tools & Extras

### Sleep Timer
**Tools → Sleep Timer** sets a 30-minute countdown. When it reaches zero, playback stops. Click again to cancel.

### A-B Loop
Loop a specific section of a track for practice or repeated listening:
1. **Tools → Set A** — Mark the start point
2. **Tools → Set B** — Mark the end point
3. Playback will loop between A and B
4. **Tools → Clear A-B Loop** to stop looping

### Mini Mode
**View → Mini Mode** switches to a compact view showing just the essentials.

### Always on Top
Keep Kraken Player above other windows (available in the View menu).

### Lyrics
**View → Lyrics Panel** opens a side panel. If a `.lrc` file with the same name as the audio file exists in the same folder, synchronized lyrics will display and auto-scroll with playback.

### Recently Played
**View → Recently Played** shows your playback history.

---

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Space` | Play / Pause |
| `Escape` | Stop |
| `S` | Toggle Shuffle |
| `R` | Cycle Repeat (Off → All → One) |
| `M` | Mute / Unmute |
| `E` | Toggle Equalizer Panel |
| `+` / `=` | Volume Up |
| `-` | Volume Down |
| `Ctrl+O` | Open Files |
| `Ctrl+F` | Search Playlist |

---

## File Associations

During installation, you can select which audio formats Kraken Player should handle. When you double-click an associated file type in Windows Explorer, it will open and play immediately in Kraken Player.

### Changing Default App After Install
1. Open **Windows Settings → Apps → Default Apps**
2. Search for "Kraken Player"
3. Click on it and set it as default for your desired file types

---

## Settings & Session

Kraken Player automatically saves all your settings to `%APPDATA%\KrakenPlayer\session.json`, including:

- Current playlist and track position
- Volume and speed settings
- Shuffle and repeat modes
- EQ bands, preset, and effects
- Window state and panel visibility
- Playback history and play counts
- Resume positions for each track

All settings persist across sessions automatically — there's no manual save needed.

---

## Troubleshooting

### No sound
- Check that the correct audio output device is selected in Windows
- Make sure the volume slider isn't at zero and the track isn't muted (press `M`)
- Try a different audio file to rule out format issues

### File won't open from Explorer
- Make sure you associated that file type during installation
- Go to Windows Settings → Default Apps and set Kraken Player for that extension

### EQ not working
- Make sure the EQ is toggled **ON** (the ON/OFF button at the top of the EQ panel)
- Check that you're not on the "Flat" preset with all bands at 0

### Video background not showing
- Place an `.mp4` file in the same folder as `kraken_player.exe`
- Make sure **View → Video Background** is checked
- The video must be H.264 encoded

---

<p align="center">🦑 Enjoy your music with Kraken Player!</p>
