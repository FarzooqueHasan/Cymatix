const {
  app,
  BrowserWindow,
  Tray,
  Menu,
  ipcMain,
  globalShortcut,
  session,
  desktopCapturer,
  screen,
  nativeImage,
  shell
} = require('electron');
const path = require('path');
const fs = require('fs');
const http = require('http');
const https = require('https');
const crypto = require('crypto');
const { spawn, spawnSync } = require('child_process');

// Single-instance lock so duplicate hidden processes never lock the folder on Windows
const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
  process.exit(0);
}

// Allow Web Audio API AudioContext & loopback capture to start immediately on launch
app.commandLine.appendSwitch('autoplay-policy', 'no-user-gesture-required');
app.commandLine.appendSwitch('enable-features', 'AudioServiceOutOfProcess');

let mainWindow = null;
let tray = null;
let smtcProc = null;
let spotifyPollTimer = null;
let spotifyPollInFlight = false;
let lastSpotifyApiSuccessMs = 0;
let oauthServer = null;
let isClickThrough = false;
let widgetMode = 'desktop'; // 'desktop' | 'compact' | 'top' | 'fullscreen'
let lastTrackKey = '';
const lyricsCache = new Map();

const SMTC_CMD_PATH = path.join(app.getPath('userData'), 'smtc-cmd.txt');
const SPOTIFY_REDIRECT_PORT = 43821;
const SPOTIFY_REDIRECT_URI = `http://127.0.0.1:${SPOTIFY_REDIRECT_PORT}/callback`;
const SETTINGS_PATH = path.join(app.getPath('userData'), 'widget-settings.json');

let cachedSettings = null;
let quitting = false;

// ---------- Diagnostics: log file + live status the UI can show ----------
const LOG_PATH = path.join(app.getPath('userData'), 'cymatix.log');
const logTail = [];
const diag = {
  smtc: { running: false, stage: '', msgCount: 0, startedAt: 0, restarts: 0, exitCode: null, lastMsgAt: 0, lastActive: null, lastSig: '', lastApp: '', lastTitle: '', lastSessions: '', lastNote: '', lastError: '' },
  spotify: { endpoint: '', status: null, message: '', at: 0 },
  lyrics: { track: '', result: '', at: 0 }
};
try {
  if (fs.existsSync(LOG_PATH) && fs.statSync(LOG_PATH).size > 300000) fs.writeFileSync(LOG_PATH, '');
} catch (_) {}
function log(msg) {
  const line = `[${new Date().toISOString()}] ${msg}`;
  logTail.push(line);
  if (logTail.length > 200) logTail.shift();
  try { fs.appendFileSync(LOG_PATH, line + '\n'); } catch (_) {}
}
process.on('uncaughtException', (e) => log('uncaughtException: ' + (e && e.stack || e)));
process.on('unhandledRejection', (e) => log('unhandledRejection: ' + (e && e.stack || e)));

function loadSettings() {
  if (cachedSettings) return cachedSettings;
  try {
    if (fs.existsSync(SETTINGS_PATH)) {
      cachedSettings = JSON.parse(fs.readFileSync(SETTINGS_PATH, 'utf8'));
      return cachedSettings;
    }
  } catch (_) {}
  cachedSettings = {
    x: undefined,
    y: undefined,
    width: 1120,
    height: 700,
    widgetMode: 'desktop',
    openAtLogin: false,
    spotifyClientId: '',
    spotifyAccessToken: '',
    spotifyRefreshToken: '',
    spotifyExpiresAt: 0
  };
  return cachedSettings;
}

function saveSettings(partial) {
  const current = loadSettings();
  cachedSettings = { ...current, ...partial };
  try {
    fs.writeFileSync(SETTINGS_PATH, JSON.stringify(cachedSettings, null, 2));
  } catch (_) {}
  return cachedSettings;
}

const ASSETS_DIR = __dirname.includes('app.asar')
  ? path.join(__dirname.replace('app.asar', 'app.asar.unpacked'), 'assets')
  : path.join(__dirname, 'assets');
const ICON_ICO = path.join(ASSETS_DIR, 'icon.ico');
const ICON_PNG = path.join(ASSETS_DIR, 'icon.png');

function createTrayIcon() {
  // NOTE: Electron's nativeImage cannot render SVG, which is why the old tray icon was blank. Use the real .ico/.png.
  for (const f of [ICON_ICO, ICON_PNG]) {
    try {
      if (fs.existsSync(f)) {
        const img = nativeImage.createFromPath(f);
        if (!img.isEmpty()) return img;
      }
    } catch (_) {}
  }
  log('Tray icon file missing: ' + ICON_ICO);
  return nativeImage.createEmpty();
}

// =========================================================================
// HTTP / HTTPS Helper
// =========================================================================
function httpsRequest(urlStr, options = {}, bodyStr = null) {
  return new Promise((resolve, reject) => {
    const u = new URL(urlStr);
    const req = https.request({
      hostname: u.hostname,
      path: u.pathname + u.search,
      method: options.method || 'GET',
      headers: options.headers || {},
      timeout: options.timeout || 7000
    }, (res) => {
      let data = '';
      res.on('data', (c) => { data += c; });
      res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: data }));
    });
    req.on('error', reject);
    req.on('timeout', () => { req.destroy(); reject(new Error('Request timeout')); });
    if (bodyStr) req.write(bodyStr);
    req.end();
  });
}

// =========================================================================
// LRCLIB Synced Lyrics Fetcher (Free, Open, Zero API Key)
// =========================================================================
function parseLrc(lrcText) {
  if (!lrcText || typeof lrcText !== 'string') return [];
  const lines = [];
  const regex = /\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\]\s*(.*)/;
  for (const raw of lrcText.split(/\r?\n/)) {
    const m = raw.match(regex);
    if (!m) continue;
    const min = parseInt(m[1], 10);
    const sec = parseInt(m[2], 10);
    const msStr = (m[3] || '0').padEnd(3, '0').slice(0, 3);
    const time = min * 60 + sec + parseInt(msStr, 10) / 1000;
    const text = m[4].trim();
    if (text) lines.push({ time, text });
  }
  return lines.sort((a, b) => a.time - b.time);
}

