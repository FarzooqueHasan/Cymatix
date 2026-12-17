use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const AUDIO_SRC_SYSTEM: u8 = 0;
pub const AUDIO_SRC_MIC: u8 = 1;

#[derive(Clone)]
pub struct AudioFrame {
    pub freq: [f32; 128],
    pub wave: [f32; 128],
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    pub active: bool,
}

impl Default for AudioFrame {
    fn default() -> Self {
        Self {
            freq: [0.0; 128],
            wave: [0.0; 128],
            bass: 0.0,
            mid: 0.0,
            high: 0.0,
            active: false,
        }
    }
}

#[cfg(windows)]
pub fn spawn_wasapi_thread(
    shared: Arc<Mutex<AudioFrame>>,
    visible: Arc<AtomicBool>,
    source_mode: Arc<AtomicU8>,
) {
    thread::spawn(move || {
        use rustfft::{num_complex::Complex, FftPlanner};
        use windows::Win32::Media::Audio::*;
        use windows::Win32::System::Com::*;

        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

            const FFT_SIZE: usize = 1024;
            let mut planner = FftPlanner::<f32>::new();
            let fft = planner.plan_fft_forward(FFT_SIZE);
            let mut ring = vec![0.0_f32; FFT_SIZE];
            let mut ring_pos = 0usize;
            let mut fft_buf = vec![Complex::new(0.0_f32, 0.0_f32); FFT_SIZE];
            let mut smooth = [0.0_f32; 128];
            let mut wave = [0.0_f32; 128];
            let hann: Vec<f32> = (0..FFT_SIZE)
                .map(|i| 0.5 * (1.0 - (std::f32::consts::TAU * i as f32 / (FFT_SIZE - 1) as f32).cos()))
                .collect();

            loop {
                let want_mode = source_mode.load(Ordering::Relaxed);
                let is_mic = want_mode == AUDIO_SRC_MIC;

                let enumerator: IMMDeviceEnumerator =
                    match CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) {
                        Ok(e) => e,
                        Err(_) => {
                            thread::sleep(Duration::from_millis(500));
                            continue;
                        }
                    };
                let flow = if is_mic { eCapture } else { eRender };
                let device = match enumerator.GetDefaultAudioEndpoint(flow, eConsole) {
                    Ok(d) => d,
                    Err(_) => {
                        if let Ok(mut guard) = shared.lock() {
                            guard.active = false;
                        }
                        thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                };
                let audio_client: IAudioClient = match device.Activate(CLSCTX_ALL, None) {
                    Ok(c) => c,
                    Err(_) => {
                        thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                };
                let mix_fmt_ptr = match audio_client.GetMixFormat() {
                    Ok(p) => p,
                    Err(_) => {
                        thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                };
                let mix_fmt = *mix_fmt_ptr;
                let channels = (mix_fmt.nChannels as usize).max(1);
                let bits = mix_fmt.wBitsPerSample;
                let format_tag = mix_fmt.wFormatTag;

                let stream_flags = if is_mic { 0 } else { AUDCLNT_STREAMFLAGS_LOOPBACK };
                if audio_client
                    .Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        stream_flags,
                        500_000,
                        0,
                        mix_fmt_ptr,
                        None,
                    )
                    .is_err()
                {
                    thread::sleep(Duration::from_millis(500));
                    continue;
                }
                let capture_client: IAudioCaptureClient = match audio_client.GetService() {
                    Ok(c) => c,
                    Err(_) => {
                        thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                };
                if audio_client.Start().is_err() {
                    thread::sleep(Duration::from_millis(500));
                    continue;
                }

                ring.fill(0.0);
                ring_pos = 0;
                let gain = if is_mic { 1.65 } else { 1.0 };

                loop {
                    if source_mode.load(Ordering::Relaxed) != want_mode {
                        let _ = audio_client.Stop();
                        break;
                    }
                    thread::sleep(Duration::from_millis(16)); // ~60 Hz native, zero-IPC update
                    let mut packet_len = match capture_client.GetNextPacketSize() {
                        Ok(n) => n,
                        Err(_) => {
                            let _ = audio_client.Stop();
                            break;
                        }
                    };

                    while packet_len > 0 {
                        let mut data_ptr = std::ptr::null_mut();
                        let mut frames = 0u32;
                        let mut flags = 0u32;
                        if capture_client
                            .GetBuffer(&mut data_ptr, &mut frames, &mut flags, None, None)
                            .is_err()
                        {
                            break;
                        }
                        let silent = (flags & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)) != 0;
                        if !silent && !data_ptr.is_null() && frames > 0 {
                            let total = (frames as usize) * channels;
                            if bits == 32 && (format_tag == 3 || format_tag == 0xFFFE) {
                                let slice = std::slice::from_raw_parts(data_ptr as *const f32, total);
                                for f in 0..(frames as usize) {
                                    let mut mono = 0.0_f32;
                                    for c in 0..channels {
                                        mono += slice[f * channels + c];
                                    }
                                    ring[ring_pos] = (mono / channels as f32 * gain).clamp(-1.0, 1.0);
                                    ring_pos = (ring_pos + 1) % FFT_SIZE;
                                }
                            } else if bits == 16 {
                                let slice = std::slice::from_raw_parts(data_ptr as *const i16, total);
                                for f in 0..(frames as usize) {
                                    let mut mono = 0.0_f32;
                                    for c in 0..channels {
                                        mono += slice[f * channels + c] as f32 / 32768.0;
                                    }
                                    ring[ring_pos] = (mono / channels as f32 * gain).clamp(-1.0, 1.0);
                                    ring_pos = (ring_pos + 1) % FFT_SIZE;
                                }
                            }
                        } else if silent && frames > 0 {
                            for _ in 0..(frames as usize).min(FFT_SIZE) {
                                ring[ring_pos] = 0.0;
                                ring_pos = (ring_pos + 1) % FFT_SIZE;
                            }
                        }
                        let _ = capture_client.ReleaseBuffer(frames);
                        packet_len = capture_client.GetNextPacketSize().unwrap_or(0);
                    }

                    if !visible.load(Ordering::Relaxed) {
                        continue;
                    }

                    for i in 0..FFT_SIZE {
                        let idx = (ring_pos + i) % FFT_SIZE;
                        fft_buf[i] = Complex::new(ring[idx] * hann[i], 0.0);
                    }
                    fft.process(&mut fft_buf);

                    for b in 0..128 {
                        let start = ((b as f32 / 128.0).powf(1.65) * (FFT_SIZE as f32 * 0.45)) as usize;
                        let end = ((((b + 1) as f32 / 128.0).powf(1.65) * (FFT_SIZE as f32 * 0.45)) as usize)
                            .max(start + 1)
                            .min(FFT_SIZE / 2);
                        let mut sum = 0.0_f32;
                        for k in start..end {
                            sum += fft_buf[k].norm();
                        }
                        let mag = ((sum / (end - start) as f32) * 0.072).sqrt().clamp(0.0, 1.0);
                        smooth[b] = smooth[b] * 0.56 + mag * 0.44;
                    }

                    let step = FFT_SIZE / 128;
                    for i in 0..128 {
                        wave[i] = ring[(ring_pos + i * step) % FFT_SIZE].clamp(-1.0, 1.0);
                    }

                    let bass = smooth[0..14].iter().sum::<f32>() / 14.0;
                    let mid = smooth[14..56].iter().sum::<f32>() / 42.0;
                    let high = smooth[56..112].iter().sum::<f32>() / 56.0;

                    if let Ok(mut guard) = shared.lock() {
                        guard.freq = smooth;
                        guard.wave = wave;
                        guard.bass = bass;
                        guard.mid = mid;
                        guard.high = high;
                        guard.active = true;
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn spawn_wasapi_thread(
    _shared: Arc<Mutex<AudioFrame>>,
    _visible: Arc<AtomicBool>,
    _source_mode: Arc<AtomicU8>,
) {}
