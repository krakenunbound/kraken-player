use openh264::formats::YUVSource;
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Video background decoder.
/// Decodes H.264 MP4 video in a background thread and provides RGBA frames.
pub struct VideoBackground {
    frame_data: Arc<Mutex<Option<FrameData>>>,
    enabled: Arc<Mutex<bool>>,
    running: Arc<Mutex<bool>>,
    _thread: Option<thread::JoinHandle<()>>,
}

#[derive(Clone)]
pub struct FrameData {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl VideoBackground {
    pub fn new(video_path: &str) -> Self {
        let frame_data: Arc<Mutex<Option<FrameData>>> = Arc::new(Mutex::new(None));
        let enabled = Arc::new(Mutex::new(true));
        let running = Arc::new(Mutex::new(true));

        let fd = frame_data.clone();
        let en = enabled.clone();
        let ru = running.clone();
        let path = video_path.to_string();

        let handle = thread::spawn(move || {
            Self::decode_loop(&path, fd, en, ru);
        });

        Self {
            frame_data,
            enabled,
            running,
            _thread: Some(handle),
        }
    }

    pub fn none() -> Self {
        Self {
            frame_data: Arc::new(Mutex::new(None)),
            enabled: Arc::new(Mutex::new(false)),
            running: Arc::new(Mutex::new(false)),
            _thread: None,
        }
    }

    fn decode_loop(
        path: &str,
        frame_data: Arc<Mutex<Option<FrameData>>>,
        enabled: Arc<Mutex<bool>>,
        running: Arc<Mutex<bool>>,
    ) {
        loop {
            {
                let r = running.lock().unwrap();
                if !*r { return; }
            }
            {
                let en = enabled.lock().unwrap();
                if !*en {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                }
            }

            match Self::decode_mp4(path, &frame_data, &enabled, &running) {
                Ok(_) => {} // Loop finished, restart for seamless loop
                Err(e) => {
                    eprintln!("Video decode error: {e}");
                    thread::sleep(Duration::from_secs(2));
                }
            }
        }
    }

    fn decode_mp4(
        path: &str,
        frame_data: &Arc<Mutex<Option<FrameData>>>,
        enabled: &Arc<Mutex<bool>>,
        running: &Arc<Mutex<bool>>,
    ) -> Result<(), String> {
        let file = File::open(path).map_err(|e| format!("Open: {e}"))?;
        let size = file.metadata().map_err(|e| format!("Meta: {e}"))?.len();
        let reader = BufReader::new(file);

        let mp4_reader = mp4::Mp4Reader::read_header(reader, size)
            .map_err(|e| format!("MP4 header: {e}"))?;

        // Find video track
        let video_track_id = {
            let mut found = None;
            for track_id in mp4_reader.tracks().keys() {
                let track = &mp4_reader.tracks()[track_id];
                if track.track_type().map_err(|e| format!("{e}"))? == mp4::TrackType::Video {
                    found = Some(*track_id);
                    break;
                }
            }
            found.ok_or("No video track found")?
        };

        let track = &mp4_reader.tracks()[&video_track_id];
        let sample_count = track.sample_count();
        let duration_ms = track.duration().as_millis() as u64;
        let fps = if duration_ms > 0 && sample_count > 0 {
            sample_count as f64 / (duration_ms as f64 / 1000.0)
        } else {
            24.0
        };
        let frame_duration = Duration::from_secs_f64(1.0 / fps);

        // Extract SPS/PPS from the avcC configuration box.
        // These parameter sets MUST be fed to the decoder before any frame data.
        let sps_pps_nalu = extract_sps_pps(track)?;

        // Initialize openh264 decoder
        let mut decoder = openh264::decoder::Decoder::new()
            .map_err(|e| format!("H264 decoder init: {e}"))?;

        // Feed SPS/PPS to decoder first
        let _ = decoder.decode(&sps_pps_nalu);

        // Re-open file for sample reading (mp4 crate consumed the reader)
        let file2 = File::open(path).map_err(|e| format!("Re-open: {e}"))?;
        let reader2 = BufReader::new(file2);
        let mut mp4_reader2 = mp4::Mp4Reader::read_header(reader2, size)
            .map_err(|e| format!("MP4 re-read: {e}"))?;

        let mut frame_timer = Instant::now();

        for sample_idx in 1..=sample_count {
            {
                let r = running.lock().unwrap();
                if !*r { return Ok(()); }
            }
            {
                let en = enabled.lock().unwrap();
                if !*en { return Ok(()); }
            }

            let sample = match mp4_reader2.read_sample(video_track_id, sample_idx) {
                Ok(Some(s)) => s,
                Ok(None) => continue,
                Err(_) => continue,
            };

            let data = &sample.bytes;
            let annex_b = avcc_to_annex_b(data);

            if let Ok(Some(yuv)) = decoder.decode(&annex_b) {
                let (y_stride, u_stride, v_stride) = yuv.strides();
                let y_data = yuv.y();
                let u_data = yuv.u();
                let v_data = yuv.v();
                let dim = yuv.dimensions();
                let w = dim.0 as u32;
                let h = dim.1 as u32;

                let mut rgba = vec![255u8; (w * h * 4) as usize];
                yuv420_to_rgba(
                    y_data, y_stride,
                    u_data, u_stride,
                    v_data, v_stride,
                    w as usize, h as usize,
                    &mut rgba,
                );

                {
                    let mut fd = frame_data.lock().unwrap();
                    *fd = Some(FrameData { rgba, width: w, height: h });
                }
            }

            // Rate limit to target FPS
            let elapsed = frame_timer.elapsed();
            if elapsed < frame_duration {
                thread::sleep(frame_duration - elapsed);
            }
            frame_timer = Instant::now();
        }

        Ok(())
    }

