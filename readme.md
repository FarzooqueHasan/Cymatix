# Cymatix

**Cymatix** (`com.fhasan.cymatix`) is an open-source, pure native Windows 10/11 sound visualizer and media studio built in **Rust** with **Direct3D 11 (HLSL SM 5.0)**, **DXGI Flip-Model**, **Direct2D 1.1**, **DirectWrite**, and **Win32**. It captures live Windows system audio, microphone input, or local audio files with zero echo and pairs real-time visualizers with reactive music objects, Verci Cinema lyrics, Lumn edge lighting, and Spotify Premium OAuth PKCE sync — all in a **\~2.4 MB** installer running at **\~65–75 MB RAM** (zero Electron, zero WebView2).

**Publisher / Author:** FHasan (TWIN)

**Repository:** [github.com/FarzooqueHasan/Cymatix](https://github.com/FarzooqueHasan/Cymatix)

**Latest Release:** `v4.4.0` (December 18, 2026)

**License:** MIT

## Architecture Evolution

| Generation | Versions | Stack | Installer Size | Typical RAM | 
| ----- | ----- | ----- | ----- | ----- | 
| **Gen 1 — Electron** | v1.0 – v1.7.2 | Electron + Chromium + HTML5 Canvas + PowerShell SMTC | \~78.2 MB | \~450–500 MB | 
| **Gen 2 — Rust + WebView2** | v2.0.0 – v3.2.0 | Rust (`tao` / `wry`) + Windows WebView2 + Native WASAPI & WinRT SMTC | \~2.6–3.0 MB | \~300–325 MB | 
| **Gen 3 — Pure Native Rust** | v4.0.0 – v4.4.0 | Rust + D3D11 HLSL + Direct2D 1.1 + DirectWrite + Win32 (No Browser Engine) | \~2.4 MB | \~65–75 MB | 

## Current Features (v4.4.0)

* **Multi-Source Live Audio Engine:**

  * **System (WASAPI Loopback):** Captures all live Windows desktop audio (Spotify, Chrome, YouTube, VLC, Discord, games) with zero virtual cables and zero echo.

  * **Mic (WASAPI Capture):** Hot-switchable live microphone input directly from the bottom-left media dock.

  * **Audio (Local File Playback):** Native Windows file picker (`MP3`, `WAV`, `M4A`, `FLAC`, `WMA`, `OGG`) with built-in playback, seeking, and queue support.

* **10 Real-Time Visualizers:** Solar Ring, Spectrum Bars, Plasma Orb, Fluid Wave, Waterfall, Oscilloscope, Particles, Matrix Grid, Retro Sun, and Aurora — driven by a 128-bin FFT with beat detection and shockwaves.

* **5 Reactive Music Objects:** None, Spinning Vinyl, Cymatix Cassette, Iridescent CD, and Neon Sign synced to live cover art and track metadata.

* **3-Tab Cymatix Studio Drawer (`S`):**

  * **Visuals:** Switch visualizers, music objects, and backgrounds (Cosmic Aurora, Album Blur, Void Dark).

  * **Tuning:** Live **BASS / MIDS / HIGHS** signal meter plus 5 real-time sliders (**Audio Intensity**, **Bar Density / Detail**, **Motion Smoothing**, **Glow Intensity**, and **Object Scale**).

  * **Scene:** 6 color themes (Solar Ember, Nebula, Aurora, Outrun Sunset, Cyber Cyan, Monochrome), Album Mood Sync, Normal Floating Lyrics, and Clock Widget toggles.

* **Verci Cinema Mode (`L`) & Constellation Lyrics (`K`):**

  * Fullscreen-ready lyric stage with **Card View** and **Full Bleed** layouts.

  * **Classic Word-by-Word** highlighted lyrics and **Constellation Mode** starry word nodes (22 px upcoming, 26 px sung, 38 px bold active).

  * Automatic time-synced lyrics fetched from [LRCLIB](https://www.google.com/search?q=https%3A%2F%2Flrclib.net%2F) with ±0.5 s timing offset controls.

* **Lumn Edge Lighting (`Shift+L`):** GPU-accelerated HLSL hollow-frame SDF border glow with 4 modes (Yellow Chase, Beat Pulse, RGB Chase, Beat + RGB), brightness/thickness/spread/speed sliders, Album Color Sync, Audio Reactive Pulse, and manual color swatches.

* **Spotify Premium Sync & Playlist Drawer:**

  * Zero-login automatic **Windows SMTC** detection for Spotify, Chrome, Edge, and VLC out of the box.

  * Optional native **OAuth 2.0 PKCE** login (`http://127.0.0.1:43821/callback`, no client secret required) unlocking live Web API track sync, playback remote control, **Spotify Lists**, and **Recent** tracks in the expandable **Playlist** drawer.

* **True Borderless Fullscreen (`F`) & System Tray:** True edge-to-edge monitor coverage above the taskbar with zero borders, Always-on-Top pinning (`P`), Clean Mode (`H`), per-monitor Windows DPI scaling, and system tray minimize/restore.

## Download & Installation

1. Download **`Cymatix-Native-Setup-4.4.0-Installer.zip`** and extract **`Cymatix-Native-Setup-4.4.0.exe`**.

2. Run the installer and confirm the publisher trust prompt:

   > *"Are you sure you want to trust FHasan (TWIN) with this installation?"*

3. Launch **Cymatix** from your Desktop or Start Menu. No administrator privileges are required; installs per-user under `%LOCALAPPDATA%\Programs\Cymatix` with a standard Windows uninstaller.

## Build from Source (v4.4.0 Pure Native Rust)

Requires **Rust** (stable toolchain) with either the `x86_64-pc-windows-msvc` or `x86_64-pc-windows-gnu` target, plus **NSIS** (`makensis`) to build the installer.

```
git clone https://github.com/FarzooqueHasan/Cymatix.git
cd cymatix_v4_native
cargo build --release
makensis -V2 installer.nsi

```

## Spotify Premium Sync Setup (Optional)

Automatic Windows **SMTC** mode works immediately with Spotify Free, Spotify Premium, Chrome, Edge, and VLC. To unlock **Spotify Playlists**, **Recently Played**, and Web API playback control:

1. Click **Spotify** in the top bar.

2. Open the [Spotify Developer Dashboard](https://www.google.com/search?q=https%3A%2F%2Fdeveloper.spotify.com%2Fdashboard), create an app, and add the Redirect URI:

   ```
   http://127.0.0.1:43821/callback
   
   ```

3. Paste your 32-character **Client ID** (using the **Paste** button or `Ctrl+V`) and click **Login with Spotify (Browser PKCE)**.

4. Credentials are stored locally in `%APPDATA%\Cymatix\spotify_auth.json` (previous Electron v1.7 `settings.json` configurations are auto-imported when present).

## Keyboard Shortcuts

| Shortcut | Action | 
| ----- | ----- | 
| `Space` | Play / Pause (Local Audio, Spotify API, or Windows SMTC) | 
| `Left` / `Right` | Previous / Next Track | 
| `S` | Open / Close Cymatix Studio Drawer | 
| `L` | Toggle Verci Cinema Mode | 
| `Shift + L` | Toggle Lumn Edge Lighting Panel | 
| `K` | Toggle Constellation Lyrics Mode | 
| `V` | Cycle Visualizer | 
| `1` – `9`, `0` | Jump Directly to Visualizers 1–10 | 
| `O` | Cycle Music Object (None, Vinyl, Cassette, CD, Neon) | 
| `B` | Cycle Background Mode (Cosmic, Album Blur, Void Dark) | 
| `T` or `C` | Cycle Color Theme | 
| `F` | Toggle True Borderless Fullscreen | 
| `H` | Toggle Clean Mode (Hide / Show UI & Signature) | 
| `P` | Toggle Always on Top | 
| `Esc` | Close Active Panel / Drawer or Exit Fullscreen | 

## Version History & Release Changelog

All timestamps are recorded in **IST (UTC+05:30)**.

### v4.4.0 — 2026-12-18 (02:32 IST)

* **Audio Sources & Playlist Drawer:** Added **Audio** (native Windows file picker + MCI playback for MP3/WAV/M4A/FLAC/WMA/OGG), **System** (WASAPI loopback), **Mic** (hot-switchable WASAPI microphone capture), and **Playlist** quick-action pills to the bottom-left media dock, plus an expandable **Playlist & Queue** drawer (**Spotify Lists**, **Recent**, **Local Audio**).

* **Studio Tuning Controls:** Upgraded the Studio Drawer to 3 tabs (**Visuals** | **Tuning** | **Scene**) with a live **BASS / MIDS / HIGHS** signal meter and 5 real-time sliders (**Audio Intensity**, **Bar Density / Detail**, **Motion Smoothing**, **Glow Intensity**, **Object Scale**).

* **True Borderless Fullscreen:** Rebuilt fullscreen toggling using native `Fullscreen::Borderless`, Win32 `rcMonitor` bounds, extended border stripping, DWM frame/corner suppression, `HWND_TOPMOST`, and immediate DXGI swapchain resizing.

* **Constellation Mode Typography:** Upgraded Constellation lyric words to 22 px upcoming, 26 px sung, and 38 px bold active with larger star nodes and wider glow halos.

### v4.3.0 — 2026-12-18 (02:14 IST)

* **Per-Monitor DPI Scaling & Typography Calibration:** Fixed Windows DPI scaling across Direct2D (`SetDpi(96.0 * dpi_scale)`), mouse hit-testing, and Lumn edge lighting shaders; calibrated all DirectWrite font sizes to match v3.2.0 proportions.

* **Native Spotify Premium Sync:** Implemented full native OAuth 2.0 PKCE (`src/spotify.rs`) on `http://127.0.0.1:43821/callback`, auto-import of prior v1.7 `settings.json`, Win32 clipboard Copy/Paste, live `/v1/me/player/currently-playing` polling, playlists/recent tracks, and Web API playback controls with automatic SMTC fallback.

### v4.2.0 — 2026-12-18 (01:55 IST)

* **Feature Parity & Core Fixes:** Restored Play/Pause controls in both Normal and Verci Cinema modes, fixed Lyrics rendering in Cinema and Constellation modes, added Normal-mode floating lyrics, Album Blur / Void backgrounds, and reactive Music Objects (Vinyl, Cassette, CD, Neon) in Normal mode.

### v4.1.0 — 2026-12-18 (01:37 IST)

* **UI & Visual Fidelity Overhaul:** Rebuilt glassmorphic UI chrome, visualizer shaders/geometry, Lumn edge lighting toggle/clear behavior, and Cinema layout to closely match the v3.2.0 aesthetic while staying around \~65 MB RAM.

### v4.0.0 — 2026-12-18 (01:20 IST)

* **Pure Native Rust Engine (Zero WebView2 / Zero Electron):** Replaced WebView2 with a 100% native Direct3D 11 + Direct2D 1.1 + DirectWrite + Win32 renderer, cutting memory footprint from \~325 MB down to \~64–75 MB and shrinking the installer to \~2.7 MB.

### v3.2.0 — 2026-12-18 (01:04 IST)

* **Polished Rust + WebView2 Reference Release:** Finalized Verci Cinema word-by-word & Constellation lyrics, Lumn edge lighting panel, Studio Drawer with signal meters & tuning sliders, System/Mic/Audio/Playlist dock actions, and Spotify Premium OAuth sync (\~3.0 MB installer).

### v3.1.0 — 2026-12-18 (00:46 IST)

* **Cinema & Lumn Refinements:** Improved Verci Cinema Card/Bleed transitions, Lumn beat-reactive edge lighting controls, and media dock responsiveness.

### v3.0.0 — 2026-12-18 (00:26 IST)

* **Rust + WebView2 Architecture Milestone:** Consolidated native Rust WASAPI loopback capture, WinRT SMTC media bridge, LRCLIB lyric engine, and WebView2 frontend into the v3.x series (\~2.98 MB installer).

### v2.3.0 — 2026-12-18 (00:14 IST)

* **Media Sync & UI Stability:** Refined WinRT SMTC polling, cover art decoding, and visualizer frame pacing in the Rust + WebView2 build.

### v2.2.0 — 2026-12-18 (00:01 IST)

* **Feature Restoration in Rust:** Brought Studio visualizers, music objects, and Lumn lighting controls up to parity with the Electron v1.7 feature set.

### v2.1.0 – v2.1.2 — 2026-12-17 (23:43 – 23:52 IST)

* **v2.1.2 (23:52 IST):** Improved WebView2 bridge reliability and NSIS packaging (\~2.90 MB installer).

* **v2.1.1 (23:47 IST):** Fixed startup window framing and asset bundling (\~2.63 MB installer).

* **v2.1.0 (23:43 IST):** Slimmed down Rust binary and installer footprint from 4.41 MB to 2.56 MB.

### v2.0.0 — 2026-12-17 (23:36 IST)

* **First Pure-Rust Backend Rewrite:** Migrated from Electron (\~78 MB installer) to Rust (`tao` / `wry`) with native WASAPI audio capture and native WinRT SMTC integration (\~4.41 MB installer).

### v1.7.0 – v1.7.2 — 2026-12-17 (21:53 – 22:58 IST)

* **v1.7.2 (22:58 IST):** Final Electron build refinements and stability fixes (\~78.17 MB installer).

* **v1.7.1 (22:43 IST):** Bug fixes for media sync, lyrics display, and settings persistence (\~78.20 MB installer).

* **v1.7.0 (21:53 IST):** Introduced expanded Verci Cinema Mode, Lumn edge lighting controls, and enhanced Spotify PKCE configuration in `settings.json` (\~78.19 MB installer).

### v1.6.0 — 2026-12-05 (19:07 – 21:03 IST)

* **Windows (`Cymatix-Setup-1.6.0.exe`, 21:03 IST):** Expanded Electron desktop studio features, backdrop sync, and media bridge reliability (\~78.21 MB installer).

* **macOS Zero-Electron (`Cymatix-macOS-ZeroElectron-v1.6.0.zip`, 19:07 IST):** Native lightweight macOS package removing Electron overhead (\~2.93 MB).

### v1.5.0 – v1.5.1 — 2026-12-05 (16:11 – 17:48 IST)

* **Windows (`Cymatix-Setup-1.5.0.exe`, 16:11 IST):** Official rebrand from Weyv Studio to **Cymatix** (`Publisher: FHasan (TWIN)`), custom multi-resolution cymatic resonance icon, bottom-right **Fhasan** signature overlay (hides with `H`), and NSIS pre-install trust confirmation dialog (\~78.18 MB installer).

* **macOS (`v1.5.0` at 17:30 IST; `v1.5.1` at 17:48 IST):** Initial macOS desktop builds and packaging fixes (\~2.95 MB).

* **Android (`Cymatix-Android-LockScreen-v1.5.0.zip`, 17:30 IST):** Companion Android lock-screen visualizer project package (\~904.7 KB).

### v1.4.0 — 2026-12-05 (15:58 IST)

* **Weyv Studio Widget (`Weyv-Studio-Widget-Setup-1.4.0.exe`, \~77.36 MB):** Fixed Music Objects (Vinyl, CD Player, Cassette, Neon Sign) and Album Aura backdrop to use live track metadata/cover art instead of demo placeholders; added `asarUnpack` for `smtc_bridge.ps1` and `assets/**/*`.

### v1.1.0 – v1.3.0 — 2026-12-04 to 2026-12-05

* **v1.3.0:** Replaced legacy SVG tray icon with multi-resolution `.ico`/`.png` icons, added `CREATE_DESKTOP_SHORTCUT.bat`, and added resilient Windows cover art retries with Deezer/iTunes fallback for YouTube tracks.

* **v1.1.0 – v1.2.1:** Rebuilt `smtc_bridge.ps1` with non-blocking file commands, WinRT timeouts, UTF-8 safety, and STA/MTA recovery; added SMTC fallback when Spotify API is unavailable, Diagnostics panel, and lyric offset hotkeys.

### v1.0.0 Prototype — 2026-12-04 (20:26 IST)

* **Initial Release (`weyv_sound_visualizer.html` & `Weyv-Studio-Windows-Widget.zip`):** First browser/widget prototype of the sound visualizer with real-time FFT visualizers and desktop widget shell.

## License

Released under the **MIT License** by **FHasan (TWIN)**. Contributions, bug reports, and pull requests are welcome at [github.com/FarzooqueHasan/Cymatix](https://github.com/FarzooqueHasan/Cymatix).