function cleanTrackTitle(title) {
  return (title || '')
    // "Song - Remastered 2011", "Song - Radio Edit", "Song - Live at ..."
    .replace(/\s+-\s+(?:\d{4}\s+)?(?:remaster(?:ed)?|live|radio edit|single version|album version|deluxe|mono|stereo|version|from\b).*$/i, '')
    // "Song (feat. X)", "Song [Remastered]", "Song (Live)"
    .replace(/\s*[\(\[]\s*(?:feat\.?|ft\.?|featuring|with|remaster(?:ed)?|live|deluxe|radio edit|version|from\b).*$/i, '')
    .trim();
}

function normStr(v) {
  return (v || '').toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim();
}

// Pick the best LRCLIB candidate: prefer synced lyrics, closest duration, matching artist
function pickBestLyricsItem(items, artist, title, durationSec, contextNorm) {
  const a = normStr(artist);
  const t = normStr(title);
  let best = null;
  let bestScore = -Infinity;
  for (const it of items) {
    if (!it || it.instrumental) continue;
    if (!it.syncedLyrics && !it.plainLyrics) continue;
    let score = 0;
    if (it.syncedLyrics) score += 100;
    if (durationSec > 10 && typeof it.duration === 'number') {
      const diff = Math.abs(it.duration - durationSec);
      score += diff <= 2 ? 60 : diff <= 5 ? 25 : -Math.min(80, diff * 3);
    }
    if (a && normStr(it.artistName).includes(a)) score += 30;
    if (contextNorm && normStr(it.artistName) && contextNorm.includes(normStr(it.artistName))) score += 40;
    if (t && normStr(it.trackName) === t) score += 30;
    else if (t && normStr(it.trackName).includes(t)) score += 10;
    if (score > bestScore) { bestScore = score; best = it; }
  }
  return best;
}


// Does a LRCLIB candidate's track name plausibly match what is playing? (prevents showing the wrong song's lyrics)
function trackNameCompatible(candidateName, fullTitleNorm, segmentsNorm) {
  const n = normStr(candidateName);
  if (n.length < 3) return false;
  if (fullTitleNorm.includes(n)) return true;
  return (segmentsNorm || []).some((sg) => sg.length >= 3 && (sg === n || (sg.length >= 4 && n.includes(sg))));
}

// "Coke Studio Season 8| Tajdar-e-Haram| Atif Aslam" -> ["Tajdar-e-Haram", "Atif Aslam"]
function titleSegments(title) {
  const noise = /\b(official|season\s*\d+|episode\s*\d+|full\s+(song|video)|music\s+video|lyrics?|lyrical|visuali[sz]er|hd|4k|audio|video)\b/i;
  const stripped = (title || '').replace(/[\(\[][^\)\]]*[\)\]]/g, ' ');
  return stripped
    .split(/\s*(?:\||–|—|•|·|\s-\s|:)\s*/)
    .map((x) => x.trim())
    .filter((x) => x.length > 1 && !noise.test(x));
}

// Fallback for messy sources such as YouTube: search LRCLIB with pieces of the title
async function fuzzyLyricsSearch(channelArtist, title, durationSec, getJson) {
  const segs = titleSegments(title);
  if (!segs.length) return null;
  const fullNorm = normStr(title);
  const segsNorm = segs.map(normStr);
  const queries = [];
  for (const sg of segs) queries.push(sg);
  if (segs.length > 1) queries.push(segs.join(' '));
  if (channelArtist) for (const sg of segs.slice(0, 2)) queries.push(channelArtist + ' ' + sg);
  const seen = new Set();
  let tries = 0;
  for (const q of queries) {
    if (seen.has(q.toLowerCase())) continue;
    seen.add(q.toLowerCase());
    if (tries++ >= 6) break;
    const results = await getJson(`https://lrclib.net/api/search?q=${encodeURIComponent(q)}`);
    if (!Array.isArray(results)) continue;
    const ok = results.filter((it) => it && !it.instrumental && (it.syncedLyrics || it.plainLyrics) &&
      trackNameCompatible(it.trackName, fullNorm, segsNorm) &&
      !(durationSec > 10 && typeof it.duration === 'number' && Math.abs(it.duration - durationSec) > 45));
    const best = pickBestLyricsItem(ok, '', segs[0], durationSec, fullNorm);
    if (best) return best;
  }
  return null;
}

function lyricsPayloadFromItem(item) {
  if (!item) return null;
  if (item.syncedLyrics) {
    const lines = parseLrc(item.syncedLyrics);
    if (lines.length) return { synced: true, lines };
  }
  if (item.plainLyrics) {
    const lines = item.plainLyrics.split(/\r?\n/).map((t) => t.trim()).filter(Boolean).map((text) => ({ time: -1, text }));
    if (lines.length) return { synced: false, lines };
  }
  return null;
}

// Returns { lyrics, retryable }. retryable=true means "network/server problem, try again later".
async function fetchSyncedLyrics(artist, title, album, durationSec) {
  const key = `${artist}::${title}`.toLowerCase();
  if (lyricsCache.has(key)) return { lyrics: lyricsCache.get(key), retryable: false };

  const cleanTitle = cleanTrackTitle(title) || title;
  const cleanArtist = (artist || '').split(/[,&]/)[0].trim();
  const headers = { 'User-Agent': 'Cymatix/1.5 (personal desktop visualizer)' };
  let networkProblem = false;

  async function getJson(url) {
    try {
      const res = await httpsRequest(url, { headers });
      if (res.status === 200) return JSON.parse(res.body);
      if (res.status >= 500 || res.status === 429) networkProblem = true;
      return null;
    } catch (_) {
      networkProblem = true;
      return null;
    }
  }

  // 1) Exact match (LRCLIB wants artist + track + album + duration within ~2s)
  const getParams = new URLSearchParams({ artist_name: cleanArtist, track_name: cleanTitle });
  if (album) getParams.set('album_name', album);
  if (durationSec > 10 && durationSec < 3600) getParams.set('duration', String(Math.round(durationSec)));
  const exact = await getJson(`https://lrclib.net/api/get?${getParams.toString()}`);
  let payload = lyricsPayloadFromItem(exact && !Array.isArray(exact) && !exact.instrumental ? exact : null);

  // 2) Fuzzy search, scored by duration / artist / title
  if (!payload) {
    const sp = new URLSearchParams({ track_name: cleanTitle });
    if (cleanArtist) sp.set('artist_name', cleanArtist);
    let results = await getJson(`https://lrclib.net/api/search?${sp.toString()}`);
    if (!Array.isArray(results) || results.length === 0) {
      results = await getJson(`https://lrclib.net/api/search?q=${encodeURIComponent((cleanArtist + ' ' + cleanTitle).trim())}`);
    }
    if (Array.isArray(results) && results.length) {
      const fullNorm = normStr(title);
      const compat = results.filter((it) => it && trackNameCompatible(it.trackName, fullNorm, [normStr(cleanTitle)]));
      payload = lyricsPayloadFromItem(pickBestLyricsItem(compat, cleanArtist, cleanTitle, durationSec, fullNorm));
    }
  }

  // 3) Messy titles (YouTube etc.): search with pieces of the title
  if (!payload) {
    payload = lyricsPayloadFromItem(await fuzzyLyricsSearch(cleanArtist, title, durationSec, getJson));
  }

  if (payload) {
    lyricsCache.set(key, payload);
    return { lyrics: payload, retryable: false };
  }
  if (networkProblem) return { lyrics: null, retryable: true };   // don't cache failures caused by the network
  lyricsCache.set(key, null);                                       // genuinely no lyrics on LRCLIB
  return { lyrics: null, retryable: false };
}

