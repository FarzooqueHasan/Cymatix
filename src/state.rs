use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VizId {
    SolarRing = 0,
    SpectrumBars = 1,
    PlasmaOrb = 2,
    FluidWave = 3,
    Waterfall = 4,
    Oscilloscope = 5,
    Particles = 6,
    MatrixGrid = 7,
    RetroSun = 8,
    Aurora = 9,
}

impl VizId {
    pub const ALL: [VizId; 10] = [
        VizId::SolarRing,
        VizId::SpectrumBars,
        VizId::PlasmaOrb,
        VizId::FluidWave,
        VizId::Waterfall,
        VizId::Oscilloscope,
        VizId::Particles,
        VizId::MatrixGrid,
        VizId::RetroSun,
        VizId::Aurora,
    ];

    pub const QUICK_BAR: [VizId; 6] = [
        VizId::SolarRing,
        VizId::SpectrumBars,
        VizId::PlasmaOrb,
        VizId::FluidWave,
        VizId::Waterfall,
        VizId::Oscilloscope,
    ];

    pub fn name(self) -> &'static str {
        match self {
            VizId::SolarRing => "Solar Ring",
            VizId::SpectrumBars => "Bars",
            VizId::PlasmaOrb => "Orb",
            VizId::FluidWave => "Fluid",
            VizId::Waterfall => "Waterfall",
            VizId::Oscilloscope => "Scope",
            VizId::Particles => "Particles",
            VizId::MatrixGrid => "Matrix",
            VizId::RetroSun => "Retro Sun",
            VizId::Aurora => "Aurora",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            VizId::SolarRing => "Ring",
            VizId::SpectrumBars => "Bars",
            VizId::PlasmaOrb => "Orb",
            VizId::FluidWave => "Fluid",
            VizId::Waterfall => "Waterfall",
            VizId::Oscilloscope => "Scope",
            VizId::Particles => "Particles",
            VizId::MatrixGrid => "Matrix",
            VizId::RetroSun => "Retro",
            VizId::Aurora => "Aurora",
        }
    }

    pub fn next(self) -> Self {
        let idx = (self as usize + 1) % Self::ALL.len();
        Self::ALL[idx]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MusicObject {
    None = 0,
    Vinyl = 1,
    Cassette = 2,
    Cd = 3,
    Neon = 4,
}

impl MusicObject {
    pub const ALL: [MusicObject; 5] = [
        MusicObject::None,
        MusicObject::Vinyl,
        MusicObject::Cassette,
        MusicObject::Cd,
        MusicObject::Neon,
    ];

    pub fn name(self) -> &'static str {
        match self {
            MusicObject::None => "None",
            MusicObject::Vinyl => "Vinyl",
            MusicObject::Cassette => "Cassette",
            MusicObject::Cd => "CD",
            MusicObject::Neon => "Neon",
        }
    }

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AudioSource {
    System = 0,
    Mic = 1,
    LocalFile = 2,
}

#[derive(Clone, Debug)]
pub struct LocalTrack {
    pub title: String,
    pub path: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BackdropMode {
    Cosmic = 0,
    Album = 1,
    Void = 2,
}

impl BackdropMode {
    pub const ALL: [BackdropMode; 3] = [BackdropMode::Cosmic, BackdropMode::Album, BackdropMode::Void];

    pub fn name(self) -> &'static str {
        match self {
            BackdropMode::Cosmic => "Cosmic",
            BackdropMode::Album => "Album Blur",
            BackdropMode::Void => "Void Dark",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub c0: [f32; 3],
    pub c1: [f32; 3],
    pub c2: [f32; 3],
}

pub const THEMES: [Theme; 6] = [
    Theme { name: "Solar Ember",   c0: [1.00, 0.48, 0.16], c1: [1.00, 0.78, 0.34], c2: [0.64, 0.18, 0.88] },
    Theme { name: "Nebula",        c0: [0.68, 0.34, 1.00], c1: [1.00, 0.34, 0.74], c2: [0.22, 0.62, 1.00] },
    Theme { name: "Aurora",        c0: [0.16, 0.90, 0.62], c1: [0.30, 0.86, 0.98], c2: [0.24, 0.44, 0.96] },
    Theme { name: "Outrun Sunset", c0: [1.00, 0.24, 0.44], c1: [1.00, 0.66, 0.22], c2: [0.56, 0.18, 0.86] },
    Theme { name: "Cyber Cyan",    c0: [0.14, 0.78, 1.00], c1: [0.46, 0.95, 0.88], c2: [0.38, 0.36, 1.00] },
    Theme { name: "Monochrome",    c0: [0.92, 0.94, 0.98], c1: [0.68, 0.74, 0.84], c2: [0.42, 0.48, 0.60] },
];

pub const LUMN_SWATCHES: [[f32; 3]; 6] = [
    [1.000, 0.702, 0.278], // #ffb347 (amber default)
    [0.220, 0.741, 0.973], // #38bdf8 (sky cyan)
    [0.659, 0.333, 0.969], // #a855f7 (violet)
    [0.957, 0.247, 0.369], // #f43f5e (rose)
    [0.063, 0.725, 0.506], // #10b981 (emerald)
    [0.973, 0.980, 0.988], // #f8fafc (pure white)
];

pub const LUMN_CUSTOM_CYCLE: [[f32; 3]; 4] = [
    [0.984, 0.749, 0.141], // #fbbf24 warm gold
    [0.976, 0.451, 0.086], // #f97316 burnt orange
    [0.925, 0.286, 0.600], // #ec4899 hot magenta
    [0.518, 0.800, 0.086], // #84cc16 acid lime
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LumnMode {
    Yellow = 0,
    Pulse = 1,
    Rgb = 2,
    Hybrid = 3,
}

#[derive(Clone)]
pub struct LumnSettings {
    pub enabled: bool,
    pub panel_open: bool,
    pub mode: LumnMode,
    pub brightness: f32,
    pub thickness: f32,
    pub spread: f32,
    pub speed: f32,
    pub album_sync: bool,
    pub audio_pulse: bool,
    pub manual_color: [f32; 3],
    pub manual_color_idx: usize,
    pub custom_cycle_idx: usize,
    pub phase: f32,
    pub beat_env: f32,
}

impl Default for LumnSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            panel_open: false,
            mode: LumnMode::Yellow,
            brightness: 0.80,
            thickness: 32.0,
            spread: 110.0,
            speed: 1.4,
            album_sync: false,
            audio_pulse: true,
            manual_color: LUMN_SWATCHES[0],
            manual_color_idx: 0,
            custom_cycle_idx: 0,
            phase: 0.0,
            beat_env: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectF {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HitAction {
    DragWindow,
    ToggleStudioDrawer,
    CloseStudioDrawer,
    ToggleSpotifyPanel,
    CloseSpotifyPanel,
    LaunchSpotifyApp,
    OpenSpotifyWeb,
    OpenSpotifyDashboard,
    FocusSpotifyClientId,
    PasteSpotifyClientId,
    CopySpotifyRedirectUri,
    SpotifyLogin,
    SpotifyDisconnect,
    SpotifyRefreshLibrary,
    SpotifyTabPlaylists,
    SpotifyTabRecent,
    SpotifyPlayPlaylist(usize),
    SpotifyPlayRecent(usize),
    SelectAudioSystem,
    SelectAudioMic,
    OpenLocalAudio,
    TogglePlaylistDrawer,
    ClosePlaylistDrawer,
    PlaylistTab(u8),
    PlayLocalTrack(usize),
    StudioTab(u8),
    SliderSensitivity,
    SliderDensity,
    SliderSmoothing,
    SliderGlow,
    SliderObjectScale,
    LyricOffsetEarlier,
    LyricOffsetLater,
    LyricOffsetReset,
    CycleViz,
    SelectViz(VizId),
    CycleObject,
    SelectObject(MusicObject),
    SelectBackdrop(BackdropMode),
    ToggleNormalLyrics,
    ToggleClock,
    ToggleAlbumMoodSync,
    SelectTheme(usize),
    CycleTheme,
    ToggleFullscreen,
    ToggleCinema,
    ToggleLumnPanel,
    ToggleHideChrome,
    TogglePin,
    MinimizeToTray,
    PlayPause,
    PrevTrack,
    NextTrack,
    SeekBar,
    VerciToggleLyricMode,
    VerciToggleStyle,
    LumnToggleEnabled,
    LumnClosePanel,
    LumnSetMode(LumnMode),
    LumnSliderBrightness,
    LumnSliderThickness,
    LumnSliderSpread,
    LumnSliderSpeed,
    LumnToggleAlbumSync,
    LumnToggleAudioPulse,
    LumnSetManualColor(usize),
    LumnCycleCustomColor,
}

#[derive(Clone, Copy)]
pub struct HitRegion {
    pub rect: RectF,
    pub action: HitAction,
}

#[derive(Clone, Copy)]
pub struct Particle3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub size: f32,
    pub hue_idx: usize,
}

#[derive(Clone, Copy)]
pub struct Shockwave {
    pub r: f32,
    pub alpha: f32,
    pub speed: f32,
}

pub struct AppState {
    pub viz: VizId,
    pub music_object: MusicObject,
    pub backdrop_mode: BackdropMode,
    pub show_normal_lyrics: bool,
    pub show_clock: bool,
    pub studio_drawer_open: bool,
    pub studio_tab: u8,
    pub sensitivity: f32,
    pub bar_density: f32,
    pub smoothing: f32,
    pub glow_intensity: f32,
    pub object_scale: f32,
    pub spotify_panel_open: bool,
    pub spotify_client_id_input: String,
    pub spotify_input_focused: bool,
    pub spotify_tab_recent: bool,
    pub audio_source: AudioSource,
    pub playlist_drawer_open: bool,
    pub playlist_tab: u8,
    pub local_tracks: Vec<LocalTrack>,
    pub local_track_idx: Option<usize>,
    pub theme_idx: usize,
    pub album_mood_sync: bool,
    pub cinema_mode: bool,
    pub cinema_card_mode: bool,     // true = Card view, false = Full Bleed
    pub cinema_constellation: bool, // true = Constellation starry nodes, false = 3-line word-by-word stack
    pub hide_chrome: bool,
    pub pinned: bool,
    pub fullscreen: bool,
    pub lumn: LumnSettings,
    pub ring_angle: f32,
    pub start_time: Instant,
    pub last_frame: Instant,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub active_drag: Option<HitAction>,
    pub drag_rect: Option<RectF>,
    pub hits: Vec<HitRegion>,
    pub toast_msg: String,
    pub toast_until: Instant,

    pub smooth_freq: [f32; 128],
    pub last_bass_avg: f32,
    pub shockwaves: Vec<Shockwave>,
    pub peak_caps: [f32; 96],
    pub matrix_peaks: [f32; 18],
    pub waterfall_rows: Vec<[f32; 56]>,
    pub particles: Vec<Particle3D>,
    pub fib_sphere: Vec<(f32, f32, f32)>,
}

impl Default for AppState {
    fn default() -> Self {
        let now = Instant::now();

        let mut particles = Vec::with_capacity(160);
        for i in 0..160 {
            let a = (i as f32 * 2.39996) % std::f32::consts::TAU;
            let r = 0.08 + ((i * 37) % 100) as f32 * 0.011;
            let z = 0.08 + ((i * 53) % 100) as f32 * 0.0092;
            let size = 1.4 + ((i * 19) % 10) as f32 * 0.24;
            particles.push(Particle3D {
                x: a.cos() * r,
                y: a.sin() * r,
                z,
                size,
                hue_idx: i % 3,
            });
        }

        let n = 300usize;
        let golden = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());
        let mut fib_sphere = Vec::with_capacity(n);
        for i in 0..n {
            let y = 1.0 - (i as f32 / (n as f32 - 1.0)) * 2.0;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let theta = golden * i as f32;
            fib_sphere.push((theta.cos() * r, y, theta.sin() * r));
        }

        Self {
            viz: VizId::SolarRing,
            music_object: MusicObject::None,
            backdrop_mode: BackdropMode::Cosmic,
            show_normal_lyrics: true,
            show_clock: true,
            studio_drawer_open: false,
            studio_tab: 0,
            sensitivity: 1.15,
            bar_density: 1.00,
            smoothing: 0.72,
            glow_intensity: 1.00,
            object_scale: 1.00,
            spotify_panel_open: false,
            spotify_client_id_input: String::new(),
            spotify_input_focused: false,
            spotify_tab_recent: false,
            audio_source: AudioSource::System,
            playlist_drawer_open: false,
            playlist_tab: 0,
            local_tracks: Vec::new(),
            local_track_idx: None,
            theme_idx: 0,
            album_mood_sync: true,
            cinema_mode: false,
            cinema_card_mode: true,
            cinema_constellation: false,
            hide_chrome: false,
            pinned: false,
            fullscreen: false,
            lumn: LumnSettings::default(),
            ring_angle: 0.0,
            start_time: now,
            last_frame: now,
            mouse_x: -1.0,
            mouse_y: -1.0,
            active_drag: None,
            drag_rect: None,
            hits: Vec::with_capacity(80),
            toast_msg: String::new(),
            toast_until: now,
            smooth_freq: [0.0; 128],
            last_bass_avg: 0.0,
            shockwaves: Vec::with_capacity(12),
            peak_caps: [0.0; 96],
            matrix_peaks: [0.0; 18],
            waterfall_rows: vec![[0.0; 56]; 28],
            particles,
            fib_sphere,
        }
    }
}

impl AppState {
    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast_msg = msg.into();
        self.toast_until = Instant::now() + std::time::Duration::from_millis(2200);
    }

    pub fn active_palette(&self, cover_palette: Option<[[f32; 3]; 3]>) -> [[f32; 3]; 3] {
        if self.album_mood_sync {
            if let Some(p) = cover_palette {
                return p;
            }
        }
        let t = THEMES[self.theme_idx % THEMES.len()];
        [t.c0, t.c1, t.c2]
    }
}
