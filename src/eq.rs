use std::sync::{Arc, Mutex};

// ───────────────────── 10-Band Parametric EQ ─────────────────────
// Center frequencies for a classic 10-band graphic EQ
pub const EQ_BAND_COUNT: usize = 10;
pub const EQ_FREQS: [f32; EQ_BAND_COUNT] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

pub const EQ_LABELS: [&str; EQ_BAND_COUNT] = [
    "31", "62", "125", "250", "500", "1K", "2K", "4K", "8K", "16K",
];

// ───────────────────── Biquad Filter ─────────────────────
/// A second-order IIR (biquad) filter for peaking EQ per band.
#[derive(Clone, Debug)]
pub struct BiquadFilter {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    // State (per channel)
    x1: [f32; 2],
    x2: [f32; 2],
    y1: [f32; 2],
    y2: [f32; 2],
}

impl BiquadFilter {
    /// Create a peaking EQ biquad filter.
    /// `freq` = center frequency in Hz
    /// `gain_db` = gain in dB (-12 to +12)
    /// `q` = quality factor (bandwidth)
    /// `sample_rate` = audio sample rate
    pub fn peaking_eq(freq: f32, gain_db: f32, q: f32, sample_rate: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / sample_rate;
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * w0.cos();
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * w0.cos();
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            x1: [0.0; 2],
            x2: [0.0; 2],
            y1: [0.0; 2],
            y2: [0.0; 2],
        }
    }

    /// Low shelf filter for bass boost effect
    pub fn low_shelf(freq: f32, gain_db: f32, sample_rate: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / sample_rate;
        let alpha = w0.sin() / 2.0 * ((a + 1.0 / a) * (1.0 / 0.707 - 1.0) + 2.0).sqrt();

        let cos_w0 = w0.cos();
        let sqrt_a = a.sqrt();
        let two_sqrt_a_alpha = 2.0 * sqrt_a * alpha;

        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            x1: [0.0; 2],
            x2: [0.0; 2],
            y1: [0.0; 2],
            y2: [0.0; 2],
        }
    }

    /// Process a single sample for a given channel (0 = left, 1 = right)
    pub fn process(&mut self, input: f32, channel: usize) -> f32 {
        let ch = channel.min(1);
        let output = self.b0 * input + self.b1 * self.x1[ch] + self.b2 * self.x2[ch]
            - self.a1 * self.y1[ch]
            - self.a2 * self.y2[ch];
        self.x2[ch] = self.x1[ch];
        self.x1[ch] = input;
        self.y2[ch] = self.y1[ch];
        self.y1[ch] = output;
        output
    }

    pub fn reset(&mut self) {
        self.x1 = [0.0; 2];
        self.x2 = [0.0; 2];
        self.y1 = [0.0; 2];
        self.y2 = [0.0; 2];
    }
}

// ───────────────────── EQ Processor (shared state) ─────────────────────
/// Holds 10 biquad filters (one per EQ band) plus effects.
/// Shared between audio thread and UI via Arc<Mutex<>>.
pub struct EqProcessor {
    pub filters: Vec<BiquadFilter>,
    pub enabled: bool,
    pub gains_db: [f32; EQ_BAND_COUNT],
    pub sample_rate: f32,
    // Effects
    pub bass_boost_filter: BiquadFilter,
    pub bass_boost_amount: f32,
    pub reverb_mix: f32,
    pub stereo_width: f32,
    // Simple reverb delay buffer
    reverb_buf_l: Vec<f32>,
    reverb_buf_r: Vec<f32>,
    reverb_pos: usize,
    // Channel counter for stereo tracking
    pub sample_counter: usize,
}

impl EqProcessor {
    pub fn new() -> Self {
        let sr = 44100.0;
        let mut filters = Vec::with_capacity(EQ_BAND_COUNT);
        for &freq in &EQ_FREQS {
            filters.push(BiquadFilter::peaking_eq(freq, 0.0, 1.4, sr));
        }

        // Reverb buffer: ~80ms delay at 44100 Hz
        let reverb_len = (sr * 0.08) as usize;

        Self {
            filters,
            enabled: false,
            gains_db: [0.0; EQ_BAND_COUNT],
            sample_rate: sr,
            bass_boost_filter: BiquadFilter::low_shelf(100.0, 0.0, sr),
            bass_boost_amount: 0.0,
            reverb_mix: 0.0,
            stereo_width: 1.0,
            reverb_buf_l: vec![0.0; reverb_len],
            reverb_buf_r: vec![0.0; reverb_len],
            reverb_pos: 0,
            sample_counter: 0,
        }
    }

    /// Update filter coefficients when gains change
    pub fn update_filters(&mut self) {
        for (i, &freq) in EQ_FREQS.iter().enumerate() {
            self.filters[i] = BiquadFilter::peaking_eq(freq, self.gains_db[i], 1.4, self.sample_rate);
        }
        // Update bass boost
        let bass_db = self.bass_boost_amount * 12.0; // 0-1 maps to 0-12 dB
        self.bass_boost_filter = BiquadFilter::low_shelf(100.0, bass_db, self.sample_rate);
    }

    /// Set sample rate and rebuild filters
    pub fn set_sample_rate(&mut self, sr: f32) {
        if (sr - self.sample_rate).abs() > 1.0 {
            self.sample_rate = sr;
            let reverb_len = (sr * 0.08) as usize;
            self.reverb_buf_l.resize(reverb_len, 0.0);
            self.reverb_buf_r.resize(reverb_len, 0.0);
            self.update_filters();
        }
    }

