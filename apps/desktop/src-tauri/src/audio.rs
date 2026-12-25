use serde::Serialize;
use rustfft::{num_complex::Complex, FftPlanner};
use tauri::{AppHandle, Emitter};

const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 65534;
const WAVE_FORMAT_PCM_TAG: u16 = 1;
const WAVE_FORMAT_IEEE_FLOAT_TAG: u16 = 3;
const PCM_SUBFORMAT: windows::core::GUID =
    windows::core::GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
const FLOAT_SUBFORMAT: windows::core::GUID =
    windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AudioAnalysis {
    rms: f64,
    peak: f64,
    sub_bass: f64,
    bass: f64,
    low_mid: f64,
    mid: f64,
    high_mid: f64,
    treble: f64,
    spectral_centroid: f64,
    spectral_flux: f64,
    onset: f64,
    beat: f64,
    bpm: Option<f64>,
    energy: f64,
    timestamp: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AudioStatus {
    ok: bool,
    message: String,
    sample_rate: Option<u32>,
    channels: Option<u16>,
    bits_per_sample: Option<u16>,
    format_tag: Option<u16>,
}

impl Default for AudioAnalysis {
    fn default() -> Self {
        Self {
            rms: 0.0,
            peak: 0.0,
            sub_bass: 0.0,
            bass: 0.0,
            low_mid: 0.0,
            mid: 0.0,
            high_mid: 0.0,
            treble: 0.0,
            spectral_centroid: 0.0,
            spectral_flux: 0.0,
            onset: 0.0,
            beat: 0.0,
            bpm: None,
            energy: 0.0,
            timestamp: now_millis(),
        }
    }
}

pub fn spawn_audio_worker(app: AppHandle) {
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            if let Err(error) = run_windows_loopback(app.clone()) {
                let _ = app.emit(
                    "audio-status",
                    AudioStatus {
                        ok: false,
                        message: format!("Windows loopback capture failed: {error}"),
                        sample_rate: None,
                        channels: None,
                        bits_per_sample: None,
                        format_tag: None,
                    },
                );
            }
        }

        loop {
            let mut analysis = AudioAnalysis::default();
            analysis.timestamp = now_millis();
            let _ = app.emit("audio-analysis", analysis);
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    });
}

fn now_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

#[derive(Default)]
struct Analyzer {
    bass: Smooth,
    low_mid: Smooth,
    mid: Smooth,
    high_mid: Smooth,
    treble: Smooth,
    rms: Smooth,
    peak: Smooth,
    previous_energy: f64,
}

#[derive(Default)]
struct Smooth {
    value: f64,
}

impl Smooth {
    fn update(&mut self, target: f64, attack: f64, decay: f64) -> f64 {
        let rate = if target > self.value { attack } else { decay };
        self.value = self.value * (1.0 - rate) + target * rate;
        self.value
    }
}

impl Analyzer {
    fn analyze(&mut self, samples: &[f32], sample_rate: u32) -> AudioAnalysis {
        if samples.is_empty() {
            return AudioAnalysis::default();
        }

        let mut sum = 0.0;
        let mut peak = 0.0;
        for sample in samples {
            let value = (*sample as f64).abs();
            sum += value * value;
            if value > peak {
                peak = value;
            }
        }

        let rms_raw = (sum / samples.len() as f64).sqrt().min(1.0);
        let peak_raw = peak.min(1.0);
        let bands = estimate_bands(samples, sample_rate);
        let bass = self.bass.update(bands[1], 0.34, 0.08);
        let low_mid = self.low_mid.update(bands[2], 0.28, 0.07);
        let mid = self.mid.update(bands[3], 0.24, 0.06);
        let high_mid = self.high_mid.update(bands[4], 0.28, 0.07);
        let treble = self.treble.update(bands[5], 0.32, 0.08);
        let rms = self.rms.update(rms_raw * 3.2, 0.28, 0.08).min(1.0);
        let peak = self.peak.update(peak_raw * 2.4, 0.35, 0.09).min(1.0);
        let energy = (rms * 0.42 + bass * 0.24 + mid * 0.16 + high_mid * 0.08 + treble * 0.1).min(1.0);
        let flux = (energy - self.previous_energy).max(0.0);
        let onset = (flux * 8.0).min(1.0);
        let beat = ((bass * 0.72 + onset * 0.45 + peak * 0.12) - 0.16).max(0.0).min(1.0);
        self.previous_energy = self.previous_energy * 0.86 + energy * 0.14;
        let centroid = (bands[1] * 155.0 + bands[2] * 375.0 + bands[3] * 1250.0 + bands[4] * 4000.0 + bands[5] * 10000.0)
            / (bands[1] + bands[2] + bands[3] + bands[4] + bands[5] + 0.001);

        AudioAnalysis {
            rms,
            peak,
            sub_bass: bands[0],
            bass,
            low_mid,
            mid,
            high_mid,
            treble,
            spectral_centroid: (centroid / 16000.0).min(1.0),
            spectral_flux: flux.min(1.0),
            onset,
            beat,
            bpm: None,
            energy,
            timestamp: now_millis(),
        }
    }
}

