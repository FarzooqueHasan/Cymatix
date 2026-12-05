# Cymatix

[Release](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FFarzooqueHasan%2FCymatix%2Freleases%2Flatest)
[Platform](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FFarzooqueHasan%2FCymatix%2Freleases%2Flatest)
[License: MIT](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FFarzooqueHasan%2FCymatix%2Fblob%2Fmain%2FLICENSE)

**Cymatix** is an open-source, lightweight Windows 10/11 desktop sound visualizer widget built with Electron. It captures **all live Windows system audio** (Spotify, Chrome/YouTube, VLC, games, Discord) with zero echo and pairs real-time visualizers with reactive music objects, album-aura backdrops, and millisecond-synced lyrics.

---

## Features

- **All-Audio Windows Loopback (WASAPI):** Real-time FFT visualization for any audio playing through your default output device—no virtual audio cables and zero echo.
- **6 Live Visualizers:** Solar Ring, Spectrum Bars, Harmonic Orb, Fluid, Waterfall, and Scope with customizable color palettes.
- **Reactive Music Objects:** Spinning Vinyl, CD Player, **Cymatix C-60** Cassette, and Neon Sign synced automatically to live album cover art and track metadata.
- **Living Backdrops & Album Aura:** Dynamic blurred album-art aura that adapts on every track change, plus transparent desktop overlay mode.
- **Automatic Windows Media Sync (SMTC) + Optional Spotify Login:** Detects active media from Spotify, Chrome, Edge, and VLC out of the box and fetches time-synced lyrics from [LRCLIB](https://www.google.com/search?q=https%3A%2F%2Flrclib.net%2F). Optional Chrome OAuth PKCE login unlocks your Spotify playlists, recently played tracks, and remote playback controls.
- **One-Key Clean Mode:** Press `H` anytime to hide all controls, docks, and the bottom-right signature for a pure distraction-free visualizer.

---

## Download & Install (Recommended)

1. Download the latest **`Cymatix-Setup-1.5.0.exe`** from [GitHub Releases](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FFarzooqueHasan%2FCymatix%2Freleases%2Flatest).
2. Run the installer and confirm the trust prompt for **FHasan (TWIN)**.
3. Launch **Cymatix** from your Desktop or Start Menu—no administrator privileges required (installs per user under `%LOCALAPPDATA%\Programs\Cymatix` with a standard Windows uninstaller).

---

## Run or Build from Source

Requires [Node.js 18+ (LTS)](https://www.google.com/search?q=https%3A%2F%2Fnodejs.org%2F) on Windows 10/11.

```powershell
git clone https://github.com/FarzooqueHasan/Cymatix.git
cd Cymatix
npm install
npm start
```

### Included Windows Helper Scripts
- **`RUN_WIDGET.bat`** — Installs dependencies on first run and launches Cymatix cleanly without leaving a console window open.
- **`CREATE_DESKTOP_SHORTCUT.bat`** — Creates Desktop and Start Menu shortcuts pointing directly to Cymatix with its custom icon.
- **`BUILD_WINDOWS_INSTALLER.bat`** — Builds a standalone Windows NSIS installer and portable `.exe` into `dist/`.
- **`TEST_MEDIA_BRIDGE.bat`** — Prints raw JSON output from the Windows SMTC media bridge for quick diagnostics.
- **`UNINSTALL_CLEANUP.bat`** — Stops any running processes and cleans up shortcuts, startup entries, and local settings.

---

## Spotify & Synced Lyrics Setup

### Zero-Login Mode (Works on Spotify Free & Premium)
If the **Spotify desktop app** (or Spotify/YouTube in Chrome or Edge) is playing, Windows automatically sends the track title, artist, album art, and playback position to Cymatix via **SMTC**. Cymatix then fetches time-synced lyrics from LRCLIB automatically—no API key or login needed.

> **Note on Spotify's 2026 developer policy:** A Spotify Developer App now requires the app creator's account to have an active **Spotify Premium** subscription and is limited to 5 authorized users. If you're on Spotify Free, skip API login—the automatic SMTC mode above works without restrictions.

### Optional: Connect Spotify via Chrome (OAuth PKCE)
To browse your Spotify playlists and recently played tracks directly inside the dock:
1. Open **Cymatix → Spotify** tab (or click **Connect** in the bottom-left dock).
2. Open the [Spotify Developer Dashboard](https://www.google.com/search?q=https%3A%2F%2Fdeveloper.spotify.com%2Fdashboard), create an app, and add this Redirect URI:
   ```text
   http://127.0.0.1:43821/callback
   ```
3. Paste your **Client ID** into Cymatix and click **Login with Spotify (Chrome)**.
4. Approve access in Chrome to sync your playlists, recently played tracks, high-res cover art, and live lyrics.

---

## Keyboard Shortcuts & Global Hotkeys

| Shortcut | Action |
| :--- | :--- |
| `H` | Toggle Clean Mode (hide/show controls, docks, and signature) |
| `D` | Open / Close the Cymatix Studio drawer |
| `Ctrl + Alt + M` | Global: Show / Hide Cymatix |
| `Ctrl + Alt + F` | Global: Toggle Full-Screen |
| `Ctrl + Alt + L` | Global: Lock / Unlock Click-Through |
| `Ctrl + Alt + ,` / `.` | Global: Shift lyrics ±0.5 s (`Ctrl + Alt + /` resets) |

---

## Troubleshooting

- **Check Diagnostics first:** Open **Cymatix → Spotify → Diagnostics** to inspect the Windows media bridge, active SMTC session, Spotify API status, and system audio capture. Click **Copy report** when opening an issue. Runtime logs are saved to `%APPDATA%\cymatix\cymatix.log`.
- **Test the media bridge directly:** Run `TEST_MEDIA_BRIDGE.bat` while playing a song; you should see track JSON within a few seconds.
- **Visualizer is flat:** Click **System** in the bottom dock and verify audio is playing through your default Windows output device.
- **Lyrics slightly early or late:** Use `Ctrl + Alt + ,` / `Ctrl + Alt + .` to nudge timing, or pause and resume once to re-sync Windows playback position.
- **No lyrics shown:** Cymatix intentionally leaves the lyric area clean instead of showing placeholder text when LRCLIB has no match for a track.

---

## Changelog

### v1.5.0
- Rebranded to **Cymatix** across UI, tray, window, shortcuts, and installer metadata (`Publisher: FHasan (TWIN)`).
- Added a custom multi-resolution cymatic resonance icon (`assets/icon.ico` & `assets/icon.png`) resolved cleanly from `app.asar.unpacked`.
- Added the **Fhasan** artistic signature overlay in the bottom right that hides automatically with controls (`H`).
- Added a pre-install trust confirmation dialog in the Windows NSIS installer.

### v1.4.0
- Fixed **Music Objects** (Vinyl, CD Player, Cassette, Neon Sign) showing demo cover art/metadata instead of the active live track.
- Fixed **Album Aura** living backdrop using the demo cover instead of the live cover shown in Solar Ring.
- Added `asarUnpack` for `smtc_bridge.ps1` and `assets/**/*` so the packaged `.exe` launches the Windows media bridge reliably.

### v1.3.0
- Replaced legacy SVG tray icon with real `.ico`/`.png` icons for Windows taskbar, tray, shortcuts, and installer.
- Added `CREATE_DESKTOP_SHORTCUT.bat` for direct Desktop and Start Menu launch.
- Added resilient Windows cover art retries plus automatic Deezer/iTunes cover lookup fallback for YouTube tracks.

### v1.2.1 – v1.1.0
- Fixed media controls falling back cleanly to SMTC when the Spotify API is unavailable; improved YouTube title parsing and lyric matching.
- Rebuilt `smtc_bridge.ps1` with non-blocking file commands, WinRT timeouts, UTF-8 safety, and automatic STA/MTA recovery.
- Added in-app Diagnostics panel, lyric offset hotkeys, and Spotify API backoff handling.

---

## License

Released under the **MIT License** by **FHasan (TWIN)**. Contributions, bug reports, and pull requests are welcome at [github.com/FarzooqueHasan/Cymatix](https://github.com/FarzooqueHasan/Cymatix).