    /// Process one sample through all EQ bands + effects
    /// `channel` = 0 for left, 1 for right
    pub fn process_sample(&mut self, input: f32, channel: usize) -> f32 {
        if !self.enabled {
            return input;
        }

        let mut sample = input;

        // Apply 10-band EQ
        for filter in &mut self.filters {
            sample = filter.process(sample, channel);
        }

        // Bass boost
        if self.bass_boost_amount > 0.01 {
            sample = self.bass_boost_filter.process(sample, channel);
        }

        // Stereo width (mid-side processing needs both channels, simplified here)
        // Width > 1 amplifies stereo difference, < 1 narrows to mono
        // We apply a simple gain modification based on channel
        if (self.stereo_width - 1.0).abs() > 0.01 {
            // For stereo width, we'd ideally process L+R together.
            // Simplified: enhance or reduce the channel's contribution
            let width = self.stereo_width;
            if channel == 0 {
                sample *= 0.5 + 0.5 * width;
            } else {
                sample *= 0.5 + 0.5 * width;
            }
        }

        // Simple reverb (comb filter style)
        if self.reverb_mix > 0.01 {
            let buf = if channel == 0 {
                &mut self.reverb_buf_l
            } else {
                &mut self.reverb_buf_r
            };
            let buf_len = buf.len();
            if buf_len > 0 {
                let delayed = buf[self.reverb_pos % buf_len];
                let wet = sample + delayed * 0.5;
                buf[self.reverb_pos % buf_len] = sample + delayed * 0.3;
                sample = sample * (1.0 - self.reverb_mix) + wet * self.reverb_mix;

                // Only advance position on right channel (so both L/R use same pos)
                if channel == 1 {
                    self.reverb_pos = (self.reverb_pos + 1) % buf_len;
                }
            }
        }

        // Soft clip to prevent distortion from boosted EQ
        sample = soft_clip(sample);

        sample
    }

    pub fn reset_state(&mut self) {
        for f in &mut self.filters {
            f.reset();
        }
        self.bass_boost_filter.reset();
        self.reverb_buf_l.fill(0.0);
        self.reverb_buf_r.fill(0.0);
        self.reverb_pos = 0;
        self.sample_counter = 0;
    }
}

/// Soft clipper to prevent harsh distortion
fn soft_clip(x: f32) -> f32 {
    if x > 1.0 {
        1.0 - (-((x - 1.0) * 2.0)).exp() * 0.5
    } else if x < -1.0 {
        -1.0 + (-(((-x) - 1.0) * 2.0)).exp() * 0.5
    } else {
        x
    }
}

// ───────────────────── EQ Presets ─────────────────────
pub struct EqPreset {
    pub name: &'static str,
    pub label: &'static str,
    pub gains: [f32; EQ_BAND_COUNT],
}

pub const PRESETS: &[EqPreset] = &[
    EqPreset {
        name: "flat",
        label: "Flat",
        gains: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    },
    EqPreset {
        name: "bass_boost",
        label: "Bass Boost",
        gains: [8.0, 6.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    },
    EqPreset {
        name: "treble_boost",
        label: "Treble Boost",
        gains: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 6.0, 8.0],
    },
    EqPreset {
        name: "v_shape",
        label: "V-Shape",
        gains: [7.0, 5.0, 2.0, -1.0, -3.0, -3.0, -1.0, 2.0, 5.0, 7.0],
    },
    EqPreset {
        name: "vocal",
        label: "Vocal",
        gains: [-2.0, -1.0, 0.0, 3.0, 5.0, 5.0, 3.0, 0.0, -1.0, -2.0],
    },
    EqPreset {
        name: "rock",
        label: "Rock",
        gains: [5.0, 3.0, 1.0, -1.0, -2.0, 0.0, 2.0, 4.0, 5.0, 6.0],
    },
    EqPreset {
        name: "electronic",
        label: "Electronic",
        gains: [8.0, 6.0, 2.0, 0.0, -2.0, -1.0, 0.0, 3.0, 5.0, 7.0],
    },
    EqPreset {
        name: "jazz",
        label: "Jazz",
        gains: [3.0, 2.0, 0.0, 2.0, 4.0, 4.0, 2.0, 1.0, 2.0, 3.0],
    },
    EqPreset {
        name: "classical",
        label: "Classical",
        gains: [0.0, 0.0, 0.0, 0.0, 0.0, -2.0, -2.0, 0.0, 2.0, 4.0],
    },
    EqPreset {
        name: "hip_hop",
        label: "Hip Hop",
        gains: [7.0, 6.0, 4.0, 1.0, -1.0, -1.0, 1.0, 0.0, 2.0, 3.0],
    },
    EqPreset {
        name: "loudness",
        label: "Loudness",
        gains: [6.0, 4.0, 0.0, -2.0, -3.0, -1.0, 0.0, -1.0, 4.0, 6.0],
    },
    EqPreset {
        name: "night_mode",
        label: "Night Mode",
        gains: [-3.0, -2.0, 0.0, 2.0, 3.0, 3.0, 2.0, 0.0, -2.0, -4.0],
    },
];

#[allow(dead_code)]
pub fn find_preset(name: &str) -> Option<&'static EqPreset> {
    PRESETS.iter().find(|p| p.name == name)
}

/// Shared EQ processor accessible from both audio and UI threads
pub type SharedEqProcessor = Arc<Mutex<EqProcessor>>;

pub fn new_shared_eq() -> SharedEqProcessor {
    Arc::new(Mutex::new(EqProcessor::new()))
}