    pub fn get_frame(&self) -> Option<FrameData> {
        self.frame_data.lock().unwrap().clone()
    }

    pub fn set_enabled(&self, en: bool) {
        let mut guard = self.enabled.lock().unwrap();
        *guard = en;
        if !en {
            let mut fd = self.frame_data.lock().unwrap();
            *fd = None;
        }
    }

    pub fn is_enabled(&self) -> bool {
        *self.enabled.lock().unwrap()
    }
}

impl Drop for VideoBackground {
    fn drop(&mut self) {
        let mut r = self.running.lock().unwrap();
        *r = false;
    }
}

/// Extract SPS and PPS NAL units from the track's avcC decoder configuration.
/// Returns them formatted as Annex B (with start codes) so they can be fed to openh264.
fn extract_sps_pps(track: &mp4::Mp4Track) -> Result<Vec<u8>, String> {
    let mut result = Vec::new();

    // SPS (Sequence Parameter Set)
    let sps = track.sequence_parameter_set().map_err(|e| format!("SPS: {e}"))?;
    result.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
    result.extend_from_slice(sps);

    // PPS (Picture Parameter Set)
    let pps = track.picture_parameter_set().map_err(|e| format!("PPS: {e}"))?;
    result.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
    result.extend_from_slice(pps);

    Ok(result)
}

/// Convert AVCC (length-prefixed) H.264 NALUs to Annex B (start-code prefixed)
fn avcc_to_annex_b(data: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(data.len() + 32);
    let mut pos = 0;

    while pos + 4 <= data.len() {
        let nalu_len = u32::from_be_bytes([
            data[pos], data[pos + 1], data[pos + 2], data[pos + 3],
        ]) as usize;
        pos += 4;

        if pos + nalu_len > data.len() {
            break;
        }

        result.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
        result.extend_from_slice(&data[pos..pos + nalu_len]);
        pos += nalu_len;
    }

    result
}

/// Convert YUV420 planar to RGBA
fn yuv420_to_rgba(
    y_plane: &[u8], y_stride: usize,
    u_plane: &[u8], u_stride: usize,
    v_plane: &[u8], v_stride: usize,
    width: usize, height: usize,
    rgba: &mut [u8],
) {
    for row in 0..height {
        for col in 0..width {
            let y_idx = row * y_stride + col;
            let uv_row = row / 2;
            let uv_col = col / 2;
            let u_idx = uv_row * u_stride + uv_col;
            let v_idx = uv_row * v_stride + uv_col;

            if y_idx >= y_plane.len() || u_idx >= u_plane.len() || v_idx >= v_plane.len() {
                continue;
            }

            let y = y_plane[y_idx] as f32;
            let u = u_plane[u_idx] as f32 - 128.0;
            let v = v_plane[v_idx] as f32 - 128.0;

            let r = (y + 1.402 * v).clamp(0.0, 255.0) as u8;
            let g = (y - 0.344136 * u - 0.714136 * v).clamp(0.0, 255.0) as u8;
            let b = (y + 1.772 * u).clamp(0.0, 255.0) as u8;

            let pixel_idx = (row * width + col) * 4;
            if pixel_idx + 3 < rgba.len() {
                rgba[pixel_idx] = r;
                rgba[pixel_idx + 1] = g;
                rgba[pixel_idx + 2] = b;
                rgba[pixel_idx + 3] = 255;
            }
        }
    }
}