let lyricsRetryAt = 0;

async function handleTrackLyrics(artist, title, album, durationSec) {
  if (!title) return;
  const trackKey = `${artist}::${title}`.toLowerCase();
  const isNewTrack = trackKey !== lastTrackKey;
  if (!isNewTrack && Date.now() < lyricsRetryAt) return;
  if (!isNewTrack && lyricsRetryAt === 0) return;

  lastTrackKey = trackKey;
  lyricsRetryAt = 0;

  // Clear the previous song's lyrics straight away instead of showing them while we fetch
  if (isNewTrack && mainWindow && !mainWindow.isDestroyed()) {
    mainWindow.webContents.send('lyrics:update', { title, artist, lyrics: null, loading: true });
  }

  const { lyrics, retryable } = await fetchSyncedLyrics(artist || '', title, album || '', durationSec || 0);
  if (trackKey !== lastTrackKey) return; // track changed while fetching
  diag.lyrics = { track: `${artist} - ${title}`, result: lyrics ? (lyrics.synced ? `synced (${lyrics.lines.length} lines)` : `plain only (${lyrics.lines.length} lines)`) : (retryable ? 'network problem, retrying' : 'not found on LRCLIB'), at: Date.now() };
  log('Lyrics ' + diag.lyrics.track + ' -> ' + diag.lyrics.result);
  if (retryable) lyricsRetryAt = Date.now() + 15000;
  if (mainWindow && !mainWindow.isDestroyed()) {
    mainWindow.webContents.send('lyrics:update', { title, artist, lyrics });
  }
}


// =========================================================================
// Album-cover fallback: when Windows provides no artwork, look it up on Deezer / iTunes (no API key)
// =========================================================================
function httpsBinary(urlStr, redirects = 2) {
  return new Promise((resolve, reject) => {
    const u = new URL(urlStr);
    const req = https.request({
      hostname: u.hostname,
      path: u.pathname + u.search,
      method: 'GET',
      headers: { 'User-Agent': 'Cymatix/1.5' },
      timeout: 8000
    }, (res) => {
      if ([301, 302, 303, 307, 308].includes(res.statusCode) && res.headers.location && redirects > 0) {
        res.resume();
        resolve(httpsBinary(new URL(res.headers.location, urlStr).toString(), redirects - 1));
        return;
      }
      const chunks = [];
      let size = 0;
      res.on('data', (c) => {
        size += c.length;
        if (size > 3000000) { req.destroy(new Error('image too large')); return; }
        chunks.push(c);
      });
      res.on('end', () => resolve({ status: res.statusCode, type: res.headers['content-type'] || 'image/jpeg', body: Buffer.concat(chunks) }));
    });
    req.on('error', reject);
    req.on('timeout', () => { req.destroy(); reject(new Error('Request timeout')); });
    req.end();
  });
}

// Returns { data: 'data:image/...;base64,...' | '', retryable }
async function fetchWebCover(artist, title) {
  const cleanTitle = cleanTrackTitle(title) || title;
  const cleanArtist = (artist || '').split(/[,&|]/)[0].trim();
  const fullNorm = normStr((artist || '') + ' ' + title);
  const titleNorm = normStr(title);
  const segs = titleSegments(title);
  const segsNorm = segs.map(normStr).concat([normStr(cleanTitle)]);
  const queries = [];
  const addQ = (q) => { if (q && !queries.includes(q)) queries.push(q); };
  if (cleanArtist) addQ(`${cleanArtist} ${cleanTitle}`);
  addQ(cleanTitle);
  for (const sg of segs.slice(0, 3)) addQ(sg);

  let networkProblem = false;
  const getJson = async (url) => {
    try {
      const r = await httpsRequest(url, { headers: { 'User-Agent': 'Cymatix/1.5' } });
      if (r.status === 200) return JSON.parse(r.body);
      if (r.status >= 500 || r.status === 429) networkProblem = true;
    } catch (_) { networkProblem = true; }
    return null;
  };
  const artistBonus = (name) => (name && fullNorm.includes(normStr(name)) ? 1 : 0);

  let imgUrl = '';
  for (const q of queries.slice(0, 4)) {
    // 1) Deezer
    const dz = await getJson('https://api.deezer.com/search?limit=8&q=' + encodeURIComponent(q));
    const dzItems = (dz && Array.isArray(dz.data) ? dz.data : [])
      .filter((it) => it && it.album && (it.album.cover_xl || it.album.cover_big) && trackNameCompatible(it.title, titleNorm, segsNorm))
      .sort((a, b) => artistBonus(b.artist && b.artist.name) - artistBonus(a.artist && a.artist.name));
    if (dzItems.length) { imgUrl = dzItems[0].album.cover_big || dzItems[0].album.cover_xl; break; }

    // 2) iTunes
    const it = await getJson('https://itunes.apple.com/search?entity=song&limit=8&term=' + encodeURIComponent(q));
    const itItems = (it && Array.isArray(it.results) ? it.results : [])
      .filter((r) => r && r.artworkUrl100 && trackNameCompatible(r.trackName, titleNorm, segsNorm))
      .sort((a, b) => artistBonus(b.artistName) - artistBonus(a.artistName));
    if (itItems.length) { imgUrl = itItems[0].artworkUrl100.replace(/\/\d+x\d+bb\./, '/600x600bb.'); break; }
  }

  if (!imgUrl) return { data: '', retryable: networkProblem };
  try {
    const img = await httpsBinary(imgUrl);
    if (img.status === 200 && img.body.length > 500) {
      const type = /^image\//.test(img.type) ? img.type.split(';')[0] : 'image/jpeg';
      return { data: `data:${type};base64,${img.body.toString('base64')}`, retryable: false };
    }
  } catch (e) {
    log('Cover download failed: ' + e.message);
    return { data: '', retryable: true };
  }
  return { data: '', retryable: false };
}

const coverState = new Map(); // key -> { s: 'smtc'|'pending'|'web'|'none', t, data }
let lastCoverSentKey = '';

function sendCover(key, data) {
  lastCoverSentKey = key;
  if (mainWindow && !mainWindow.isDestroyed()) mainWindow.webContents.send('media:cover', { key, cover: data });
}

