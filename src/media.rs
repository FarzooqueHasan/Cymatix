use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct LyricLine {
    pub time: f32,
    pub text: String,
    pub words: Vec<String>,
    pub weights: Vec<f32>,
    pub total_weight: f32,
}

impl LyricLine {
    pub fn new(time: f32, text: String) -> Self {
        let words: Vec<String> = text.split_whitespace().map(|s| s.to_string()).collect();
        let mut weights = Vec::with_capacity(words.len());
        let mut total_weight = 0.0_f32;
        for w in &words {
            let mut vowels = 0usize;
            let mut prev_v = false;
            for ch in w.chars() {
                let is_v = matches!(ch.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
                if is_v && !prev_v {
                    vowels += 1;
                }
                prev_v = is_v;
            }
            let pause = if w.ends_with('.') || w.ends_with('!') || w.ends_with('?') {
                0.6
            } else if w.ends_with(',') || w.ends_with(';') || w.ends_with(':') {
                0.35
            } else {
                0.0
            };
            let wt = (vowels.max(1) as f32) * 0.7 + (w.len() as f32) * 0.3 + pause;
            total_weight += wt;
            weights.push(wt);
        }
        Self {
            time,
            text,
            words,
            weights,
            total_weight: total_weight.max(1.0),
        }
    }
}

#[derive(Clone)]
pub struct DecodedCover {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
    pub palette: [[f32; 3]; 3],
    pub version: u64,
}

#[derive(Clone)]
pub struct MediaState {
    pub active: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_spotify: bool,
    pub is_playing: bool,
    pub play_override_until: Option<Instant>,
    pub spotify_api_active_until: Option<Instant>,
    pub local_audio_active: bool,
    pub position: f64,
    pub duration: f64,
    pub last_sync: Instant,
    pub lyrics_synced: bool,
    pub lyrics_loading: bool,
    pub lyrics: Vec<LyricLine>,
    pub lyric_offset: f32,
    pub cover: Option<DecodedCover>,
}

impl Default for MediaState {
    fn default() -> Self {
        Self {
            active: false,
            title: "Cymatix".into(),
            artist: "Play Spotify or any system audio".into(),
            album: String::new(),
            is_spotify: false,
            is_playing: false,
            play_override_until: None,
            spotify_api_active_until: None,
            local_audio_active: false,
            position: 0.0,
            duration: 0.0,
            last_sync: Instant::now(),
            lyrics_synced: false,
            lyrics_loading: false,
            lyrics: Vec::new(),
            lyric_offset: 0.0,
            cover: None,
        }
    }
}

impl MediaState {
    pub fn live_position(&self) -> f64 {
        if self.is_playing {
            let elapsed = self.last_sync.elapsed().as_secs_f64();
            let pos = self.position + elapsed;
            if self.duration > 0.0 {
                pos.min(self.duration)
            } else {
                pos
            }
        } else {
            self.position
        }
    }
}

#[derive(Debug)]
pub enum SmtcCmd {
    PlayPause,
    Next,
    Prev,
    Seek(f64),
}

fn clean_track_title(raw: &str) -> String {
    let mut s = raw.to_string();
    for sep in [" - ", " (", " [", " | "] {
        if let Some(idx) = s.find(sep) {
            let tail = s[idx..].to_lowercase();
            if tail.contains("slowed")
                || tail.contains("reverb")
                || tail.contains("sped")
                || tail.contains("feat")
                || tail.contains("ft.")
                || tail.contains("official")
                || tail.contains("remix")
                || tail.contains("remaster")
                || tail.contains("lyrics")
                || tail.contains("audio")
                || tail.contains("video")
                || tail.contains("version")
            {
                s.truncate(idx);
            }
        }
    }
    s.trim().to_string()
}

fn parse_lrc(raw: &str) -> (Vec<LyricLine>, bool) {
    let mut lines = Vec::new();
    let mut synced = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('[') {
            if let Some(close) = trimmed.find(']') {
                let tag = &trimmed[1..close];
                let text = trimmed[close + 1..].trim();
                let parts: Vec<&str> = tag.split(':').collect();
                if parts.len() == 2 {
                    if let (Ok(min), Ok(sec)) = (parts[0].parse::<f32>(), parts[1].parse::<f32>()) {
                        synced = true;
                        if !text.is_empty() {
                            lines.push(LyricLine::new(min * 60.0 + sec, text.to_string()));
                        }
                        continue;
                    }
                }
            }
        }
        if !synced && !trimmed.starts_with('[') {
            lines.push(LyricLine::new(0.0, trimmed.to_string()));
        }
    }
    if synced {
        lines.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap_or(std::cmp::Ordering::Equal));
    }
    (lines, synced)
}

