use crate::media::{decode_cover_bytes, fetch_lrclib, MediaState, SmtcCmd};
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const SPOTIFY_REDIRECT_PORT: u16 = 43821;
pub const SPOTIFY_REDIRECT_URI: &str = "http://127.0.0.1:43821/callback";

#[derive(Clone, Debug)]
pub struct SpotifyPlaylist {
    pub name: String,
    pub uri: String,
    pub total: u32,
}

#[derive(Clone, Debug)]
pub struct SpotifyRecent {
    pub title: String,
    pub artist: String,
    pub uri: String,
}

#[derive(Clone, Debug)]
pub struct SpotifyState {
    pub client_id: String,
    pub connected: bool,
    pub oauth_pending: bool,
    pub api_error: String,
    pub status_text: String,
    pub playlists: Vec<SpotifyPlaylist>,
    pub recent: Vec<SpotifyRecent>,
    pub loading_library: bool,
    pub last_api_ok: Option<Instant>,
}

impl Default for SpotifyState {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            connected: false,
            oauth_pending: false,
            api_error: String::new(),
            status_text: "Not Connected".to_string(),
            playlists: Vec::new(),
            recent: Vec::new(),
            loading_library: false,
            last_api_ok: None,
        }
    }
}

#[derive(Debug)]
pub enum SpotifyCmd {
    StartLogin(String),
    Disconnect,
    RefreshLibrary,
    PlayUri { uri: String, is_context: bool },
    Playback(SmtcCmd),
}

#[derive(Clone, Default)]
struct StoredAuth {
    client_id: String,
    access_token: String,
    refresh_token: String,
    expires_at_ms: u64,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn auth_file_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Cymatix").join("spotify_auth.json")
}

fn load_stored_auth() -> StoredAuth {
    let primary = auth_file_path();
    if let Ok(raw) = fs::read_to_string(&primary) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
            return StoredAuth {
                client_id: v["spotifyClientId"].as_str().unwrap_or("").trim().to_string(),
                access_token: v["spotifyAccessToken"].as_str().unwrap_or("").to_string(),
                refresh_token: v["spotifyRefreshToken"].as_str().unwrap_or("").to_string(),
                expires_at_ms: v["spotifyExpiresAt"].as_u64().unwrap_or(0),
            };
        }
    }
    // Auto-import from earlier Cymatix v1.7 / Electron settings.json if present
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        for rel in [
            "Cymatix/settings.json",
            "cymatix/settings.json",
            "weyv-studio-windows/settings.json",
        ] {
            let p = appdata.join(rel);
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                    let cid = v["spotifyClientId"].as_str().unwrap_or("").trim().to_string();
                    let tok = v["spotifyAccessToken"].as_str().unwrap_or("").to_string();
                    let rtok = v["spotifyRefreshToken"].as_str().unwrap_or("").to_string();
                    let exp = v["spotifyExpiresAt"].as_u64().unwrap_or(0);
                    if !cid.is_empty() || !tok.is_empty() {
                        let imported = StoredAuth {
                            client_id: cid,
                            access_token: tok,
                            refresh_token: rtok,
                            expires_at_ms: exp,
                        };
                        save_stored_auth(&imported);
                        return imported;
                    }
                }
            }
        }
    }
    StoredAuth::default()
}

fn save_stored_auth(auth: &StoredAuth) {
    let p = auth_file_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let val = serde_json::json!({
        "spotifyClientId": auth.client_id,
        "spotifyAccessToken": auth.access_token,
        "spotifyRefreshToken": auth.refresh_token,
        "spotifyExpiresAt": auth.expires_at_ms,
    });
    if let Ok(text) = serde_json::to_string_pretty(&val) {
        let _ = fs::write(&p, text);
    }
}