function handleTrackCover(media) {
  if (!media || !media.active || !media.title) return;
  const key = media.title + '|' + (media.artist || '');
  if (media.cover) { coverState.set(key, { s: 'smtc', t: Date.now() }); return; }
  const st = coverState.get(key);
  if (st && st.s === 'smtc') return;
  if (st && st.s === 'web') { if (lastCoverSentKey !== key) sendCover(key, st.data); return; }
  if (st && st.s === 'pending') return;
  if (st && st.s === 'none' && Date.now() - st.t < 60000) return;

  coverState.set(key, { s: 'pending', t: Date.now() });
  // give Windows a few seconds to supply its own artwork first
  setTimeout(async () => {
    const cur = coverState.get(key);
    if (cur && cur.s === 'smtc') return;
    let res = { data: '', retryable: false };
    try { res = await fetchWebCover(media.artist, media.title); } catch (e) { log('Cover lookup error: ' + e.message); res.retryable = true; }
    const after = coverState.get(key);
    if (after && after.s === 'smtc') return;
    if (res.data) {
      coverState.set(key, { s: 'web', t: Date.now(), data: res.data });
      log(`Cover for "${media.title}" found on the web`);
      if (lastTrackKeyForCover() === key) sendCover(key, res.data);
    } else {
      coverState.set(key, { s: 'none', t: res.retryable ? Date.now() - 45000 : Date.now() });
      log(`No cover found for "${media.title}"${res.retryable ? ' (network problem, will retry)' : ''}`);
    }
  }, 3000);
}

let currentMediaKey = '';
function lastTrackKeyForCover() { return currentMediaKey; }

// =========================================================================
// Spotify OAuth 2.0 PKCE Login via Chrome + Playback + Recent Playlists
// =========================================================================
function base64UrlEncode(buf) {
  return buf.toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

let spotifyApiError = '';
let spotifyBackoffUntil = 0;
let spotifyLastStatus = {};
let spotifyLastErrLog = { msg: '', at: 0 };

function describeSpotifyError(status, body) {
  let detail = '';
  try {
    const j = JSON.parse(body);
    detail = (j.error && (j.error.message || (typeof j.error === 'string' ? j.error : ''))) || j.error_description || '';
  } catch (_) {}
  if (status === 401) return 'Spotify rejected the login token. Press Disconnect, then log in again.';
  if (status === 403) {
    if (/premium/i.test(detail)) {
      return 'Spotify blocked the API: since March 2026 the account that CREATED the developer app must have Premium. Windows media sync is used instead (no login needed).';
    }
    return 'Spotify returned 403' + (detail ? ' (' + detail + ')' : '') +
      '. Usual causes: the app owner has no Premium (2026 rule), or your account is not added under User Management in the Spotify dashboard. Windows media sync is used instead.';
  }
  if (status === 429) return 'Spotify rate limit hit; slowing down.';
  return `Spotify API HTTP ${status}` + (detail ? ' (' + detail + ')' : '');
}

function pushSpotifyStatus() {
  if (!mainWindow || mainWindow.isDestroyed()) return;
  const st = loadSettings();
  mainWindow.webContents.send('spotify:status', {
    connected: Boolean(st.spotifyAccessToken),
    clientId: st.spotifyClientId || '',
    redirectUri: SPOTIFY_REDIRECT_URI,
    apiError: spotifyApiError
  });
}

function noteSpotifyStatus(endpoint, status, body) {
  const ok = status === 200 || status === 204;
  const msg = ok ? '' : describeSpotifyError(status, body);
  spotifyLastStatus = spotifyLastStatus || {};
  if (spotifyLastStatus[endpoint] !== status) {
    spotifyLastStatus[endpoint] = status;
    log(`Spotify ${endpoint} -> HTTP ${status}${msg ? ' :: ' + msg : ''}${!ok && body ? ' :: ' + String(body).slice(0, 200) : ''}`);
  }
  diag.spotify = { endpoint, status, message: msg || (status === 204 ? 'Connected; Spotify reports nothing playing right now' : 'OK'), at: Date.now() };
  if (!ok) {
    if (status === 401) saveSettings({ spotifyExpiresAt: 0 });
    else spotifyBackoffUntil = Date.now() + (status === 429 ? 30000 : status === 403 ? 60000 : 10000);
  }
  if (msg !== spotifyApiError && (ok || endpoint === 'currently-playing')) {
    spotifyApiError = msg;
    pushSpotifyStatus();
  }
}

async function startSpotifyOAuth(clientId) {
  const cleanId = (clientId || '').trim();
  if (!cleanId) return { ok: false, error: 'Please enter your Spotify Client ID first.' };

  saveSettings({ spotifyClientId: cleanId });

  const verifier = base64UrlEncode(crypto.randomBytes(48));
  const challenge = base64UrlEncode(crypto.createHash('sha256').update(verifier).digest());
  const stateToken = base64UrlEncode(crypto.randomBytes(16));

  if (oauthServer) {
    try { oauthServer.close(); } catch (_) {}
    oauthServer = null;
  }

  return new Promise((resolve) => {
    oauthServer = http.createServer(async (req, res) => {
      const u = new URL(req.url, `http://127.0.0.1:${SPOTIFY_REDIRECT_PORT}`);
      if (u.pathname !== '/callback') {
        res.writeHead(404);
        res.end('Not found');
        return;
      }

      const code = u.searchParams.get('code');
      const err = u.searchParams.get('error');
      const returnedState = u.searchParams.get('state');

      if (err || !code || returnedState !== stateToken) {
        res.writeHead(200, { 'Content-Type': 'text/html' });
        res.end('<html><body style="background:#0b0c12;color:#fff;font-family:sans-serif;text-align:center;padding:60px;"><h2>Spotify Login Cancelled</h2><p>You can close this tab and return to Cymatix.</p></body></html>');
        try { oauthServer.close(); } catch (_) {}
        return;
      }

      try {
        const body = new URLSearchParams({
          client_id: cleanId,
          grant_type: 'authorization_code',
          code,
          redirect_uri: SPOTIFY_REDIRECT_URI,
          code_verifier: verifier
        }).toString();

        const tokenRes = await httpsRequest('https://accounts.spotify.com/api/token', {
          method: 'POST',
          headers: {
            'Content-Type': 'application/x-www-form-urlencoded',
            'Content-Length': Buffer.byteLength(body)
          }
        }, body);

        const data = JSON.parse(tokenRes.body);
        if (data.access_token) {
          saveSettings({
            spotifyAccessToken: data.access_token,
            spotifyRefreshToken: data.refresh_token || '',
            spotifyExpiresAt: Date.now() + ((data.expires_in || 3600) - 60) * 1000
          });
          spotifyApiError = '';
          spotifyBackoffUntil = 0;
          log('Spotify login OK; token stored');
          startSpotifyPolling();
          if (mainWindow && !mainWindow.isDestroyed()) {
            mainWindow.webContents.send('spotify:status', {
              connected: true,
              clientId: cleanId,
              redirectUri: SPOTIFY_REDIRECT_URI
            });
          }
          res.writeHead(200, { 'Content-Type': 'text/html' });
          res.end('<html><body style="background:#0b0c12;color:#1db954;font-family:sans-serif;text-align:center;padding:60px;"><h2>Spotify Connected!</h2><p style="color:#ccc;">Cymatix is now synced with your Spotify playlists, recent tracks, and live lyrics. You can close this tab.</p></body></html>');
        } else {
          res.writeHead(200, { 'Content-Type': 'text/html' });
          res.end(`<html><body style="background:#0b0c12;color:#ff5e3a;font-family:sans-serif;text-align:center;padding:60px;"><h2>Token Error</h2><p>${data.error_description || data.error || 'Unknown error'}</p></body></html>`);
        }
      } catch (e) {
        res.writeHead(500);
        res.end('Error exchanging Spotify token: ' + e.message);
      } finally {
        try { oauthServer.close(); } catch (_) {}
        oauthServer = null;
      }
    });

    oauthServer.on('error', (e) => {
      resolve({ ok: false, error: 'Could not open local callback port 43821: ' + e.message });
    });

    oauthServer.listen(SPOTIFY_REDIRECT_PORT, '127.0.0.1', () => {
      const scopes = [
        'user-read-currently-playing',
        'user-read-playback-state',
        'user-modify-playback-state',
        'user-read-recently-played',
        'playlist-read-private',
        'playlist-read-collaborative'
      ].join(' ');
      const authUrl = 'https://accounts.spotify.com/authorize?' + new URLSearchParams({
        response_type: 'code',
        client_id: cleanId,
        scope: scopes,
        redirect_uri: SPOTIFY_REDIRECT_URI,
        state: stateToken,
        code_challenge_method: 'S256',
        code_challenge: challenge
      }).toString();

      shell.openExternal(authUrl);
      resolve({ ok: true });
    });
  });
}

async function getValidSpotifyToken() {
  const s = loadSettings();
  if (!s.spotifyAccessToken) return null;
  if (Date.now() < (s.spotifyExpiresAt || 0)) return s.spotifyAccessToken;
  if (!s.spotifyRefreshToken || !s.spotifyClientId) return null;

  try {
    const body = new URLSearchParams({
      client_id: s.spotifyClientId,
      grant_type: 'refresh_token',
      refresh_token: s.spotifyRefreshToken
    }).toString();
    const res = await httpsRequest('https://accounts.spotify.com/api/token', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
        'Content-Length': Buffer.byteLength(body)
      }
    }, body);
    const data = JSON.parse(res.body);
    if (data.access_token) {
      saveSettings({
        spotifyAccessToken: data.access_token,
        spotifyRefreshToken: data.refresh_token || s.spotifyRefreshToken,
        spotifyExpiresAt: Date.now() + ((data.expires_in || 3600) - 60) * 1000
      });
      return data.access_token;
    }
  } catch (_) {}
  return null;
}