fn query_lrclib_once(q: &str) -> Option<(Vec<LyricLine>, bool)> {
    let resp = ureq::get("https://lrclib.net/api/search")
        .set("User-Agent", "Cymatix/4.0.0 (Native Rust D3D11)")
        .query("q", q)
        .timeout(Duration::from_secs(6))
        .call()
        .ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let arr = json.as_array()?;
    for item in arr {
        if let Some(synced_lrc) = item.get("syncedLyrics").and_then(|v| v.as_str()) {
            let (lines, synced) = parse_lrc(synced_lrc);
            if !lines.is_empty() {
                return Some((lines, synced));
            }
        }
    }
    for item in arr {
        if let Some(plain) = item.get("plainLyrics").and_then(|v| v.as_str()) {
            let (lines, _) = parse_lrc(plain);
            if !lines.is_empty() {
                return Some((lines, false));
            }
        }
    }
    None
}

pub fn fetch_lrclib(title: &str, artist: &str) -> Option<(Vec<LyricLine>, bool)> {
    let raw_q = format!("{} {}", title.trim(), artist.trim());
    if let Some(res) = query_lrclib_once(&raw_q) {
        return Some(res);
    }
    let clean = clean_track_title(title);
    if !clean.is_empty() && clean != title.trim() {
        let clean_q = format!("{} {}", clean, artist.trim());
        if let Some(res) = query_lrclib_once(&clean_q) {
            return Some(res);
        }
        if let Some(res) = query_lrclib_once(&clean) {
            return Some(res);
        }
    }
    None
}

fn fetch_itunes_artwork_bytes(title: &str, artist: &str) -> Option<Vec<u8>> {
    let clean = clean_track_title(title);
    let term = format!("{} {}", clean, artist.trim());
    let resp = ureq::get("https://itunes.apple.com/search")
        .set("User-Agent", "Cymatix/4.0.0")
        .query("term", &term)
        .query("entity", "song")
        .query("limit", "1")
        .timeout(Duration::from_secs(5))
        .call()
        .ok()?;
    let json: serde_json::Value = resp.into_json().ok()?;
    let url = json
        .get("results")?
        .as_array()?
        .first()?
        .get("artworkUrl100")?
        .as_str()?;
    let hi_res = url.replace("100x100bb", "512x512bb");
    let img_resp = ureq::get(&hi_res)
        .set("User-Agent", "Cymatix/4.0.0")
        .timeout(Duration::from_secs(6))
        .call()
        .ok()?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut img_resp.into_reader(), &mut bytes).ok()?;
    if bytes.is_empty() {
        None
    } else {
        Some(bytes)
    }
}