// =========================================================================
// Minimal Pure-Rust SHA-256 + Base64URL + URL Encoding (Zero Extra Crates)
// =========================================================================

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        let vals = [a, b, c, d, e, f, g, hh];
        for i in 0..8 {
            h[i] = h[i].wrapping_add(vals[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

fn base64url_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((input.len() * 4 + 2) / 3);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() { input[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if i + 1 < input.len() {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        }
        if i + 2 < input.len() {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        }
        i += 3;
    }
    out
}

fn random_bytes(len: usize) -> Vec<u8> {
    let mut seed = Vec::with_capacity(64);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    seed.extend_from_slice(&nanos.to_le_bytes());
    let pid = std::process::id();
    seed.extend_from_slice(&pid.to_le_bytes());
    let addr = (&seed as *const Vec<u8>) as usize;
    seed.extend_from_slice(&addr.to_le_bytes());
    let mut out = Vec::with_capacity(len);
    let mut counter: u32 = 0;
    while out.len() < len {
        let mut block = seed.clone();
        block.extend_from_slice(&counter.to_le_bytes());
        let h = sha256(&block);
        let take = (len - out.len()).min(32);
        out.extend_from_slice(&h[..take]);
        counter = counter.wrapping_add(1);
    }
    out
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(val) = u8::from_str_radix(
                &String::from_utf8_lossy(&bytes[i + 1..i + 3]),
                16,
            ) {
                out.push(val);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_query_param(query: &str, key: &str) -> Option<String> {
    for pair in query.split('&') {
        let mut it = pair.splitn(2, '=');
        let k = it.next()?;
        let v = it.next().unwrap_or("");
        if k == key {
            return Some(url_decode(v));
        }
    }
    None
}

#[cfg(windows)]
fn open_browser_url(uri: &str) {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb = HSTRING::from("open");
    let target = HSTRING::from(uri);
    unsafe {
        let _ = ShellExecuteW(
            HWND::default(),
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(not(windows))]
fn open_browser_url(_uri: &str) {}

fn describe_spotify_error(status: u16, body: &str) -> String {
    let detail = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v["error"]["message"]
                .as_str()
                .or_else(|| v["error_description"].as_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_default();
    match status {
        401 => "Token expired — click Disconnect and log in again.".to_string(),
        403 => {
            if detail.to_lowercase().contains("premium") {
                "Spotify API requires Premium for this action; Windows SMTC sync active.".to_string()
            } else if detail.is_empty() {
                "Spotify returned 403 — check Premium / Dashboard User Management.".to_string()
            } else {
                format!("Spotify 403: {}", detail)
            }
        }
        429 => "Spotify rate limit hit — slowing down.".to_string(),
        _ => {
            if detail.is_empty() {
                format!("Spotify API HTTP {}", status)
            } else {
                format!("Spotify HTTP {}: {}", status, detail)
            }
        }
    }
}

fn ensure_valid_token(auth: &mut StoredAuth) -> Option<String> {
    if auth.access_token.is_empty() {
        return None;
    }
    if now_ms() < auth.expires_at_ms {
        return Some(auth.access_token.clone());
    }
    if auth.refresh_token.is_empty() || auth.client_id.is_empty() {
        return None;
    }
    let resp = ureq::post("https://accounts.spotify.com/api/token")
        .timeout(Duration::from_secs(8))
        .send_form(&[
            ("client_id", auth.client_id.as_str()),
            ("grant_type", "refresh_token"),
            ("refresh_token", auth.refresh_token.as_str()),
        ]);
    if let Ok(r) = resp {
        if let Ok(v) = r.into_json::<serde_json::Value>() {
            if let Some(tok) = v["access_token"].as_str() {
                auth.access_token = tok.to_string();
                if let Some(rt) = v["refresh_token"].as_str() {
                    if !rt.is_empty() {
                        auth.refresh_token = rt.to_string();
                    }
                }
                let exp_sec = v["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60);
                auth.expires_at_ms = now_ms() + exp_sec * 1000;
                save_stored_auth(auth);
                return Some(auth.access_token.clone());
            }
        }
    }
    None
}

fn fetch_library(
    token: &str,
    sp_state: &Arc<Mutex<SpotifyState>>,
) {
    if let Ok(mut st) = sp_state.lock() {
        st.loading_library = true;
    }
    let bearer = format!("Bearer {}", token);
    let mut playlists = Vec::new();
    let mut recent = Vec::new();
    let mut err_msg = String::new();

    match ureq::get("https://api.spotify.com/v1/me/playlists?limit=15")
        .set("Authorization", &bearer)
        .timeout(Duration::from_secs(8))
        .call()
    {
        Ok(r) => {
            if let Ok(v) = r.into_json::<serde_json::Value>() {
                if let Some(arr) = v["items"].as_array() {
                    for p in arr {
                        let name = p["name"].as_str().unwrap_or("Untitled Playlist").to_string();
                        let uri = p["uri"].as_str().unwrap_or("").to_string();
                        if uri.is_empty() {
                            continue;
                        }
                        let total = p["tracks"]["total"]
                            .as_u64()
                            .or_else(|| p["items"]["total"].as_u64())
                            .unwrap_or(0) as u32;
                        playlists.push(SpotifyPlaylist { name, uri, total });
                    }
                }
            }
        }
        Err(ureq::Error::Status(code, r)) => {
            let body = r.into_string().unwrap_or_default();
            err_msg = describe_spotify_error(code, &body);
        }
        Err(_) => {}
    }

    match ureq::get("https://api.spotify.com/v1/me/player/recently-played?limit=15")
        .set("Authorization", &bearer)
        .timeout(Duration::from_secs(8))
        .call()
    {
        Ok(r) => {
            if let Ok(v) = r.into_json::<serde_json::Value>() {
                let mut seen = HashSet::new();
                if let Some(arr) = v["items"].as_array() {
                    for item in arr {
                        let t = &item["track"];
                        let uri = t["uri"].as_str().unwrap_or("").to_string();
                        if uri.is_empty() || !seen.insert(uri.clone()) {
                            continue;
                        }
                        let title = t["name"].as_str().unwrap_or("Unknown Track").to_string();
                        let artist = t["artists"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x["name"].as_str())
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or_default();
                        recent.push(SpotifyRecent { title, artist, uri });
                    }
                }
            }
        }
        Err(ureq::Error::Status(code, r)) => {
            if err_msg.is_empty() {
                let body = r.into_string().unwrap_or_default();
                err_msg = describe_spotify_error(code, &body);
            }
        }
        Err(_) => {}
    }

    if let Ok(mut st) = sp_state.lock() {
        st.loading_library = false;
        st.playlists = playlists;
        st.recent = recent;
        if !err_msg.is_empty() {
            st.api_error = err_msg;
        }
    }
}

fn play_spotify_uri(token: &str, uri: &str, is_context: bool) -> Result<(), String> {
    let bearer = format!("Bearer {}", token);
    let payload = if is_context {
        serde_json::json!({ "context_uri": uri })
    } else {
        serde_json::json!({ "uris": [uri] })
    };

    let call = |url: &str| {
        ureq::put(url)
            .set("Authorization", &bearer)
            .set("Content-Type", "application/json")
            .timeout(Duration::from_secs(6))
            .send_json(payload.clone())
    };

    match call("https://api.spotify.com/v1/me/player/play") {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(404, _)) => {
            // NO_ACTIVE_DEVICE recovery: find an available Spotify Connect device
            let dev_res = ureq::get("https://api.spotify.com/v1/me/player/devices")
                .set("Authorization", &bearer)
                .timeout(Duration::from_secs(6))
                .call();
            if let Ok(r) = dev_res {
                if let Ok(v) = r.into_json::<serde_json::Value>() {
                    if let Some(devs) = v["devices"].as_array() {
                        if let Some(dev_id) = devs
                            .iter()
                            .find(|d| !d["is_restricted"].as_bool().unwrap_or(false))
                            .and_then(|d| d["id"].as_str())
                        {
                            let url = format!(
                                "https://api.spotify.com/v1/me/player/play?device_id={}",
                                url_encode(dev_id)
                            );
                            return match call(&url) {
                                Ok(_) => Ok(()),
                                Err(ureq::Error::Status(code, r2)) => {
                                    Err(describe_spotify_error(code, &r2.into_string().unwrap_or_default()))
                                }
                                Err(e) => Err(format!("Spotify play failed: {}", e)),
                            };
                        }
                    }
                }
            }
            Err("Open Spotify on your PC or phone first (no active device).".to_string())
        }
        Err(ureq::Error::Status(403, _)) => {
            Err("Spotify Premium is required to start tracks remotely.".to_string())
        }
        Err(ureq::Error::Status(code, r)) => {
            Err(describe_spotify_error(code, &r.into_string().unwrap_or_default()))
        }
        Err(e) => Err(format!("Spotify play error: {}", e)),
    }
}

fn send_spotify_playback_cmd(token: &str, cmd: &SmtcCmd) -> bool {
    let bearer = format!("Bearer {}", token);
    match cmd {
        SmtcCmd::Next => ureq::post("https://api.spotify.com/v1/me/player/next")
            .set("Authorization", &bearer)
            .timeout(Duration::from_secs(4))
            .call()
            .is_ok(),
        SmtcCmd::Prev => ureq::post("https://api.spotify.com/v1/me/player/previous")
            .set("Authorization", &bearer)
            .timeout(Duration::from_secs(4))
            .call()
            .is_ok(),
        SmtcCmd::Seek(secs) => {
            let ms = (*secs * 1000.0).max(0.0) as u64;
            let url = format!("https://api.spotify.com/v1/me/player/seek?position_ms={}", ms);
            ureq::put(&url)
                .set("Authorization", &bearer)
                .timeout(Duration::from_secs(4))
                .call()
                .is_ok()
        }
        SmtcCmd::PlayPause => {
            let playing = match ureq::get("https://api.spotify.com/v1/me/player")
                .set("Authorization", &bearer)
                .timeout(Duration::from_secs(4))
                .call()
            {
                Ok(r) => r
                    .into_json::<serde_json::Value>()
                    .ok()
                    .and_then(|v| v["is_playing"].as_bool()),
                Err(_) => None,
            };
            let Some(is_playing) = playing else {
                return false;
            };
            let ep = if is_playing {
                "https://api.spotify.com/v1/me/player/pause"
            } else {
                "https://api.spotify.com/v1/me/player/play"
            };
            ureq::put(ep)
                .set("Authorization", &bearer)
                .set("Content-Length", "0")
                .timeout(Duration::from_secs(4))
                .call()
                .is_ok()
        }
    }
}

fn start_oauth_pkce(
    client_id: String,
    auth_slot: Arc<Mutex<StoredAuth>>,
    sp_state: Arc<Mutex<SpotifyState>>,
    cmd_self_tx: mpsc::Sender<SpotifyCmd>,
) {
    let clean_id = client_id.trim().to_string();
    if clean_id.is_empty() {
        if let Ok(mut st) = sp_state.lock() {
            st.api_error = "Paste your Spotify Client ID first.".to_string();
            st.oauth_pending = false;
        }
        return;
    }

    if let Ok(mut a) = auth_slot.lock() {
        a.client_id = clean_id.clone();
        save_stored_auth(&a);
    }
    if let Ok(mut st) = sp_state.lock() {
        st.client_id = clean_id.clone();
        st.oauth_pending = true;
        st.api_error.clear();
        st.status_text = "Waiting for browser login...".to_string();
    }

    let verifier = base64url_encode(&random_bytes(48));
    let challenge = base64url_encode(&sha256(verifier.as_bytes()));
    let state_token = base64url_encode(&random_bytes(16));

    let listener = match TcpListener::bind(("127.0.0.1", SPOTIFY_REDIRECT_PORT)) {
        Ok(l) => l,
        Err(e) => {
            if let Ok(mut st) = sp_state.lock() {
                st.oauth_pending = false;
                st.api_error = format!("Port {} busy: {}", SPOTIFY_REDIRECT_PORT, e);
                st.status_text = "Login Error".to_string();
            }
            return;
        }
    };
    let _ = listener.set_nonblocking(true);

    let scopes = "user-read-currently-playing user-read-playback-state user-modify-playback-state user-read-recently-played playlist-read-private playlist-read-collaborative";
    let auth_url = format!(
        "https://accounts.spotify.com/authorize?response_type=code&client_id={}&scope={}&redirect_uri={}&state={}&code_challenge_method=S256&code_challenge={}",
        url_encode(&clean_id),
        url_encode(scopes),
        url_encode(SPOTIFY_REDIRECT_URI),
        url_encode(&state_token),
        url_encode(&challenge),
    );
    open_browser_url(&auth_url);

    // Wait up to 3 minutes for the browser callback
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(180);
        let mut handled = false;
        while Instant::now() < deadline && !handled {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(4)));
                    let mut buf = [0u8; 4096];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first_line = req.lines().next().unwrap_or("");
                    let path = first_line.split_whitespace().nth(1).unwrap_or("/");
                    if !path.starts_with("/callback") {
                        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nNot found");
                        continue;
                    }
                    handled = true;
                    let query = path.splitn(2, '?').nth(1).unwrap_or("");
                    let code = parse_query_param(query, "code");
                    let err = parse_query_param(query, "error");
                    let ret_state = parse_query_param(query, "state");

                    if err.is_some() || code.is_none() || ret_state.as_deref() != Some(state_token.as_str()) {
                        let html = "<html><body style=\"background:#0b0c12;color:#fff;font-family:sans-serif;text-align:center;padding:60px;\"><h2>Spotify Login Cancelled</h2><p>You can close this tab and return to Cymatix.</p></body></html>";
                        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
                        let _ = stream.write_all(resp.as_bytes());
                        if let Ok(mut st) = sp_state.lock() {
                            st.oauth_pending = false;
                            st.status_text = "Login cancelled".to_string();
                        }
                        break;
                    }

                    let code_str = code.unwrap();
                    let tok_res = ureq::post("https://accounts.spotify.com/api/token")
                        .timeout(Duration::from_secs(10))
                        .send_form(&[
                            ("client_id", clean_id.as_str()),
                            ("grant_type", "authorization_code"),
                            ("code", code_str.as_str()),
                            ("redirect_uri", SPOTIFY_REDIRECT_URI),
                            ("code_verifier", verifier.as_str()),
                        ]);

                    match tok_res {
                        Ok(r) => {
                            if let Ok(v) = r.into_json::<serde_json::Value>() {
                                if let Some(tok) = v["access_token"].as_str() {
                                    let rtok = v["refresh_token"].as_str().unwrap_or("").to_string();
                                    let exp_sec = v["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60);
                                    if let Ok(mut a) = auth_slot.lock() {
                                        a.client_id = clean_id.clone();
                                        a.access_token = tok.to_string();
                                        a.refresh_token = rtok;
                                        a.expires_at_ms = now_ms() + exp_sec * 1000;
                                        save_stored_auth(&a);
                                    }
                                    if let Ok(mut st) = sp_state.lock() {
                                        st.connected = true;
                                        st.oauth_pending = false;
                                        st.api_error.clear();
                                        st.status_text = "Connected · Live Sync".to_string();
                                    }
                                    let _ = cmd_self_tx.send(SpotifyCmd::RefreshLibrary);
                                    let html = "<html><body style=\"background:#0b0c12;color:#1db954;font-family:sans-serif;text-align:center;padding:60px;\"><h2>Spotify Connected!</h2><p style=\"color:#ccc;\">Cymatix is now synced with your Spotify playlists, recent tracks, and live playback. You can close this tab.</p></body></html>";
                                    let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
                                    let _ = stream.write_all(resp.as_bytes());
                                    break;
                                }
                            }
                            let html = "<html><body style=\"background:#0b0c12;color:#ff5e3a;font-family:sans-serif;text-align:center;padding:60px;\"><h2>Token Exchange Failed</h2><p>Please double-check your Spotify Client ID and Redirect URI.</p></body></html>";
                            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
                            let _ = stream.write_all(resp.as_bytes());
                            if let Ok(mut st) = sp_state.lock() {
                                st.oauth_pending = false;
                                st.api_error = "Token exchange failed — verify Client ID & Redirect URI.".to_string();
                            }
                        }
                        Err(e) => {
                            let html = format!("<html><body style=\"background:#0b0c12;color:#ff5e3a;font-family:sans-serif;text-align:center;padding:60px;\"><h2>Token Error</h2><p>{}</p></body></html>", e);
                            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", html.len(), html);
                            let _ = stream.write_all(resp.as_bytes());
                            if let Ok(mut st) = sp_state.lock() {
                                st.oauth_pending = false;
                                st.api_error = format!("Token exchange error: {}", e);
                            }
                        }
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(80));
                }
                Err(_) => break,
            }
        }
        if !handled {
            if let Ok(mut st) = sp_state.lock() {
                if st.oauth_pending {
                    st.oauth_pending = false;
                    st.status_text = "Login timed out".to_string();
                }
            }
        }
    });
}

pub fn spawn_spotify_thread(
    shared_media: Arc<Mutex<MediaState>>,
    shared_sp: Arc<Mutex<SpotifyState>>,
    sp_rx: mpsc::Receiver<SpotifyCmd>,
    sp_self_tx: mpsc::Sender<SpotifyCmd>,
    smtc_fallback_tx: mpsc::Sender<SmtcCmd>,
) {
    thread::spawn(move || {
        let initial = load_stored_auth();
        let has_token = !initial.access_token.is_empty();
        if let Ok(mut st) = shared_sp.lock() {
            st.client_id = initial.client_id.clone();
            st.connected = has_token;
            st.status_text = if has_token {
                "Connected · Live Sync".to_string()
            } else {
                "Not Connected".to_string()
            };
        }
        let auth_slot = Arc::new(Mutex::new(initial));
        if has_token {
            let _ = sp_self_tx.send(SpotifyCmd::RefreshLibrary);
        }

        let mut last_poll = Instant::now() - Duration::from_secs(10);
        let mut backoff_until = Instant::now();
        let mut last_track_key = String::new();
        let mut cover_version: u64 = 50_000;

        loop {
            match sp_rx.recv_timeout(Duration::from_millis(120)) {
                Ok(SpotifyCmd::StartLogin(cid)) => {
                    backoff_until = Instant::now();
                    start_oauth_pkce(cid, Arc::clone(&auth_slot), Arc::clone(&shared_sp), sp_self_tx.clone());
                }
                Ok(SpotifyCmd::Disconnect) => {
                    if let Ok(mut a) = auth_slot.lock() {
                        a.access_token.clear();
                        a.refresh_token.clear();
                        a.expires_at_ms = 0;
                        save_stored_auth(&a);
                    }
                    if let Ok(mut st) = shared_sp.lock() {
                        st.connected = false;
                        st.oauth_pending = false;
                        st.api_error.clear();
                        st.status_text = "Not Connected".to_string();
                        st.playlists.clear();
                        st.recent.clear();
                        st.last_api_ok = None;
                    }
                }
                Ok(SpotifyCmd::RefreshLibrary) => {
                    let tok = auth_slot.lock().ok().and_then(|mut a| ensure_valid_token(&mut a));
                    if let Some(t) = tok {
                        let sp_c = Arc::clone(&shared_sp);
                        thread::spawn(move || fetch_library(&t, &sp_c));
                    }
                }
                Ok(SpotifyCmd::PlayUri { uri, is_context }) => {
                    let tok = auth_slot.lock().ok().and_then(|mut a| ensure_valid_token(&mut a));
                    if let Some(t) = tok {
                        let sp_c = Arc::clone(&shared_sp);
                        thread::spawn(move || {
                            if let Err(err) = play_spotify_uri(&t, &uri, is_context) {
                                if let Ok(mut st) = sp_c.lock() {
                                    st.api_error = err;
                                }
                            } else if let Ok(mut st) = sp_c.lock() {
                                st.api_error.clear();
                            }
                        });
                        last_poll = Instant::now() - Duration::from_secs(1);
                    }
                }
                Ok(SpotifyCmd::Playback(cmd)) => {
                    let tok = if Instant::now() >= backoff_until {
                        auth_slot.lock().ok().and_then(|mut a| ensure_valid_token(&mut a))
                    } else {
                        None
                    };
                    let ok = tok
                        .as_deref()
                        .map(|t| send_spotify_playback_cmd(t, &cmd))
                        .unwrap_or(false);
                    if !ok {
                        let _ = smtc_fallback_tx.send(cmd);
                    } else {
                        last_poll = Instant::now() - Duration::from_secs(1);
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }

            // Periodic live playback poll (every 1.2s when connected & not backed off)
            if last_poll.elapsed() < Duration::from_millis(1200) || Instant::now() < backoff_until {
                continue;
            }
            let tok = auth_slot.lock().ok().and_then(|mut a| ensure_valid_token(&mut a));
            let Some(token) = tok else {
                continue;
            };
            last_poll = Instant::now();
            let req_start = Instant::now();
            let bearer = format!("Bearer {}", token);
            match ureq::get("https://api.spotify.com/v1/me/player/currently-playing")
                .set("Authorization", &bearer)
                .timeout(Duration::from_secs(5))
                .call()
            {
                Ok(resp) => {
                    let status = resp.status();
                    if status == 204 {
                        if let Ok(mut st) = shared_sp.lock() {
                            st.connected = true;
                            st.api_error.clear();
                            st.status_text = "Connected · Nothing Playing".to_string();
                        }
                        continue;
                    }
                    let rtt = req_start.elapsed().as_secs_f64();
                    if let Ok(v) = resp.into_json::<serde_json::Value>() {
                        if v["item"].is_object() {
                            let item = &v["item"];
                            let title = item["name"].as_str().unwrap_or("").to_string();
                            let artist = item["artists"]
                                .as_array()
                                .map(|a| {
                                    a.iter()
                                        .filter_map(|x| x["name"].as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                })
                                .unwrap_or_default();
                            let album = item["album"]["name"].as_str().unwrap_or("").to_string();
                            let cover_url = item["album"]["images"]
                                .as_array()
                                .and_then(|a| a.first())
                                .and_then(|x| x["url"].as_str())
                                .unwrap_or("")
                                .to_string();
                            let is_playing = v["is_playing"].as_bool().unwrap_or(false);
                            let dur_sec = item["duration_ms"].as_f64().unwrap_or(0.0) / 1000.0;
                            let pos_sec = v["progress_ms"].as_f64().unwrap_or(0.0) / 1000.0
                                + if is_playing { rtt * 0.5 } else { 0.0 };

                            let track_key = format!("{}||{}", title, artist);
                            let changed = !title.is_empty() && track_key != last_track_key;
                            if changed {
                                last_track_key = track_key.clone();
                                cover_version += 1;
                            }

                            if let Ok(mut m) = shared_media.lock() {
                                let in_override = m
                                    .play_override_until
                                    .map(|t| Instant::now() < t)
                                    .unwrap_or(false);
                                m.active = true;
                                m.is_spotify = true;
                                m.spotify_api_active_until = Some(Instant::now() + Duration::from_secs(5));
                                if !in_override {
                                    m.is_playing = is_playing;
                                }
                                m.position = pos_sec;
                                m.duration = dur_sec;
                                m.last_sync = Instant::now();
                                if changed {
                                    m.title = title.clone();
                                    m.artist = artist.clone();
                                    m.album = album.clone();
                                    m.lyrics.clear();
                                    m.lyrics_synced = false;
                                    m.lyrics_loading = true;
                                    m.lyric_offset = 0.0;
                                }
                            }

                            if let Ok(mut st) = shared_sp.lock() {
                                st.connected = true;
                                st.api_error.clear();
                                st.status_text = "Connected · Live Sync".to_string();
                                st.last_api_ok = Some(Instant::now());
                            }

                            if changed {
                                // Async cover fetch from Spotify CDN
                                if !cover_url.is_empty() {
                                    let m_cov = Arc::clone(&shared_media);
                                    let ver = cover_version;
                                    thread::spawn(move || {
                                        if let Ok(r) = ureq::get(&cover_url).timeout(Duration::from_secs(8)).call() {
                                            let mut bytes = Vec::new();
                                            if r.into_reader().take(6 * 1024 * 1024).read_to_end(&mut bytes).is_ok() {
                                                if let Some(cov) = decode_cover_bytes(&bytes, ver) {
                                                    if let Ok(mut m) = m_cov.lock() {
                                                        m.cover = Some(cov);
                                                    }
                                                }
                                            }
                                        }
                                    });
                                }
                                // Async synced lyrics fetch
                                let m_lyr = Arc::clone(&shared_media);
                                let t_clone = title.clone();
                                let a_clone = artist.clone();
                                thread::spawn(move || {
                                    let found = fetch_lrclib(&t_clone, &a_clone);
                                    if let Ok(mut m) = m_lyr.lock() {
                                        if m.title == t_clone {
                                            m.lyrics_loading = false;
                                            if let Some((lines, synced)) = found {
                                                m.lyrics = lines;
                                                m.lyrics_synced = synced;
                                            }
                                        }
                                    }
                                });
                            }
                        }
                    }
                }
                Err(ureq::Error::Status(code, r)) => {
                    let body = r.into_string().unwrap_or_default();
                    let msg = describe_spotify_error(code, &body);
                    if code == 401 {
                        if let Ok(mut a) = auth_slot.lock() {
                            a.expires_at_ms = 0;
                        }
                        backoff_until = Instant::now() + Duration::from_secs(5);
                    } else if code == 403 {
                        backoff_until = Instant::now() + Duration::from_secs(60);
                    } else if code == 429 {
                        backoff_until = Instant::now() + Duration::from_secs(30);
                    } else {
                        backoff_until = Instant::now() + Duration::from_secs(10);
                    }
                    if let Ok(mut st) = shared_sp.lock() {
                        st.api_error = msg;
                        st.status_text = format!("Logged in · HTTP {}", code);
                    }
                }
                Err(_) => {
                    backoff_until = Instant::now() + Duration::from_secs(15);
                }
            }
        }
    });
}