async function fetchSpotifyLibrary() {
  const token = await getValidSpotifyToken();
  if (!token) return { ok: false, playlists: [], recent: [] };

  const headers = { Authorization: `Bearer ${token}` };
  let playlists = [];
  let recent = [];

  try {
    const [plRes, recRes] = await Promise.all([
      httpsRequest('https://api.spotify.com/v1/me/playlists?limit=15', { headers }).catch(() => null),
      httpsRequest('https://api.spotify.com/v1/me/player/recently-played?limit=15', { headers }).catch(() => null)
    ]);

    if (plRes) noteSpotifyStatus('playlists', plRes.status, plRes.body);
    if (recRes) noteSpotifyStatus('recently-played', recRes.status, recRes.body);
    if (plRes && plRes.status === 200) {
      const json = JSON.parse(plRes.body);
      playlists = (json.items || []).filter(Boolean).map((p) => ({
        id: p.id,
        name: p.name || 'Untitled Playlist',
        uri: p.uri,
        cover: (p.images && p.images[0] && p.images[0].url) || '',
        total: (p.items && typeof p.items.total === 'number')
          ? p.items.total
          : (p.tracks && typeof p.tracks.total === 'number' ? p.tracks.total : 0)
      }));
    }

    if (recRes && recRes.status === 200) {
      const json = JSON.parse(recRes.body);
      const seen = new Set();
      for (const entry of (json.items || [])) {
        const t = entry && entry.track;
        if (!t || !t.uri || seen.has(t.uri)) continue;
        seen.add(t.uri);
        recent.push({
          id: t.id,
          title: t.name || 'Unknown Track',
          artist: (t.artists || []).map((a) => a.name).join(', '),
          uri: t.uri,
          cover: (t.album && t.album.images && t.album.images[0] && t.album.images[0].url) || '',
          duration: Math.round((t.duration_ms || 0) / 1000)
        });
      }
    }
  } catch (_) {}

  return { ok: true, playlists, recent };
}

async function playSpotifyUri(uri, isContext) {
  const token = await getValidSpotifyToken();
  if (!token) return { ok: false, error: 'Spotify not connected' };

  const payload = JSON.stringify(isContext ? { context_uri: uri } : { uris: [uri] });
  const headers = {
    Authorization: `Bearer ${token}`,
    'Content-Type': 'application/json',
    'Content-Length': Buffer.byteLength(payload)
  };

  try {
    let res = await httpsRequest('https://api.spotify.com/v1/me/player/play', { method: 'PUT', headers }, payload);

    // 404 NO_ACTIVE_DEVICE recovery: find an available Spotify Connect device and retry
    if (res.status === 404) {
      const devRes = await httpsRequest('https://api.spotify.com/v1/me/player/devices', {
        headers: { Authorization: `Bearer ${token}` }
      });
      if (devRes.status === 200) {
        const devs = (JSON.parse(devRes.body).devices || []).filter((d) => !d.is_restricted);
        if (devs.length > 0) {
          res = await httpsRequest(
            `https://api.spotify.com/v1/me/player/play?device_id=${encodeURIComponent(devs[0].id)}`,
            { method: 'PUT', headers },
            payload
          );
        } else {
          return { ok: false, error: 'Open Spotify on your PC or phone first (no active device)' };
        }
      }
    }

    if (res.status === 403) {
      return { ok: false, error: 'Spotify Premium is required to start tracks remotely (live display still works)' };
    }
    if (res.status === 204 || res.status === 200) {
      setTimeout(pollSpotifyOnce, 450);
      return { ok: true };
    }
    return { ok: false, error: `Spotify playback returned HTTP ${res.status}` };
  } catch (e) {
    return { ok: false, error: e.message };
  }
}