pub fn decode_cover_bytes(bytes: &[u8], version: u64) -> Option<DecodedCover> {
    let img = image::load_from_memory(bytes)
        .ok()?
        .resize_to_fill(384, 384, image::imageops::FilterType::Triangle)
        .to_rgba8();
    let (w, h) = img.dimensions();
    let raw = img.as_raw();
    let mut bgra = vec![0u8; raw.len()];
    let mut r_acc = 0.0_f64;
    let mut g_acc = 0.0_f64;
    let mut b_acc = 0.0_f64;
    let mut count = 0.0_f64;
    let mut best_sat = 0.0_f32;
    let mut vibrant = [1.0_f32, 0.72, 0.28];

    for (i, px) in raw.chunks_exact(4).enumerate() {
        let a = px[3] as u32;
        bgra[i * 4] = ((px[2] as u32 * a) / 255) as u8;
        bgra[i * 4 + 1] = ((px[1] as u32 * a) / 255) as u8;
        bgra[i * 4 + 2] = ((px[0] as u32 * a) / 255) as u8;
        bgra[i * 4 + 3] = px[3];
        if i % 19 == 0 {
            let rf = px[0] as f32 / 255.0;
            let gf = px[1] as f32 / 255.0;
            let bf = px[2] as f32 / 255.0;
            let maxc = rf.max(gf).max(bf);
            let minc = rf.min(gf).min(bf);
            let sat = if maxc > 0.05 { (maxc - minc) / maxc } else { 0.0 };
            if sat > best_sat && maxc > 0.28 && maxc < 0.96 {
                best_sat = sat;
                vibrant = [rf, gf, bf];
            }
            r_acc += rf as f64;
            g_acc += gf as f64;
            b_acc += bf as f64;
            count += 1.0;
        }
    }

    let avg = if count > 0.0 {
        [
            ((r_acc / count) as f32).clamp(0.18, 0.92),
            ((g_acc / count) as f32).clamp(0.18, 0.92),
            ((b_acc / count) as f32).clamp(0.18, 0.92),
        ]
    } else {
        [0.95, 0.65, 0.25]
    };

    let c0 = if best_sat > 0.22 { vibrant } else { [0.98, 0.70, 0.30] };
    let c1 = [
        (c0[0] * 0.55 + avg[0] * 0.45 + 0.12).min(1.0),
        (c0[1] * 0.55 + avg[1] * 0.45 + 0.12).min(1.0),
        (c0[2] * 0.55 + avg[2] * 0.45 + 0.18).min(1.0),
    ];
    let c2 = [
        (1.0 - c0[0] * 0.35).clamp(0.25, 0.95),
        (c0[1] * 0.45 + 0.32).clamp(0.25, 0.95),
        (c0[2] * 0.50 + 0.45).clamp(0.30, 0.98),
    ];

    Some(DecodedCover {
        width: w,
        height: h,
        bgra,
        palette: [c0, c1, c2],
        version,
    })
}