fn estimate_bands(samples: &[f32], sample_rate: u32) -> [f64; 6] {
    let mut bands = [0.0; 6];
    let source_len = samples.len().min(2048);
    if source_len < 64 {
        return bands;
    }

    let fft_len = source_len.next_power_of_two();
    let mut buffer = vec![Complex::new(0.0, 0.0); fft_len];
    for (index, sample) in samples.iter().take(source_len).enumerate() {
        let window = 0.5 - 0.5 * ((std::f64::consts::TAU * index as f64) / (source_len - 1) as f64).cos();
        buffer[index].re = *sample as f64 * window;
    }

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(fft_len);
    fft.process(&mut buffer);

    let mut counts = [0usize; 6];
    for (bin, value) in buffer.iter().enumerate().take(fft_len / 2).skip(1) {
        let frequency = bin as f64 * sample_rate as f64 / fft_len as f64;
        let band_index = match frequency {
            f if (20.0..60.0).contains(&f) => Some(0),
            f if (60.0..250.0).contains(&f) => Some(1),
            f if (250.0..500.0).contains(&f) => Some(2),
            f if (500.0..2000.0).contains(&f) => Some(3),
            f if (2000.0..6000.0).contains(&f) => Some(4),
            f if (6000.0..=18000.0).contains(&f) => Some(5),
            _ => None,
        };

        if let Some(index) = band_index {
            bands[index] += value.norm_sqr();
            counts[index] += 1;
        }
    }

    for (index, band) in bands.iter_mut().enumerate() {
        let count = counts[index].max(1) as f64;
        *band = ((*band / count).sqrt() / fft_len as f64 * 18.0).min(1.0);
    }
    bands
}

#[cfg(windows)]
fn run_windows_loopback(app: AppHandle) -> windows::core::Result<()> {
    use std::{ptr::null_mut, time::Duration};
    use windows::Win32::{
        Media::Audio::{
            eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
            AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
            AUDCLNT_BUFFERFLAGS_SILENT, MMDeviceEnumerator,
        },
        System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED},
    };

    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let sample_rate = (*format).nSamplesPerSec;
        let channel_count = (*format).nChannels.max(1);
        let channels = channel_count as usize;
        let block_align = (*format).nBlockAlign.max(1) as usize;
        let bits = (*format).wBitsPerSample;
        let format_tag = (*format).wFormatTag;
        let sample_format = detect_sample_format(format, format_tag, bits);
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK,
            10_000_000,
            0,
            format,
            None,
        )?;
        let capture: IAudioCaptureClient = client.GetService()?;
        client.Start()?;
        let _ = app.emit(
            "audio-status",
            AudioStatus {
                ok: true,
                message: "Capturing default system output with WASAPI loopback".to_string(),
                sample_rate: Some(sample_rate),
                channels: Some(channel_count),
                bits_per_sample: Some(bits),
                format_tag: Some(format_tag),
            },
        );

        let mut analyzer = Analyzer::default();
        let mut buffer = Vec::<f32>::with_capacity(8192);

        loop {
            let mut packet = capture.GetNextPacketSize()?;
            while packet > 0 {
                let mut data = null_mut();
                let mut frames = 0;
                let mut flags = 0;
                capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 == 0 {
                    push_samples(&mut buffer, data, frames as usize, channels, block_align, sample_format);
                }
                capture.ReleaseBuffer(frames)?;
                packet = capture.GetNextPacketSize()?;
            }

            if buffer.len() >= 1024 {
                let analysis = analyzer.analyze(&buffer, sample_rate);
                let _ = app.emit("audio-analysis", analysis);
                buffer.clear();
            }

            std::thread::sleep(Duration::from_millis(16));
        }
    }
}

#[cfg(windows)]
#[derive(Clone, Copy)]
enum SampleFormat {
    Float32,
    Int16,
    Int24,
    Int32,
}

#[cfg(windows)]
unsafe fn detect_sample_format(
    format: *mut windows::Win32::Media::Audio::WAVEFORMATEX,
    format_tag: u16,
    bits: u16,
) -> SampleFormat {
    let subformat = if format_tag == WAVE_FORMAT_EXTENSIBLE_TAG && (*format).cbSize as usize >= 22 {
        let extensible = format as *const windows::Win32::Media::Audio::WAVEFORMATEXTENSIBLE;
        Some(std::ptr::addr_of!((*extensible).SubFormat).read_unaligned())
    } else {
        None
    };

    if format_tag == WAVE_FORMAT_IEEE_FLOAT_TAG || subformat == Some(FLOAT_SUBFORMAT) {
        return SampleFormat::Float32;
    }

    if format_tag == WAVE_FORMAT_PCM_TAG || subformat == Some(PCM_SUBFORMAT) {
        return match bits {
            16 => SampleFormat::Int16,
            24 => SampleFormat::Int24,
            32 => SampleFormat::Int32,
            _ => SampleFormat::Float32,
        };
    }

    match bits {
        16 => SampleFormat::Int16,
        24 => SampleFormat::Int24,
        32 => SampleFormat::Float32,
        _ => SampleFormat::Float32,
    }
}

#[cfg(windows)]
unsafe fn push_samples(
    output: &mut Vec<f32>,
    data: *mut u8,
    frames: usize,
    channels: usize,
    block_align: usize,
    sample_format: SampleFormat,
) {
    if data.is_null() {
        return;
    }

    for frame in 0..frames {
        let base = data.add(frame * block_align);
        let mut mono = 0.0f32;
        for channel in 0..channels {
            mono += match sample_format {
                SampleFormat::Float32 => *(base as *const f32).add(channel),
                SampleFormat::Int16 => *(base as *const i16).add(channel) as f32 / i16::MAX as f32,
                SampleFormat::Int24 => {
                    let sample = base.add(channel * 3);
                    let raw = ((*(sample.add(2)) as i32) << 24)
                        | ((*(sample.add(1)) as i32) << 16)
                        | ((*(sample) as i32) << 8);
                    raw as f32 / i32::MAX as f32
                }
                SampleFormat::Int32 => *(base as *const i32).add(channel) as f32 / i32::MAX as f32,
            };
        }
        output.push(mono / channels as f32);
    }
}