async function pollSpotifyOnce() {
  if (spotifyPollInFlight) return;
  if (Date.now() < spotifyBackoffUntil) return;
  spotifyPollInFlight = true;
  try {
    const token = await getValidSpotifyToken();
    if (!token) return;
    const reqStart = Date.now();
    const res = await httpsRequest('https://api.spotify.com/v1/me/player/currently-playing', {
      headers: { Authorization: `Bearer ${token}` }
    });
    const rttSec = (Date.now() - reqStart) / 1000;
    noteSpotifyStatus('currently-playing', res.status, res.body);
    if (res.status !== 200 || !res.body) return;

    const data = JSON.parse(res.body);
    if (!data || !data.item) return;

    lastSpotifyApiSuccessMs = Date.now();
    const item = data.item;
    const title = item.name || '';
    const artist = (item.artists || []).map((a) => a.name).join(', ');
    const album = item.album ? item.album.name : '';
    const cover = item.album && item.album.images && item.album.images[0] ? item.album.images[0].url : '';
    const posSec = (data.progress_ms || 0) / 1000 + (data.is_playing ? rttSec / 2 : 0);
    const durSec = (item.duration_ms || 0) / 1000;

    const media = {
      active: true,
      source: 'spotify-api',
      isSpotify: true,
      title,
      artist,
      album,
      isPlaying: Boolean(data.is_playing),
      position: posSec,
      duration: durSec,
      cover
    };

    if (mainWindow && !mainWindow.isDestroyed()) {
      mainWindow.webContents.send('media:update', media);
    }
    handleTrackLyrics(artist, title, album, durSec);
  } catch (e) {
    spotifyBackoffUntil = Date.now() + 15000; // offline / DNS trouble: don't hammer, don't flood the log
    if (e.message !== spotifyLastErrLog.msg || Date.now() - spotifyLastErrLog.at > 60000) {
      spotifyLastErrLog = { msg: e.message, at: Date.now() };
      log('Spotify poll error: ' + e.message + ' (retrying every 15s)');
    }
  } finally {
    spotifyPollInFlight = false;
  }
}

function startSpotifyPolling() {
  if (spotifyPollTimer) clearInterval(spotifyPollTimer);
  pollSpotifyOnce();
  spotifyPollTimer = setInterval(pollSpotifyOnce, 1200);
}

async function sendSpotifyApiCommand(cmd) {
  const token = await getValidSpotifyToken();
  if (!token) return false;
  const auth = { Authorization: `Bearer ${token}` };
  const good = (r) => r && (r.status === 200 || r.status === 202 || r.status === 204);
  try {
    let res;
    if (cmd === 'next') {
      res = await httpsRequest('https://api.spotify.com/v1/me/player/next', { method: 'POST', headers: auth });
    } else if (cmd === 'prev') {
      res = await httpsRequest('https://api.spotify.com/v1/me/player/previous', { method: 'POST', headers: auth });
    } else if (cmd === 'playpause') {
      const stateRes = await httpsRequest('https://api.spotify.com/v1/me/player', { headers: auth });
      if (stateRes.status !== 200) { log('Spotify player state -> HTTP ' + stateRes.status + ' (falling back to Windows media keys)'); return false; }
      const playing = Boolean(JSON.parse(stateRes.body).is_playing);
      res = await httpsRequest(`https://api.spotify.com/v1/me/player/${playing ? 'pause' : 'play'}`, { method: 'PUT', headers: { ...auth, 'Content-Length': 0 } });
    } else {
      return false;
    }
    if (!good(res)) {
      log(`Spotify command ${cmd} -> HTTP ${res && res.status} (falling back to Windows media keys)`);
      return false; // let the caller fall back to the Windows media session
    }
    setTimeout(pollSpotifyOnce, 350);
    return true;
  } catch (e) {
    log('Spotify command error: ' + e.message);
    return false;
  }
}

// =========================================================================
// Windows SMTC Native Bridge (With Clean Parent-PID Watchdog & Arbitration)
// =========================================================================
function killSmtcBridge() {
  if (!smtcProc || !smtcProc.pid) return;
  const pid = smtcProc.pid;
  smtcProc = null;
  if (process.platform === 'win32') {
    try {
      spawnSync('taskkill', ['/pid', String(pid), '/t', '/f'], { windowsHide: true });
    } catch (_) {}
  } else {
    try { process.kill(pid, 'SIGTERM'); } catch (_) {}
  }
}

