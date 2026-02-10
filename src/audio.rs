use crate::eq::SharedEqProcessor;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use rustfft::{num_complex::Complex, FftPlanner};
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ───────────────────── Shared spectrum data ─────────────────────
pub const NUM_BARS: usize = 64;
const FFT_SIZE: usize = 2048;
const RING_BUF_SIZE: usize = 8192;

#[derive(Clone)]
pub struct SpectrumData {
    pub bars: [f32; NUM_BARS],
}

impl Default for SpectrumData {
    fn default() -> Self {
        Self { bars: [0.0; NUM_BARS] }
    }
}

// ───────────────────── PCM Ring Buffer ─────────────────────
/// A lock-free(ish) ring buffer for capturing PCM samples from the audio thread.
/// The audio thread writes samples; the UI thread reads them for FFT.
pub struct PcmRingBuffer {
    buffer: Vec<f32>,
    write_pos: usize,
    sample_rate: u32,
    channels: u16,
}

impl PcmRingBuffer {
    fn new() -> Self {
        Self {
            buffer: vec![0.0; RING_BUF_SIZE],
            write_pos: 0,
            sample_rate: 44100,
            channels: 2,
        }
    }

    fn push(&mut self, sample: f32) {
        self.buffer[self.write_pos] = sample;
        self.write_pos = (self.write_pos + 1) % RING_BUF_SIZE;
    }

    /// Read the most recent `count` samples (mono-mixed)
    fn read_recent(&self, count: usize) -> Vec<f32> {
        let count = count.min(RING_BUF_SIZE);
        let mut result = Vec::with_capacity(count);
        let ch = self.channels.max(1) as usize;

        // We need count * channels raw samples to get count mono samples
        let raw_needed = count * ch;
        let start = if self.write_pos >= raw_needed {
            self.write_pos - raw_needed
        } else {
            RING_BUF_SIZE + self.write_pos - raw_needed
        };

        for i in 0..count {
            let raw_idx = (start + i * ch) % RING_BUF_SIZE;
            if ch == 1 {
                result.push(self.buffer[raw_idx]);
            } else {
                // Average channels for mono
                let mut sum = 0.0f32;
                for c in 0..ch {
                    sum += self.buffer[(raw_idx + c) % RING_BUF_SIZE];
                }
                result.push(sum / ch as f32);
            }
        }
        result
    }
}

// ───────────────────── Sample Tap Source ─────────────────────
/// Wraps any rodio Source, capturing samples into a shared ring buffer
/// AND processing them through the EQ processor for real-time effects.
struct SampleTap<S: Source<Item = f32>> {
    inner: S,
    ring: Arc<Mutex<PcmRingBuffer>>,
    eq: SharedEqProcessor,
    initialized: bool,
    channels: u16,
    sample_index: usize,
}

impl<S: Source<Item = f32>> SampleTap<S> {
    fn new(source: S, ring: Arc<Mutex<PcmRingBuffer>>, eq: SharedEqProcessor) -> Self {
        let channels = source.channels();
        Self {
            inner: source,
            ring,
            eq,
            initialized: false,
            channels,
            sample_index: 0,
        }
    }
}

impl<S: Source<Item = f32>> Iterator for SampleTap<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = self.inner.next()?;

        // Update ring buffer metadata and EQ sample rate on first sample
        if !self.initialized {
            let sr = self.inner.sample_rate();
            let ch = self.inner.channels();
            self.channels = ch;
            if let Ok(mut ring) = self.ring.try_lock() {
                ring.sample_rate = sr;
                ring.channels = ch;
            }
            if let Ok(mut eq) = self.eq.try_lock() {
                eq.set_sample_rate(sr as f32);
            }
            self.initialized = true;
        }

        // Determine which channel this sample belongs to (L=0, R=1)
        let channel = (self.sample_index % self.channels.max(1) as usize).min(1);
        self.sample_index += 1;

        // Process through EQ (try_lock to avoid blocking)
        let processed = if let Ok(mut eq) = self.eq.try_lock() {
            eq.process_sample(sample, channel)
        } else {
            sample
        };

        // Write processed sample to ring buffer for visualization
        if let Ok(mut ring) = self.ring.try_lock() {
            ring.push(processed);
        }
        Some(processed)
    }
}

