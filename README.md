# Weyv Studio v2 — Live Windows Sound Visualizer Widget + Spotify Login

A live, transparent Windows 10/11 desktop widget that visualizes **all live Windows system audio** (Spotify, Chrome/YouTube, VLC, games, Discord) and connects directly to **Spotify** via Chrome OAuth login OR automatic Windows Media Sync (SMTC) to display live cover art and millisecond-synced lyrics.

## Quick Start (Windows 10 & 11)

1. Unzip `Weyv-Studio-Windows-Widget.zip` to a fresh folder.
2. Double-click **`RUN_WIDGET.bat`** (requires [Node.js LTS](https://nodejs.org/)).
3. Play any music on Windows (Spotify, YouTube, etc.) — the widget automatically connects to **Live Windows System Audio**!

## Launch like a normal app (desktop icon)

1. Put this folder somewhere permanent (for example `C:\Weyv`).
2. Double-click **`CREATE_DESKTOP_SHORTCUT.bat`** once. It installs the runtime if needed and creates a **Weyv Studio** icon on your Desktop and in the Start menu.
3. From now on just double-click the icon. No folder, no `.bat`, no console window. Start it with Windows from the tray menu if you want.

If you move the folder, run `CREATE_DESKTOP_SHORTCUT.bat` again. `UNINSTALL_CLEANUP.bat` removes the shortcuts.

## Easiest path: no Spotify login needed

If the **Spotify desktop app** (or Spotify in Chrome/Edge) is playing, Windows already tells the widget the track, artist, cover art and playback position (via SMTC). The widget then fetches time-synced lyrics from LRCLIB automatically. You only need the login below for playlists / recently played / remote play-pause.

> **Spotify rule change (2026):** a Spotify developer app now only works if the account that *created* it has an active **Premium** subscription, and each app is limited to 5 authorized users. If you don't have Premium, skip the login; the SMTC path above works on Free accounts too.

## Connect Spotify via Chrome (optional: API login)

Even without logging in, Windows SMTC automatically detects Spotify desktop, Chrome, and Edge. For direct Spotify API sync & playback control:
1. Open **Weyv Studio → Spotify** tab (or click the green **Spotify** button in the dock).
2. Click **Open Spotify Dashboard**, create a free app, and add this Redirect URI:
   `http://127.0.0.1:43821/callback`
3. Paste your **Client ID** into Weyv Studio and click **Login with Spotify (Chrome)**.
4. Approve in Chrome — Weyv Studio immediately syncs your live Spotify track, high-res album art, playback controls, and real-time timestamped lyrics from LRCLIB.

## Build a Standalone `.exe` Installer
Double-click **`BUILD_WINDOWS_INSTALLER.bat`** to generate `Weyv Studio Widget Setup.exe` and a portable `.exe` in `dist/`.

## Global Hotkeys
- `Ctrl + Alt + ,` / `Ctrl + Alt + .` — Shift lyrics 0.5 s later / earlier (`Ctrl + Alt + /` resets). Handy for YouTube videos with an intro.
- `Ctrl + Alt + M` — Show / Hide Widget
- `Ctrl + Alt + F` — Toggle Full-Screen
- `Ctrl + Alt + L` — Lock / Unlock Click-Through


## Troubleshooting
- **Media bridge test:** double-click `TEST_MEDIA_BRIDGE.bat`, play a song, and you should see your track as JSON within a few seconds. If not, copy the window contents when asking for help.
- **First thing to try:** open **Weyv Studio -> Spotify tab -> Diagnostics**. It shows whether the Windows media bridge is running, what media Windows reports, the exact Spotify API error, and whether system audio is being captured. **Copy report** puts it on the clipboard. A log is also written to `%APPDATA%\weyv-studio-widget\weyv.log`.
- **No lyrics for a song:** the widget shows a blank lyric area rather than fake text. LRCLIB is community-run, so very new or niche tracks may be missing. Network errors are retried every 15 s.
- **Lyrics a little early/late:** pause and resume once; this re-syncs the Windows playback position.
- **Visualizer is flat:** click **System** in the dock; make sure something is actually playing through your default output device.
- **UI looks unstyled:** the first launch needs internet (Tailwind + icons load from a CDN).
- **Garbled non-English titles:** fixed in v1.1 (UTF-8 bridge); make sure you replaced `smtc_bridge.ps1` too.

## Changelog v1.3
- **Tray / app icon:** the old icon was an SVG, which Electron cannot draw (blank square). Real `.ico`/`.png` icons are now used for the tray, window, shortcut and installer.
- **Desktop shortcut:** `CREATE_DESKTOP_SHORTCUT.bat` creates Desktop + Start-menu icons that launch the widget directly.
- **Album covers:** the bridge reads Windows artwork more reliably and keeps trying for ~16 s. If Windows still provides none (common for YouTube), the cover is looked up on Deezer/iTunes (no key needed) and only used if the track name matches. A clean note-icon placeholder is shown meanwhile.

## Changelog v1.2.1
- **Pause / next / previous now work** when Spotify's API is blocked (they previously went to the failing API and silently did nothing). The Spotify API is only used when it is actually delivering tracks.
- Lyrics for YouTube-style titles ("Coke Studio Season 8| Tajdar-e-Haram| Atif Aslam"): searches with pieces of the title and only accepts a result whose track name really matches (no wrong-song lyrics).
- Lyric timing hotkeys, a neutral cover when Windows provides no artwork, "No lyrics found" notice, faster command response.

## Changelog v1.2
- **Fixed the Windows media bridge never reporting anything.** It blocked forever on `Console.In.ReadLineAsync()` (which is synchronous in Windows PowerShell). It no longer uses stdin; play/pause/next/prev go through a small command file.
- Bridge now prints stage markers, uses timeouts on every WinRT call, restarts itself (alternating STA/MTA) if it stays silent for 12 s, and `TEST_MEDIA_BRIDGE.bat` shows its raw output.
- Spotify API polling backs off on 403 / offline, and the log no longer floods.

## Changelog v1.1.1
- New Diagnostics panel + log file; the Spotify API and media bridge no longer fail silently.
- Spotify 403/401/429 errors are explained on screen (including the 2026 Premium-owner rule) and polling backs off instead of hammering the API.
- Media bridge reports startup errors, lists the Windows media sessions it sees, and auto-restarts if it crashes.

## Changelog v1.1
- SMTC bridge: extrapolates playback position (Spotify only refreshes it on play/pause/seek), prefers a *playing* Spotify session, UTF-8 safe, sends cover art only when it changes (was re-sending ~MBs every 0.7 s).
- Lyrics: better title cleaning ("- Remastered 2011", "(From ...)"), results scored by duration/artist, no more permanent "no lyrics" after a network blip, previous song's lyrics cleared immediately on track change, and demo lyrics are never shown over a real song.
- Spotify API: round-trip latency compensation, automatic refresh after a 401.