function startSmtcBridge() {
  if (process.platform !== 'win32') { log('SMTC bridge skipped: not Windows'); return; }
  const unpackedPath = path.join(__dirname.replace('app.asar', 'app.asar.unpacked'), 'smtc_bridge.ps1');
  const scriptPath = fs.existsSync(unpackedPath) ? unpackedPath : path.join(__dirname, 'smtc_bridge.ps1');
  if (!fs.existsSync(scriptPath)) { log('SMTC bridge script missing: ' + scriptPath); return; }

  log('Starting SMTC bridge: ' + scriptPath);
  const useMta = diag.smtc.restarts % 2 === 1; // retries alternate STA / MTA in case the apartment mode matters
  const psArgs = [
    ...(useMta ? ['-Mta'] : []),
    '-NoProfile',
    '-ExecutionPolicy', 'Bypass',
    '-File', scriptPath,
    '-ParentPid', String(process.pid),
    '-CmdFile', SMTC_CMD_PATH
  ];
  log('Bridge mode: ' + (useMta ? 'MTA' : 'default (STA)'));
  const proc = spawn('powershell.exe', psArgs, { windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] });
  smtcProc = proc;
  diag.smtc.running = true;
  diag.smtc.exitCode = null;
  diag.smtc.msgCount = 0;
  diag.smtc.stage = 'process spawned';
  diag.smtc.startedAt = Date.now();

  // If the bridge prints nothing at all for 12 s it is hung: kill it so the exit handler retries
  setTimeout(() => {
    if (smtcProc === proc && diag.smtc.msgCount === 0 && !quitting) {
      log('SMTC bridge silent for 12s (stderr so far: ' + (diag.smtc.lastError || 'none') + ') -> restarting');
      diag.smtc.lastError = diag.smtc.lastError || 'bridge produced no output for 12s';
      try { spawnSync('taskkill', ['/pid', String(proc.pid), '/t', '/f'], { windowsHide: true }); } catch (_) {}
    }
  }, 12000);

  proc.on('error', (e) => {
    diag.smtc.running = false;
    diag.smtc.lastError = 'spawn failed: ' + e.message;
    log('SMTC bridge spawn error: ' + e.message);
  });

  let errBuf = '';
  proc.stderr.on('data', (c) => {
    errBuf += c.toString('utf8');
    if (errBuf.length > 4000) errBuf = errBuf.slice(-4000);
    diag.smtc.lastError = errBuf.trim().split(/\r?\n/).slice(-3).join(' / ');
    log('SMTC stderr: ' + c.toString('utf8').trim().slice(0, 400));
  });

  let buffer = '';
  proc.stdout.on('data', (chunk) => {
    buffer += chunk.toString('utf8');
    const lines = buffer.split(/\r?\n/);
    buffer = lines.pop() || '';

    for (const line of lines) {
      if (!line.trim()) continue;
      try {
        const media = JSON.parse(line);
        const d = diag.smtc;
        d.msgCount++;
        if (media.stage) { d.stage = media.stage; log('SMTC stage: ' + media.stage); continue; }
        const firstMsg = d.lastMsgAt === 0;
        d.lastMsgAt = Date.now();
        d.lastSessions = media.sessions || d.lastSessions;
        d.lastNote = media.note || '';
        if (media.error && media.error !== d.lastError) { d.lastError = media.error; log('SMTC error: ' + media.error); }
        const sig = media.active ? `${media.app}|${media.title}|${media.isPlaying}` : `inactive|${media.sessions || ''}|${media.note || ''}`;
        if (firstMsg || sig !== d.lastSig) {
          log(media.active
            ? `SMTC media: [${media.app}] "${media.title}" — ${media.artist} (${media.isPlaying ? 'playing' : 'paused'})`
            : `SMTC: no active media${media.sessions ? ' (sessions: ' + media.sessions + ')' : ''}${media.note ? ' — ' + media.note : ''}`);
          d.lastSig = sig;
        }
        d.lastActive = Boolean(media.active);
        if (media.active) { d.lastApp = media.app || ''; d.lastTitle = media.title || ''; }

        // Arbitration: if Spotify API returned a fresh 200 within the last 4s, ignore SMTC (including active:false)
        if (Date.now() - lastSpotifyApiSuccessMs < 4000) continue;

        if (mainWindow && !mainWindow.isDestroyed()) {
          mainWindow.webContents.send('media:update', media);
        }
        if (media.active && media.title) {
          currentMediaKey = media.title + '|' + (media.artist || '');
          handleTrackLyrics(media.artist || '', media.title, media.album || '', media.duration || 0);
          handleTrackCover(media);
        }
      } catch (e) {
        log('SMTC bad line: ' + line.slice(0, 120));
      }
    }
  });

  proc.on('exit', (code) => {
    diag.smtc.running = false;
    diag.smtc.exitCode = code;
    log('SMTC bridge exited with code ' + code);
    if (smtcProc === proc) smtcProc = null;
    if (!quitting && diag.smtc.restarts < 8) {
      diag.smtc.restarts++;
      setTimeout(() => { if (!quitting && !smtcProc) startSmtcBridge(); }, 2500);
    }
  });
}

function sendSmtcCommand(cmd) {
  if (!['playpause', 'next', 'prev'].includes(cmd)) return;
  try { fs.writeFileSync(SMTC_CMD_PATH, cmd); } catch (e) { log('Could not write SMTC command: ' + e.message); }
}

// =========================================================================
// Widget Window & System Tray
// =========================================================================
function applyWidgetMode(mode) {
  if (!mainWindow || mainWindow.isDestroyed()) return;
  widgetMode = mode;
  saveSettings({ widgetMode: mode });

  if (mode === 'fullscreen') {
    mainWindow.setAlwaysOnTop(false);
    mainWindow.setFullScreen(true);
  } else if (mode === 'compact') {
    mainWindow.setFullScreen(false);
    mainWindow.setAlwaysOnTop(true, 'floating');
    mainWindow.setSize(680, 440, true);
  } else if (mode === 'top') {
    mainWindow.setFullScreen(false);
    mainWindow.setAlwaysOnTop(true, 'floating');
  } else {
    mainWindow.setFullScreen(false);
    mainWindow.setAlwaysOnTop(false);
  }
  updateTrayMenu();
  mainWindow.webContents.send('widget:state', { widgetMode, isClickThrough });
}

function setClickThrough(enabled) {
  if (!mainWindow || mainWindow.isDestroyed()) return;
  isClickThrough = Boolean(enabled);
  mainWindow.setIgnoreMouseEvents(isClickThrough, { forward: true });
  updateTrayMenu();
  mainWindow.webContents.send('widget:state', { widgetMode, isClickThrough });
}

function updateTrayMenu() {
  if (!tray) return;
  const settings = loadSettings();
  const menu = Menu.buildFromTemplate([
    { label: 'Cymatix v1.5', enabled: false },
    { type: 'separator' },
    {
      label: mainWindow && mainWindow.isVisible() ? 'Hide Widget (Ctrl+Alt+M)' : 'Show Widget (Ctrl+Alt+M)',
      click: () => {
        if (!mainWindow) return;
        if (mainWindow.isVisible()) mainWindow.hide();
        else mainWindow.show();
        updateTrayMenu();
      }
    },
    { type: 'separator' },
    { label: 'Desktop Widget Mode', type: 'radio', checked: widgetMode === 'desktop', click: () => applyWidgetMode('desktop') },
    { label: 'Compact Floating Widget', type: 'radio', checked: widgetMode === 'compact', click: () => applyWidgetMode('compact') },
    { label: 'Always on Top', type: 'radio', checked: widgetMode === 'top', click: () => applyWidgetMode('top') },
    { label: 'Full-Screen Player (Ctrl+Alt+F)', type: 'radio', checked: widgetMode === 'fullscreen', click: () => applyWidgetMode('fullscreen') },
    { type: 'separator' },
    { label: 'Lock Click-Through (Ctrl+Alt+L)', type: 'checkbox', checked: isClickThrough, click: (i) => setClickThrough(i.checked) },
    {
      label: 'Launch at Windows Startup',
      type: 'checkbox',
      checked: Boolean(settings.openAtLogin),
      click: (item) => {
        app.setLoginItemSettings({ openAtLogin: item.checked });
        saveSettings({ openAtLogin: item.checked });
      }
    },
    { type: 'separator' },
    { label: 'Quit Cymatix', click: () => app.quit() }
  ]);
  tray.setContextMenu(menu);
}