impl<S: Source<Item = f32>> Source for SampleTap<S> {
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        self.inner.try_seek(pos)
    }
}

// ───────────────────── Audio Engine ─────────────────────
#[allow(dead_code)]
pub struct AudioEngine {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Arc<Mutex<Option<Sink>>>,
    /// Position tracking
    play_start: Arc<Mutex<Option<Instant>>>,
    accumulated: Arc<Mutex<Duration>>,
    duration: Arc<Mutex<Duration>>,
    /// Spectrum data shared with UI
    spectrum: Arc<Mutex<SpectrumData>>,
    /// FFT planner (reusable)
    fft_planner: FftPlanner<f32>,
    /// Shared ring buffer for real PCM sample capture
    pcm_ring: Arc<Mutex<PcmRingBuffer>>,
    /// Shared EQ processor (accessed by audio thread and UI)
    eq_processor: SharedEqProcessor,
    /// Hann window (precomputed)
    hann_window: Vec<f32>,
    /// Previous bars for smoothing
    prev_bars: [f32; NUM_BARS],
    /// Volume (0.0 - 1.0)
    volume: f32,
    speed: f32,
    is_playing: bool,
    is_paused: bool,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(e) => {
                eprintln!("Audio output error: {e}");
                (None, None)
            }
        };

        // Precompute Hann window for FFT
        let hann_window: Vec<f32> = (0..FFT_SIZE)
            .map(|i| {
                let t = std::f32::consts::PI * 2.0 * i as f32 / (FFT_SIZE - 1) as f32;
                0.5 * (1.0 - t.cos())
            })
            .collect();

        Self {
            _stream: stream,
            stream_handle,
            sink: Arc::new(Mutex::new(None)),
            play_start: Arc::new(Mutex::new(None)),
            accumulated: Arc::new(Mutex::new(Duration::ZERO)),
            duration: Arc::new(Mutex::new(Duration::ZERO)),
            spectrum: Arc::new(Mutex::new(SpectrumData::default())),
            fft_planner: FftPlanner::new(),
            pcm_ring: Arc::new(Mutex::new(PcmRingBuffer::new())),
            eq_processor: crate::eq::new_shared_eq(),
            hann_window,
            prev_bars: [0.0; NUM_BARS],
            volume: 0.5,
            speed: 1.0,
            is_playing: false,
            is_paused: false,
        }
    }

    pub fn load(&mut self, path: &str) -> bool {
        let handle = match &self.stream_handle {
            Some(h) => h,
            None => return false,
        };

        let file = match File::open(path) {
            Ok(f) => f,
            Err(_) => return false,
        };
        let reader = BufReader::new(file);

        // Get duration from metadata first
        let dur = {
            let file2 = match File::open(path) {
                Ok(f) => f,
                Err(_) => return false,
            };
            let reader2 = BufReader::new(file2);
            match Decoder::new(reader2) {
                Ok(src) => src.total_duration().unwrap_or(Duration::ZERO),
                Err(_) => Duration::ZERO,
            }
        };

        let source = match Decoder::new(reader) {
            Ok(s) => s,
            Err(_) => return false,
        };

        // Stop old
        {
            let mut sink_guard = self.sink.lock().unwrap();
            if let Some(old) = sink_guard.take() {
                old.stop();
            }
        }

        // Reset EQ filter state for new track
        if let Ok(mut eq) = self.eq_processor.lock() {
            eq.reset_state();
        }

        // Wrap the source with our SampleTap to capture PCM for FFT + apply EQ
        let tapped = SampleTap::new(
            source.convert_samples::<f32>(),
            self.pcm_ring.clone(),
            self.eq_processor.clone(),
        );

        match Sink::try_new(handle) {
            Ok(new_sink) => {
                new_sink.set_volume(self.volume);
                new_sink.set_speed(self.speed);
                new_sink.append(tapped);
                {
                    let mut s = self.sink.lock().unwrap();
                    *s = Some(new_sink);
                }
                {
                    let mut d = self.duration.lock().unwrap();
                    *d = dur;
                }
                {
                    let mut ps = self.play_start.lock().unwrap();
                    *ps = Some(Instant::now());
                }
                {
                    let mut acc = self.accumulated.lock().unwrap();
                    *acc = Duration::ZERO;
                }
                self.is_playing = true;
                self.is_paused = false;
                true
            }
            Err(_) => false,
        }
    }

    pub fn play(&mut self) {
        let guard = self.sink.lock().unwrap();
        if let Some(sink) = guard.as_ref() {
            sink.play();
            drop(guard);
            let mut ps = self.play_start.lock().unwrap();
            *ps = Some(Instant::now());
            self.is_playing = true;
            self.is_paused = false;
        }
    }

    pub fn pause(&mut self) {
        let guard = self.sink.lock().unwrap();
        let has_sink = guard.is_some();
        drop(guard);
        if has_sink {
            // Accumulate time before pausing
            {
                let ps = self.play_start.lock().unwrap();
                if let Some(start) = *ps {
                    let mut acc = self.accumulated.lock().unwrap();
                    *acc += start.elapsed().mul_f32(self.speed);
                }
            }
            let guard2 = self.sink.lock().unwrap();
            if let Some(sink) = guard2.as_ref() {
                sink.pause();
            }
            let mut ps = self.play_start.lock().unwrap();
            *ps = None;
            self.is_playing = true;
            self.is_paused = true;
        }
    }

    pub fn stop(&mut self) {
        let mut guard = self.sink.lock().unwrap();
        if let Some(sink) = guard.take() {
            sink.stop();
        }
        let mut ps = self.play_start.lock().unwrap();
        *ps = None;
        let mut acc = self.accumulated.lock().unwrap();
        *acc = Duration::ZERO;
        self.is_playing = false;
        self.is_paused = false;
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        let guard = self.sink.lock().unwrap();
        if let Some(sink) = guard.as_ref() {
            sink.set_volume(self.volume);
        }
    }

    pub fn set_speed(&mut self, spd: f32) {
        // Accumulate time at old speed first
        {
            let ps = self.play_start.lock().unwrap();
            if let Some(start) = *ps {
                let mut acc = self.accumulated.lock().unwrap();
                *acc += start.elapsed().mul_f32(self.speed);
            }
        }
        self.speed = spd.clamp(0.5, 2.0);
        let guard = self.sink.lock().unwrap();
        if let Some(sink) = guard.as_ref() {
            sink.set_speed(self.speed);
        }
        // Reset play_start
        {
            let mut ps = self.play_start.lock().unwrap();
            if ps.is_some() {
                *ps = Some(Instant::now());
            }
        }
    }

    pub fn seek(&mut self, position: Duration) {
        let guard = self.sink.lock().unwrap();
        if let Some(sink) = guard.as_ref() {
            let _ = sink.try_seek(position);
            drop(guard);
            let mut acc = self.accumulated.lock().unwrap();
            *acc = position;
            let mut ps = self.play_start.lock().unwrap();
            if ps.is_some() {
                *ps = Some(Instant::now());
            }
        }
    }

    pub fn position(&self) -> Duration {
        let acc = self.accumulated.lock().unwrap();
        let ps = self.play_start.lock().unwrap();
        if let Some(start) = *ps {
            *acc + start.elapsed().mul_f32(self.speed)
        } else {
            *acc
        }
    }

    pub fn duration(&self) -> Duration {
        *self.duration.lock().unwrap()
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing && !self.is_paused
    }

    pub fn is_paused(&self) -> bool {
        self.is_paused
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        let guard = self.sink.lock().unwrap();
        match guard.as_ref() {
            Some(s) => s.empty(),
            None => true,
        }
    }

    pub fn is_finished(&self) -> bool {
        if !self.is_playing {
            return false;
        }
        let guard = self.sink.lock().unwrap();
        match guard.as_ref() {
            Some(s) => s.empty(),
            None => false,
        }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }

    pub fn spectrum(&self) -> Arc<Mutex<SpectrumData>> {
        self.spectrum.clone()
    }

    pub fn eq_processor(&self) -> SharedEqProcessor {
        self.eq_processor.clone()
    }

    /// Run real FFT on captured PCM samples from the ring buffer.
    /// Produces a frequency spectrum that actually reflects the music being played.
    pub fn update_spectrum(&mut self) {
        let mut spec = self.spectrum.lock().unwrap();

        if !self.is_playing || self.is_paused {
            // Decay to zero smoothly
            for (i, bar) in spec.bars.iter_mut().enumerate() {
                *bar *= 0.85;
                self.prev_bars[i] = *bar;
                if *bar < 0.001 {
                    *bar = 0.0;
                }
            }
            return;
        }

        // Read recent PCM samples from ring buffer
        let samples = {
            let ring = self.pcm_ring.lock().unwrap();
            ring.read_recent(FFT_SIZE)
        };

        if samples.len() < FFT_SIZE {
            return;
        }

        // Apply Hann window and build complex input
        let mut fft_input: Vec<Complex<f32>> = samples
            .iter()
            .zip(self.hann_window.iter())
            .map(|(&s, &w)| Complex::new(s * w, 0.0))
            .collect();

        // Run FFT
        let fft = self.fft_planner.plan_fft_forward(FFT_SIZE);
        fft.process(&mut fft_input);

        // Convert to magnitude spectrum (only first half - Nyquist)
        let half = FFT_SIZE / 2;
        let magnitudes: Vec<f32> = fft_input[..half]
            .iter()
            .map(|c| c.norm() / (FFT_SIZE as f32).sqrt())
            .collect();

        // Map frequency bins to our NUM_BARS display bars
        // Use logarithmic frequency mapping for musical relevance:
        // - More bars for bass/mids (where music lives)
        // - Fewer bars for extreme highs
        let sample_rate = {
            let ring = self.pcm_ring.lock().unwrap();
            ring.sample_rate as f32
        };
        let freq_per_bin = sample_rate / FFT_SIZE as f32;

        // Frequency range: ~20 Hz to ~16000 Hz (musical range)
        let min_freq: f32 = 20.0;
        let max_freq: f32 = 16000.0_f32.min(sample_rate / 2.0);
        let log_min = min_freq.ln();
        let log_max = max_freq.ln();

        for i in 0..NUM_BARS {
            // Logarithmic frequency boundaries for this bar
            let t0 = i as f32 / NUM_BARS as f32;
            let t1 = (i + 1) as f32 / NUM_BARS as f32;
            let freq_lo = (log_min + (log_max - log_min) * t0).exp();
            let freq_hi = (log_min + (log_max - log_min) * t1).exp();

            let bin_lo = (freq_lo / freq_per_bin).floor() as usize;
            let bin_hi = (freq_hi / freq_per_bin).ceil() as usize;
            let bin_lo = bin_lo.max(1).min(half - 1);
            let bin_hi = bin_hi.max(bin_lo + 1).min(half);

            // Average the magnitudes in this frequency band
            let mut sum = 0.0f32;
            let mut count = 0;
            for bin in bin_lo..bin_hi {
                sum += magnitudes[bin];
                count += 1;
            }
            let avg = if count > 0 { sum / count as f32 } else { 0.0 };

            // Convert to dB-like scale for visual appeal
            // Scale factor tuned so normal music fills the bars nicely
            let db = 20.0 * (avg * 40.0 + 1e-10).log10();
            let normalized = ((db + 10.0) / 50.0).clamp(0.0, 1.0);

            // Smooth with previous frame (attack fast, decay slower)
            let prev = self.prev_bars[i];
            let smoothed = if normalized > prev {
                // Attack: respond quickly to louder signals
                prev + (normalized - prev) * 0.6
            } else {
                // Decay: fall off more gradually
                prev + (normalized - prev) * 0.25
            };

            spec.bars[i] = smoothed;
            self.prev_bars[i] = smoothed;
        }
    }
}