#[cfg(windows)]
pub fn spawn_smtc_thread(shared: Arc<Mutex<MediaState>>, cmd_rx: mpsc::Receiver<SmtcCmd>) {
    thread::spawn(move || {
        use windows::Media::Control::{
            GlobalSystemMediaTransportControlsSessionManager,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus,
        };
        use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }

        let manager = match GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|a| a.get())
        {
            Ok(m) => m,
            Err(_) => return,
        };

        let mut last_track_key = String::new();
        let mut cover_ver = 1u64;
        let lyrics_cache: Arc<Mutex<VecDeque<(String, Vec<LyricLine>, bool)>>> =
            Arc::new(Mutex::new(VecDeque::new()));

        let send_media_vk = |vk: u16| {
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
                KEYEVENTF_KEYUP, VIRTUAL_KEY,
            };
            let down = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(vk),
                        dwFlags: KEYEVENTF_EXTENDEDKEY,
                        ..Default::default()
                    },
                },
            };
            let up = INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(vk),
                        dwFlags: KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
                        ..Default::default()
                    },
                },
            };
            unsafe {
                let inputs = [down, up];
                let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
            }
        };

        let pick_session = || {
            if let Ok(sessions) = manager.GetSessions() {
                if let Ok(cnt) = sessions.Size() {
                    for idx in 0..cnt {
                        if let Ok(s) = sessions.GetAt(idx) {
                            let id = s.SourceAppUserModelId().map(|x| x.to_string()).unwrap_or_default().to_lowercase();
                            if id.contains("spotify") {
                                return Ok(s);
                            }
                        }
                    }
                }
            }
            manager.GetCurrentSession()
        };

        let run_cmd = |cmd: &SmtcCmd| {
            let mut handled = false;
            if let Ok(session) = pick_session() {
                match cmd {
                    SmtcCmd::Seek(pos_sec) => {
                        let ticks = (pos_sec.max(0.0) * 10_000_000.0) as i64;
                        let _ = session.TryChangePlaybackPositionAsync(ticks).and_then(|a| a.get());
                        handled = true;
                    }
                    SmtcCmd::PlayPause => {
                        let mut ok = false;
                        if let Ok(pb) = session.GetPlaybackInfo() {
                            let is_pl = pb
                                .PlaybackStatus()
                                .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
                                .unwrap_or(false);
                            if is_pl {
                                ok = session.TryPauseAsync().and_then(|a| a.get()).unwrap_or(false);
                            } else {
                                ok = session.TryPlayAsync().and_then(|a| a.get()).unwrap_or(false);
                            }
                        }
                        if !ok {
                            ok = session.TryTogglePlayPauseAsync().and_then(|a| a.get()).unwrap_or(false);
                        }
                        handled = ok;
                    }
                    SmtcCmd::Next => {
                        handled = session.TrySkipNextAsync().and_then(|a| a.get()).unwrap_or(false);
                    }
                    SmtcCmd::Prev => {
                        handled = session.TrySkipPreviousAsync().and_then(|a| a.get()).unwrap_or(false);
                    }
                }
            }
            if !handled {
                match cmd {
                    SmtcCmd::PlayPause => send_media_vk(0xB3), // VK_MEDIA_PLAY_PAUSE
                    SmtcCmd::Next => send_media_vk(0xB0),      // VK_MEDIA_NEXT_TRACK
                    SmtcCmd::Prev => send_media_vk(0xB1),      // VK_MEDIA_PREV_TRACK
                    SmtcCmd::Seek(_) => {}
                }
            }
        };

        loop {
            let mut ran_cmd = false;
            while let Ok(cmd) = cmd_rx.try_recv() {
                run_cmd(&cmd);
                ran_cmd = true;
            }
            if ran_cmd {
                thread::sleep(Duration::from_millis(75));
            }

            if let Ok(session) = pick_session() {
                let app_id = session
                    .SourceAppUserModelId()
                    .map(|s| s.to_string())
                    .unwrap_or_default();
                let is_spotify = app_id.to_lowercase().contains("spotify");

                let is_playing = session
                    .GetPlaybackInfo()
                    .ok()
                    .and_then(|p| p.PlaybackStatus().ok())
                    .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
                    .unwrap_or(false);

                let timeline = session.GetTimelineProperties().ok();
                let raw_pos_sec = timeline
                    .as_ref()
                    .and_then(|t| t.Position().ok())
                    .map(|d| (d.Duration as f64 / 10_000_000.0).max(0.0))
                    .unwrap_or(0.0);
                let dur_sec = timeline
                    .as_ref()
                    .and_then(|t| t.EndTime().ok())
                    .map(|d| (d.Duration as f64 / 10_000_000.0).max(0.0))
                    .unwrap_or(0.0);

                let pos_sec = if is_playing {
                    let last_upd = timeline
                        .as_ref()
                        .and_then(|t| t.LastUpdatedTime().ok())
                        .map(|dt| dt.UniversalTime)
                        .unwrap_or(0);
                    let ft = unsafe {
                        windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime()
                    };
                    let now_100ns =
                        ((ft.dwHighDateTime as i64) << 32) | (ft.dwLowDateTime as i64);
                    let rate = session
                        .GetPlaybackInfo()
                        .ok()
                        .and_then(|p| p.PlaybackRate().ok())
                        .and_then(|r| r.Value().ok())
                        .filter(|&v| v > 0.0)
                        .unwrap_or(1.0);
                    if last_upd > 0 && now_100ns > last_upd {
                        let elapsed = ((now_100ns - last_upd) as f64 / 10_000_000.0) * rate;
                        let live = raw_pos_sec + elapsed.clamp(0.0, dur_sec.max(600.0));
                        if dur_sec > 0.0 { live.min(dur_sec) } else { live }
                    } else {
                        raw_pos_sec
                    }
                } else {
                    raw_pos_sec
                };

                if let Ok(props) = session.TryGetMediaPropertiesAsync().and_then(|a| a.get()) {
                    let title = props.Title().map(|s| s.to_string()).unwrap_or_default();
                    let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
                    let album = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();

                    if !title.is_empty() {
                        let media_key = format!("{}|{}", title, artist);
                        let is_new_track = media_key != last_track_key;
                        let mut smtc_cover: Option<DecodedCover> = None;

                        if is_new_track {
                            last_track_key = media_key.clone();
                            if let Ok(thumb) = props.Thumbnail() {
                                if let Ok(stream) = thumb.OpenReadAsync().and_then(|a| a.get()) {
                                    let size = stream.Size().unwrap_or(0).min(4_000_000) as u32;
                                    if size > 0 {
                                        if let Ok(buf) = Buffer::Create(size) {
                                            if stream
                                                .ReadAsync(&buf, size, InputStreamOptions::None)
                                                .and_then(|a| a.get())
                                                .is_ok()
                                            {
                                                if let Ok(reader) = DataReader::FromBuffer(&buf) {
                                                    let len = buf.Length().unwrap_or(0) as usize;
                                                    let mut bytes = vec![0u8; len];
                                                    if reader.ReadBytes(&mut bytes).is_ok()
                                                        && !bytes.is_empty()
                                                    {
                                                        cover_ver += 1;
                                                        smtc_cover = decode_cover_bytes(&bytes, cover_ver);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        if let Ok(mut st) = shared.lock() {
                            st.active = true;
                            if st.local_audio_active || st.spotify_api_active_until.map(|u| Instant::now() < u).unwrap_or(false) {
                                continue;
                            }
                            st.title = title.clone();
                            st.artist = if artist.is_empty() { "System Media".into() } else { artist.clone() };
                            st.album = album;
                            st.is_spotify = is_spotify;
                            let was_playing = st.is_playing;
                            let override_active = st.play_override_until.map(|u| Instant::now() < u).unwrap_or(false);
                    if !override_active {
                        st.is_playing = is_playing;
                        st.play_override_until = None;
                    }
                            st.duration = dur_sec;
                            let drift = (pos_sec - st.live_position()).abs();
                            if is_new_track || was_playing != is_playing || drift > 1.2 {
                                st.position = pos_sec;
                                st.last_sync = Instant::now();
                            }
                            if is_new_track {
                                st.lyric_offset = 0.0;
                                st.cover = smtc_cover.clone();
                            }
                        }

                        if is_new_track {
                            // Background iTunes artwork fallback if SMTC had none
                            if smtc_cover.is_none() {
                                let shared_cov = Arc::clone(&shared);
                                let t_cov = title.clone();
                                let a_cov = artist.clone();
                                cover_ver += 1;
                                let ver_cov = cover_ver;
                                thread::spawn(move || {
                                    if let Some(bytes) = fetch_itunes_artwork_bytes(&t_cov, &a_cov) {
                                        if let Some(dec) = decode_cover_bytes(&bytes, ver_cov) {
                                            if let Ok(mut st) = shared_cov.lock() {
                                                if st.title == t_cov {
                                                    st.cover = Some(dec);
                                                }
                                            }
                                        }
                                    }
                                });
                            }

                            // Background lrclib.net synced lyrics fetch
                            let cached_hit = lyrics_cache.lock().ok().and_then(|c| {
                                c.iter()
                                    .find(|(k, _, _)| k == &media_key)
                                    .map(|(_, l, s)| (l.clone(), *s))
                            });
                            if let Some((lines, synced)) = cached_hit {
                                if let Ok(mut st) = shared.lock() {
                                    st.lyrics = lines;
                                    st.lyrics_synced = synced;
                                    st.lyrics_loading = false;
                                }
                            } else {
                                if let Ok(mut st) = shared.lock() {
                                    st.lyrics.clear();
                                    st.lyrics_synced = false;
                                    st.lyrics_loading = true;
                                }
                                let shared_lyr = Arc::clone(&shared);
                                let cache_ref = Arc::clone(&lyrics_cache);
                                let t_lyr = title.clone();
                                let a_lyr = artist.clone();
                                let k_lyr = media_key.clone();
                                thread::spawn(move || {
                                    if let Some((lines, synced)) = fetch_lrclib(&t_lyr, &a_lyr) {
                                        if let Ok(mut c) = cache_ref.lock() {
                                            if c.len() >= 24 {
                                                c.pop_front();
                                            }
                                            c.push_back((k_lyr, lines.clone(), synced));
                                        }
                                        if let Ok(mut st) = shared_lyr.lock() {
                                            if st.title == t_lyr {
                                                st.lyrics = lines;
                                                st.lyrics_synced = synced;
                                                st.lyrics_loading = false;
                                            }
                                        }
                                    } else if let Ok(mut st) = shared_lyr.lock() {
                                        if st.title == t_lyr {
                                            st.lyrics_loading = false;
                                        }
                                    }
                                });
                            }
                        }
                    }
                }
            }

            if let Ok(cmd) = cmd_rx.recv_timeout(Duration::from_millis(250)) {
                run_cmd(&cmd);
                thread::sleep(Duration::from_millis(75));
            }
        }
    });
}

#[cfg(not(windows))]
pub fn spawn_smtc_thread(_shared: Arc<Mutex<MediaState>>, _cmd_rx: mpsc::Receiver<SmtcCmd>) {}