function createWindow() {
  const settings = loadSettings();
  const primaryDisplay = screen.getPrimaryDisplay();
  const { width: sw, height: sh } = primaryDisplay.workAreaSize;

  mainWindow = new BrowserWindow({
    width: settings.width || Math.min(1120, Math.round(sw * 0.78)),
    height: settings.height || Math.min(700, Math.round(sh * 0.78)),
    x: settings.x,
    y: settings.y,
    transparent: true,
    frame: false,
    hasShadow: false,
    resizable: true,
    skipTaskbar: true,
    icon: fs.existsSync(ICON_ICO) ? ICON_ICO : undefined,
    backgroundColor: '#00000000',
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      backgroundThrottling: false
    }
  });

  // Official Electron 31+ zero-echo Windows WASAPI system audio loopback handler
  session.defaultSession.setDisplayMediaRequestHandler(async (_request, callback) => {
    try {
      const sources = await desktopCapturer.getSources({
        types: ['screen'],
        thumbnailSize: { width: 0, height: 0 }
      });
      if (!sources.length) return callback(null);
      callback({ video: sources[0], audio: 'loopback' });
    } catch (_) {
      callback(null);
    }
  });

  session.defaultSession.setPermissionRequestHandler((_wc, permission, callback) => {
    if (permission === 'media' || permission === 'audioCapture' || permission === 'display-capture') {
      callback(true);
    } else {
      callback(false);
    }
  });

  mainWindow.loadFile(path.join(__dirname, 'renderer', 'index.html'));

  mainWindow.webContents.on('did-finish-load', () => pushSpotifyStatus());

  mainWindow.on('moved', () => {
    if (!mainWindow || mainWindow.isFullScreen()) return;
    const [x, y] = mainWindow.getPosition();
    saveSettings({ x, y });
  });

  mainWindow.on('resized', () => {
    if (!mainWindow || mainWindow.isFullScreen()) return;
    const [width, height] = mainWindow.getSize();
    saveSettings({ width, height });
  });

  applyWidgetMode(settings.widgetMode || 'desktop');
}

app.on('second-instance', () => {
  if (mainWindow) {
    if (!mainWindow.isVisible()) mainWindow.show();
    mainWindow.focus();
  }
});

app.setAppUserModelId('com.fhasan.cymatix');

app.whenReady().then(() => {
  createWindow();

  tray = new Tray(createTrayIcon());
  tray.setToolTip('Cymatix — Sound Visualizer Widget');
  tray.on('click', () => {
    if (!mainWindow) return;
    if (mainWindow.isVisible()) mainWindow.focus();
    else mainWindow.show();
  });
  updateTrayMenu();

  globalShortcut.register('CommandOrControl+Alt+M', () => {
    if (!mainWindow) return;
    if (mainWindow.isVisible()) mainWindow.hide();
    else mainWindow.show();
    updateTrayMenu();
  });
  globalShortcut.register('CommandOrControl+Alt+F', () => {
    applyWidgetMode(widgetMode === 'fullscreen' ? 'desktop' : 'fullscreen');
  });
  const nudge = (delta) => { if (mainWindow && !mainWindow.isDestroyed()) mainWindow.webContents.send('lyrics:offset', { delta }); };
  for (const [acc, fn] of [
    ['CommandOrControl+Alt+,', () => nudge(-0.5)],
    ['CommandOrControl+Alt+.', () => nudge(0.5)],
    ['CommandOrControl+Alt+/', () => nudge(0)]
  ]) {
    if (!globalShortcut.register(acc, fn)) log('Could not register hotkey ' + acc);
  }
  globalShortcut.register('CommandOrControl+Alt+L', () => {
    setClickThrough(!isClickThrough);
  });

  log('Cymatix starting (electron ' + process.versions.electron + ', ' + process.platform + ')');
  startSmtcBridge();
  const s = loadSettings();
  if (s.spotifyAccessToken) startSpotifyPolling();
});

// IPC Handlers
ipcMain.handle('spotify:login', async (_evt, clientId) => startSpotifyOAuth(clientId));
ipcMain.handle('spotify:getLibrary', async () => fetchSpotifyLibrary());
ipcMain.handle('spotify:playUri', async (_evt, uri, isContext) => playSpotifyUri(uri, isContext));
ipcMain.handle('spotify:disconnect', async () => {
  if (spotifyPollTimer) clearInterval(spotifyPollTimer);
  lastSpotifyApiSuccessMs = 0;
  spotifyApiError = '';
  spotifyBackoffUntil = 0;
  spotifyLastStatus = {};
  diag.spotify = { endpoint: '', status: null, message: '', at: 0 };
  saveSettings({ spotifyAccessToken: '', spotifyRefreshToken: '', spotifyExpiresAt: 0 });
  if (mainWindow && !mainWindow.isDestroyed()) {
    const s = loadSettings();
    mainWindow.webContents.send('spotify:status', { connected: false, clientId: s.spotifyClientId || '', redirectUri: SPOTIFY_REDIRECT_URI });
  }
  return { ok: true };
});
ipcMain.on('shell:openExternal', (_evt, url) => {
  if (typeof url === 'string' && url.startsWith('https://')) shell.openExternal(url);
});

ipcMain.on('media:command', async (_evt, cmd) => {
  const apiWorking = Date.now() - lastSpotifyApiSuccessMs < 5000; // API has delivered a track in the last 5s
  if (apiWorking) {
    const ok = await sendSpotifyApiCommand(cmd);
    if (ok) return;
  }
  sendSmtcCommand(cmd);
});

ipcMain.handle('diag:get', async () => ({
  diag,
  logBridge: logTail.filter((l) => /SMTC|Bridge mode/.test(l)).slice(-10),
  log: logTail.filter((l) => !/SMTC|Bridge mode/.test(l)).slice(-6),
  logPath: LOG_PATH,
  spotifyConnected: Boolean(loadSettings().spotifyAccessToken),
  electron: process.versions.electron,
  windows: process.platform === 'win32' ? require('os').release() : process.platform
}));
ipcMain.on('diag:openLog', () => { try { shell.showItemInFolder(LOG_PATH); } catch (_) {} });
ipcMain.on('widget:setMode', (_evt, mode) => applyWidgetMode(mode));
ipcMain.on('widget:setClickThrough', (_evt, enabled) => setClickThrough(enabled));
ipcMain.on('widget:hide', () => { if (mainWindow) mainWindow.hide(); updateTrayMenu(); });
ipcMain.on('widget:quit', () => app.quit());

function cleanupAll() {
  quitting = true;
  globalShortcut.unregisterAll();
  if (spotifyPollTimer) { clearInterval(spotifyPollTimer); spotifyPollTimer = null; }
  if (oauthServer) { try { oauthServer.close(); } catch (_) {} oauthServer = null; }
  killSmtcBridge();
}

app.on('before-quit', cleanupAll);
app.on('will-quit', cleanupAll);

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
