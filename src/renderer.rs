#[cfg(windows)]
mod win_impl {
    use crate::audio::AudioFrame;
    use crate::media::{DecodedCover, MediaState};
    use crate::spotify::{SpotifyState, SPOTIFY_REDIRECT_URI};
    use crate::shaders::{BACKDROP_PS, FULLSCREEN_VS, LUMN_PS};
    use crate::state::{
        AppState, AudioSource, BackdropMode, HitAction, HitRegion, LumnMode, MusicObject, RectF,
        Shockwave, VizId, LUMN_SWATCHES, THEMES,
    };

    use std::ffi::c_void;
    use std::mem::size_of;
    use windows::core::{Interface, HSTRING, PCSTR, PCWSTR};
    use windows::Foundation::Numerics::Matrix3x2;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Direct2D::Common::{
        D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_COMPOSITE_MODE_SOURCE_OVER,
        D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
        D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F,
        D2D_SIZE_F, D2D_SIZE_U,
    };
    use windows::Win32::Graphics::Direct2D::{
        CLSID_D2D1GaussianBlur, D2D1CreateFactory, ID2D1Bitmap1, ID2D1BitmapBrush1, ID2D1Device,
        ID2D1DeviceContext, ID2D1Effect, ID2D1Factory1, ID2D1GeometrySink,
        ID2D1LinearGradientBrush, ID2D1PathGeometry1, ID2D1RadialGradientBrush,
        ID2D1SolidColorBrush, ID2D1StrokeStyle1, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_SMALL,
        D2D1_BITMAP_BRUSH_PROPERTIES1,
        D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_OPTIONS_TARGET,
        D2D1_BITMAP_PROPERTIES1, D2D1_BUFFER_PRECISION_8BPC_UNORM,
        D2D1_CAP_STYLE_ROUND, D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED, D2D1_COLOR_SPACE_SRGB,
        D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_NONE,
        D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED,
        D2D1_GAUSSIANBLUR_OPTIMIZATION_SPEED, D2D1_GAUSSIANBLUR_PROP_BORDER_MODE,
        D2D1_GAUSSIANBLUR_PROP_OPTIMIZATION, D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION,
        D2D1_INTERPOLATION_MODE_LINEAR, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
        D2D1_LINE_JOIN_ROUND, D2D1_PRIMITIVE_BLEND_ADD, D2D1_PRIMITIVE_BLEND_SOURCE_OVER,
        D2D1_PROPERTY_TYPE_ENUM, D2D1_PROPERTY_TYPE_FLOAT, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
        D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES1, D2D1_STROKE_TRANSFORM_TYPE_FIXED,
        D2D1_SWEEP_DIRECTION_CLOCKWISE,
    };
    use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
    use windows::Win32::Graphics::Direct3D::{
        D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
    };
    use windows::Win32::Graphics::Direct3D11::{
        D3D11CreateDevice, ID3D11BlendState, ID3D11Buffer, ID3D11Device, ID3D11DeviceContext,
        ID3D11PixelShader, ID3D11RasterizerState, ID3D11RenderTargetView, ID3D11Texture2D,
        ID3D11VertexShader, D3D11_BIND_CONSTANT_BUFFER, D3D11_BLEND_DESC, D3D11_BLEND_ONE,
        D3D11_BLEND_OP_ADD, D3D11_BLEND_SRC_ALPHA, D3D11_BLEND_ZERO, D3D11_BUFFER_DESC,
        D3D11_COLOR_WRITE_ENABLE_ALL, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CULL_NONE,
        D3D11_FILL_SOLID, D3D11_RASTERIZER_DESC, D3D11_RENDER_TARGET_BLEND_DESC, D3D11_SDK_VERSION,
        D3D11_USAGE_DEFAULT, D3D11_VIEWPORT,
    };
    use windows::Win32::Graphics::DirectWrite::{
        DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, IDWriteTextLayout,
        DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_EXTRA_BOLD, DWRITE_FONT_WEIGHT_LIGHT,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_HIT_TEST_METRICS,
        DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER,
        DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
        DWRITE_TEXT_RANGE, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
        DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
    };
    use windows::Win32::Graphics::Dxgi::Common::{
        DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
    };
    use windows::Win32::Graphics::Dxgi::{
        IDXGIDevice, IDXGIFactory2, IDXGISurface, IDXGISwapChain1, DXGI_PRESENT,
        DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG,
        DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
    };
    use windows::Win32::System::SystemInformation::GetLocalTime;

    const SIGNATURE_PNG: &[u8] = include_bytes!("../assets/signature.png");

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct BackdropCB {
        res: [f32; 2],
        time: f32,
        bass: f32,
        col0: [f32; 4],
        col1: [f32; 4],
        col2: [f32; 4],
        misc: [f32; 4],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct LumnCB {
        res: [f32; 2],
        time: f32,
        phase: f32,
        params: [f32; 4],
        audio: [f32; 4],
        flags: [f32; 4],
        col0: [f32; 4],
        col1: [f32; 4],
    }

    #[derive(Clone, Copy)]
    enum GlassTier {
        Thin,    // 0.56 — top bar, bottom quickbar
        Regular, // 0.68 — media docks
        Thick,   // 0.82 — Lumn panel
        Clock,   // 0.48 — clock cards
    }

    struct Icons {
        grip: ID2D1PathGeometry1,
        sliders: ID2D1PathGeometry1,
        sparkles: ID2D1PathGeometry1,
        palette: ID2D1PathGeometry1,
        maximize: ID2D1PathGeometry1,
        tv: ID2D1PathGeometry1,
        sun: ID2D1PathGeometry1,
        eye_off: ID2D1PathGeometry1,
        pin: ID2D1PathGeometry1,
        minus: ID2D1PathGeometry1,
        play: ID2D1PathGeometry1,
        pause: ID2D1PathGeometry1,
        prev: ID2D1PathGeometry1,
        next: ID2D1PathGeometry1,
        check: ID2D1PathGeometry1,
        close_x: ID2D1PathGeometry1,
    }

    struct CachedLyricLayout {
        text: String,
        width: f32,
        font_size: f32,
        centered: bool,
        layout: IDWriteTextLayout,
        word_ranges: Vec<(u32, u32)>,
        last_word: i32,
        metrics_h: f32,
    }

    struct PaletteGradients {
        key: [[i32; 3]; 3],
        corona: ID2D1RadialGradientBrush,
        ring_bars: ID2D1RadialGradientBrush,
        bar_fill: ID2D1LinearGradientBrush,
        bar_refl: ID2D1LinearGradientBrush,
        sun: ID2D1LinearGradientBrush,
        play_accent: ID2D1LinearGradientBrush,
        orb_core: ID2D1RadialGradientBrush,
    }

    pub struct NativeRenderer {
        width: u32,
        height: u32,
        dpi_scale: f32,
        d3d_device: ID3D11Device,
        d3d_ctx: ID3D11DeviceContext,
        swap_chain: IDXGISwapChain1,
        rtv: Option<ID3D11RenderTargetView>,
        rs_fullscreen: ID3D11RasterizerState,
        blend_lumn: ID3D11BlendState,
        vs: ID3D11VertexShader,
        ps_backdrop: ID3D11PixelShader,
        ps_lumn: ID3D11PixelShader,
        cb_backdrop: ID3D11Buffer,
        cb_lumn: ID3D11Buffer,

        d2d_factory: ID2D1Factory1,
        _d2d_device: ID2D1Device,
        d2d_ctx: ID2D1DeviceContext,
        d2d_target: Option<ID2D1Bitmap1>,
        brush: ID2D1SolidColorBrush,
        brush_lyric_dim: ID2D1SolidColorBrush,
        brush_lyric_sung: ID2D1SolidColorBrush,
        brush_lyric_curr: ID2D1SolidColorBrush,
        stroke_round: ID2D1StrokeStyle1,
        blur_fx: ID2D1Effect,

        grad_glass_rim: ID2D1LinearGradientBrush,
        grad_vignette: ID2D1RadialGradientBrush,
        grad_word_glow: ID2D1RadialGradientBrush,
        grad_lumn_active: ID2D1LinearGradientBrush,
        pal_grads: Option<PaletteGradients>,
        icons: Icons,

        dwrite: IDWriteFactory,
        tf_ui: IDWriteTextFormat,
        tf_ui_sm: IDWriteTextFormat,
        tf_ui_xs: IDWriteTextFormat,
        tf_ui_bold: IDWriteTextFormat,
        tf_ui_left: IDWriteTextFormat,
        tf_ui_left_sm: IDWriteTextFormat,
        tf_ui_right_sm: IDWriteTextFormat,
        tf_title: IDWriteTextFormat,
        tf_artist: IDWriteTextFormat,
        tf_clock_norm: IDWriteTextFormat,
        tf_clock_date_norm: IDWriteTextFormat,
        tf_clock_cinema: IDWriteTextFormat,
        tf_clock_date_cinema: IDWriteTextFormat,
        tf_normal_lyric_dim: IDWriteTextFormat,
        tf_normal_lyric_active: IDWriteTextFormat,
        tf_lyric_dim: IDWriteTextFormat,
        tf_lyric_dim_center: IDWriteTextFormat,
        tf_lyric_active: IDWriteTextFormat,
        tf_const_upcoming: IDWriteTextFormat,
        tf_const_sung: IDWriteTextFormat,
        tf_const_active: IDWriteTextFormat,

        sig_bmp: Option<ID2D1Bitmap1>,
        sig_aspect: f32,
        cover_bmp: Option<ID2D1Bitmap1>,
        cover_blur_bmp: Option<ID2D1Bitmap1>,
        cover_brush: Option<ID2D1BitmapBrush1>,
        cover_dims: (f32, f32),
        cover_ver: u64,
        lyric_cache: Option<CachedLyricLayout>,
    }

    #[inline]
    fn rgba(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
        D2D1_COLOR_F { r, g, b, a }
    }

    #[inline]
    fn lerp_c(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
        let u = t.clamp(0.0, 1.0);
        [
            a[0] + (b[0] - a[0]) * u,
            a[1] + (b[1] - a[1]) * u,
            a[2] + (b[2] - a[2]) * u,
        ]
    }

    unsafe fn compile_shader(src: &str, target: &str) -> Vec<u8> {
        let mut blob = None;
        let mut err = None;
        let entry = b"main\0";
        let mut tgt = target.as_bytes().to_vec();
        tgt.push(0);
        let hr = D3DCompile(
            src.as_ptr() as *const c_void,
            src.len(),
            PCSTR::null(),
            None,
            None,
            PCSTR(entry.as_ptr()),
            PCSTR(tgt.as_ptr()),
            0,
            0,
            &mut blob,
            Some(&mut err),
        );
        if hr.is_err() {
            if let Some(e) = err {
                let s = std::slice::from_raw_parts(e.GetBufferPointer() as *const u8, e.GetBufferSize());
                panic!("HLSL compile error ({}): {}", target, String::from_utf8_lossy(s));
            }
            panic!("HLSL compile failed ({}): {:?}", target, hr);
        }
        let b = blob.unwrap();
        std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec()
    }

    unsafe fn make_text_format(
        dwrite: &IDWriteFactory,
        family: &str,
        size: f32,
        weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
        align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
        wrap: bool,
    ) -> IDWriteTextFormat {
        let fam = HSTRING::from(family);
        let loc = HSTRING::from("en-us");
        let tf = dwrite
            .CreateTextFormat(
                PCWSTR(fam.as_ptr()),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                PCWSTR(loc.as_ptr()),
            )
            .unwrap();
        let _ = tf.SetTextAlignment(align);
        let _ = tf.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = tf.SetWordWrapping(if wrap {
            DWRITE_WORD_WRAPPING_WRAP
        } else {
            DWRITE_WORD_WRAPPING_NO_WRAP
        });
        if !wrap {
            let trimming = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            if let Ok(ellipsis) = dwrite.CreateEllipsisTrimmingSign(&tf) {
                let _ = tf.SetTrimming(&trimming, &ellipsis);
            }
        }
        tf
    }

    unsafe fn make_linear_gradient(
        d2d_ctx: &ID2D1DeviceContext,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> ID2D1LinearGradientBrush {
        let col = d2d_ctx
            .CreateGradientStopCollection(
                stops,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_BUFFER_PRECISION_8BPC_UNORM,
                D2D1_EXTEND_MODE_CLAMP,
                D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
            )
            .unwrap();
        let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: D2D_POINT_2F { x: 0.0, y: 0.0 },
            endPoint: D2D_POINT_2F { x: 0.0, y: 1.0 },
        };
        d2d_ctx.CreateLinearGradientBrush(&props, None, &col).unwrap()
    }

    unsafe fn make_radial_gradient(
        d2d_ctx: &ID2D1DeviceContext,
        stops: &[D2D1_GRADIENT_STOP],
    ) -> ID2D1RadialGradientBrush {
        let col = d2d_ctx
            .CreateGradientStopCollection(
                stops,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_COLOR_SPACE_SRGB,
                D2D1_BUFFER_PRECISION_8BPC_UNORM,
                D2D1_EXTEND_MODE_CLAMP,
                D2D1_COLOR_INTERPOLATION_MODE_PREMULTIPLIED,
            )
            .unwrap();
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: D2D_POINT_2F { x: 0.0, y: 0.0 },
            gradientOriginOffset: D2D_POINT_2F { x: 0.0, y: 0.0 },
            radiusX: 1.0,
            radiusY: 1.0,
        };
        d2d_ctx.CreateRadialGradientBrush(&props, None, &col).unwrap()
    }

    unsafe fn build_icon<F: FnOnce(&ID2D1GeometrySink)>(
        factory: &ID2D1Factory1,
        f: F,
    ) -> ID2D1PathGeometry1 {
        let geo = factory.CreatePathGeometry().unwrap();
        let sink = geo.Open().unwrap();
        f(&sink);
        sink.Close().unwrap();
        geo
    }

    unsafe fn add_circle(s: &ID2D1GeometrySink, cx: f32, cy: f32, r: f32, filled: bool) {
        let arc = |x: f32, y: f32| D2D1_ARC_SEGMENT {
            point: D2D_POINT_2F { x, y },
            size: D2D_SIZE_F { width: r, height: r },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        };
        s.BeginFigure(
            D2D_POINT_2F { x: cx, y: cy - r },
            if filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW },
        );
        s.AddArc(&arc(cx, cy + r));
        s.AddArc(&arc(cx, cy - r));
        s.EndFigure(D2D1_FIGURE_END_CLOSED);
    }

    unsafe fn add_line(s: &ID2D1GeometrySink, x1: f32, y1: f32, x2: f32, y2: f32) {
        s.BeginFigure(D2D_POINT_2F { x: x1, y: y1 }, D2D1_FIGURE_BEGIN_HOLLOW);
        s.AddLine(D2D_POINT_2F { x: x2, y: y2 });
        s.EndFigure(D2D1_FIGURE_END_OPEN);
    }

    unsafe fn build_all_icons(f: &ID2D1Factory1) -> Icons {
        let grip = build_icon(f, |s| {
            for &cx in &[6.0, 12.0, 18.0] {
                for &cy in &[9.0, 15.0] {
                    add_circle(s, cx, cy, 1.35, true);
                }
            }
        });
        let sliders = build_icon(f, |s| {
            add_line(s, 4.0, 6.0, 20.0, 6.0);
            add_line(s, 4.0, 12.0, 20.0, 12.0);
            add_line(s, 4.0, 18.0, 20.0, 18.0);
            add_circle(s, 9.0, 6.0, 2.0, true);
            add_circle(s, 15.0, 12.0, 2.0, true);
            add_circle(s, 10.0, 18.0, 2.0, true);
        });
        let sparkles = build_icon(f, |s| {
            // 4-point star
            s.BeginFigure(D2D_POINT_2F { x: 12.0, y: 3.0 }, D2D1_FIGURE_BEGIN_HOLLOW);
            s.AddLine(D2D_POINT_2F { x: 14.3, y: 9.7 });
            s.AddLine(D2D_POINT_2F { x: 21.0, y: 12.0 });
            s.AddLine(D2D_POINT_2F { x: 14.3, y: 14.3 });
            s.AddLine(D2D_POINT_2F { x: 12.0, y: 21.0 });
            s.AddLine(D2D_POINT_2F { x: 9.7, y: 14.3 });
            s.AddLine(D2D_POINT_2F { x: 3.0, y: 12.0 });
            s.AddLine(D2D_POINT_2F { x: 9.7, y: 9.7 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        let palette = build_icon(f, |s| {
            add_circle(s, 12.0, 12.0, 8.5, false);
            add_circle(s, 8.5, 10.0, 1.1, true);
            add_circle(s, 12.0, 7.8, 1.1, true);
            add_circle(s, 15.5, 10.0, 1.1, true);
            add_circle(s, 15.5, 14.5, 1.3, true);
        });
        let maximize = build_icon(f, |s| {
            // Top-right arrow
            add_line(s, 15.0, 4.0, 20.0, 4.0);
            add_line(s, 20.0, 4.0, 20.0, 9.0);
            add_line(s, 20.0, 4.0, 14.0, 10.0);
            // Bottom-left arrow
            add_line(s, 9.0, 20.0, 4.0, 20.0);
            add_line(s, 4.0, 20.0, 4.0, 15.0);
            add_line(s, 4.0, 20.0, 10.0, 14.0);
        });
        let tv = build_icon(f, |s| {
            s.BeginFigure(D2D_POINT_2F { x: 3.0, y: 7.0 }, D2D1_FIGURE_BEGIN_HOLLOW);
            s.AddLine(D2D_POINT_2F { x: 21.0, y: 7.0 });
            s.AddLine(D2D_POINT_2F { x: 21.0, y: 19.0 });
            s.AddLine(D2D_POINT_2F { x: 3.0, y: 19.0 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
            add_line(s, 17.0, 3.0, 12.0, 7.0);
            add_line(s, 7.0, 3.0, 12.0, 7.0);
        });
        let sun = build_icon(f, |s| {
            add_circle(s, 12.0, 12.0, 4.0, false);
            for k in 0..8 {
                let a = (k as f32) * std::f32::consts::FRAC_PI_4;
                let (sa, ca) = a.sin_cos();
                add_line(s, 12.0 + ca * 7.0, 12.0 + sa * 7.0, 12.0 + ca * 9.5, 12.0 + sa * 9.5);
            }
        });
        let eye_off = build_icon(f, |s| {
            add_circle(s, 12.0, 12.0, 3.0, false);
            s.BeginFigure(D2D_POINT_2F { x: 3.0, y: 12.0 }, D2D1_FIGURE_BEGIN_HOLLOW);
            s.AddLine(D2D_POINT_2F { x: 7.5, y: 7.5 });
            s.AddLine(D2D_POINT_2F { x: 16.5, y: 7.5 });
            s.AddLine(D2D_POINT_2F { x: 21.0, y: 12.0 });
            s.AddLine(D2D_POINT_2F { x: 16.5, y: 16.5 });
            s.AddLine(D2D_POINT_2F { x: 7.5, y: 16.5 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
            add_line(s, 4.0, 4.0, 20.0, 20.0);
        });
        let pin = build_icon(f, |s| {
            add_line(s, 12.0, 16.0, 12.0, 21.5);
            s.BeginFigure(D2D_POINT_2F { x: 6.5, y: 15.5 }, D2D1_FIGURE_BEGIN_HOLLOW);
            s.AddLine(D2D_POINT_2F { x: 17.5, y: 15.5 });
            s.AddLine(D2D_POINT_2F { x: 15.2, y: 10.5 });
            s.AddLine(D2D_POINT_2F { x: 15.2, y: 5.0 });
            s.AddLine(D2D_POINT_2F { x: 17.0, y: 3.5 });
            s.AddLine(D2D_POINT_2F { x: 7.0, y: 3.5 });
            s.AddLine(D2D_POINT_2F { x: 8.8, y: 5.0 });
            s.AddLine(D2D_POINT_2F { x: 8.8, y: 10.5 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        let minus = build_icon(f, |s| {
            add_line(s, 5.0, 12.0, 19.0, 12.0);
        });
        let play = build_icon(f, |s| {
            s.BeginFigure(D2D_POINT_2F { x: 7.5, y: 5.0 }, D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(D2D_POINT_2F { x: 19.5, y: 12.0 });
            s.AddLine(D2D_POINT_2F { x: 7.5, y: 19.0 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        let pause = build_icon(f, |s| {
            s.BeginFigure(D2D_POINT_2F { x: 6.5, y: 5.0 }, D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(D2D_POINT_2F { x: 10.5, y: 5.0 });
            s.AddLine(D2D_POINT_2F { x: 10.5, y: 19.0 });
            s.AddLine(D2D_POINT_2F { x: 6.5, y: 19.0 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
            s.BeginFigure(D2D_POINT_2F { x: 13.5, y: 5.0 }, D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(D2D_POINT_2F { x: 17.5, y: 5.0 });
            s.AddLine(D2D_POINT_2F { x: 17.5, y: 19.0 });
            s.AddLine(D2D_POINT_2F { x: 13.5, y: 19.0 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        let prev = build_icon(f, |s| {
            s.BeginFigure(D2D_POINT_2F { x: 5.0, y: 5.5 }, D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(D2D_POINT_2F { x: 7.5, y: 5.5 });
            s.AddLine(D2D_POINT_2F { x: 7.5, y: 18.5 });
            s.AddLine(D2D_POINT_2F { x: 5.0, y: 18.5 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
            s.BeginFigure(D2D_POINT_2F { x: 18.5, y: 5.5 }, D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(D2D_POINT_2F { x: 9.0, y: 12.0 });
            s.AddLine(D2D_POINT_2F { x: 18.5, y: 18.5 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        let next = build_icon(f, |s| {
            s.BeginFigure(D2D_POINT_2F { x: 16.5, y: 5.5 }, D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(D2D_POINT_2F { x: 19.0, y: 5.5 });
            s.AddLine(D2D_POINT_2F { x: 19.0, y: 18.5 });
            s.AddLine(D2D_POINT_2F { x: 16.5, y: 18.5 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
            s.BeginFigure(D2D_POINT_2F { x: 5.5, y: 5.5 }, D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(D2D_POINT_2F { x: 15.0, y: 12.0 });
            s.AddLine(D2D_POINT_2F { x: 5.5, y: 18.5 });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        let check = build_icon(f, |s| {
            s.BeginFigure(D2D_POINT_2F { x: 5.0, y: 12.5 }, D2D1_FIGURE_BEGIN_HOLLOW);
            s.AddLine(D2D_POINT_2F { x: 10.0, y: 17.5 });
            s.AddLine(D2D_POINT_2F { x: 19.5, y: 7.0 });
            s.EndFigure(D2D1_FIGURE_END_OPEN);
        });
        let close_x = build_icon(f, |s| {
            add_line(s, 6.0, 6.0, 18.0, 18.0);
            add_line(s, 18.0, 6.0, 6.0, 18.0);
        });

        Icons {
            grip,
            sliders,
            sparkles,
            palette,
            maximize,
            tv,
            sun,
            eye_off,
            pin,
            minus,
            play,
            pause,
            prev,
            next,
            check,
            close_x,
        }
    }

    unsafe fn decode_signature_bmp(d2d_ctx: &ID2D1DeviceContext) -> (Option<ID2D1Bitmap1>, f32) {
        let Ok(img) = image::load_from_memory(SIGNATURE_PNG) else {
            return (None, 2.5);
        };
        let rgba_img = img.to_rgba8();
        let (w, h) = rgba_img.dimensions();
        let aspect = (w as f32) / (h.max(1) as f32);
        let mut bgra = Vec::with_capacity((w * h * 4) as usize);
        for px in rgba_img.pixels() {
            let a = px[3] as u16;
            let lum = (255u16.saturating_sub((px[0] as u16 + px[1] as u16 + px[2] as u16) / 3))
                .max(215) as u8;
            let r = ((lum as u16 * a) / 255) as u8;
            let g = (((lum as f32 * 0.96) as u16 * a) / 255) as u8;
            let b = (((lum as f32 * 0.88) as u16 * a) / 255) as u8;
            bgra.push(b);
            bgra.push(g);
            bgra.push(r);
            bgra.push(px[3]);
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            ..Default::default()
        };
        let bmp = d2d_ctx
            .CreateBitmap(
                D2D_SIZE_U { width: w, height: h },
                Some(bgra.as_ptr() as *const c_void),
                w * 4,
                &props,
            )
            .ok();
        (bmp, aspect)
    }

    fn fmt_time(secs: f64) -> String {
        let s = secs.max(0.0) as u64;
        format!("{}:{:02}", s / 60, s % 60)
    }

    fn local_clock_strings() -> (String, String) {
        unsafe {
            let st = GetLocalTime();
            let hhmm = format!("{:02}:{:02}", st.wHour, st.wMinute);
            let days = ["SUNDAY", "MONDAY", "TUESDAY", "WEDNESDAY", "THURSDAY", "FRIDAY", "SATURDAY"];
            let months = ["JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC"];
            let dname = days[(st.wDayOfWeek as usize).min(6)];
            let mname = months[(st.wMonth.saturating_sub(1) as usize).min(11)];
            let date = format!("{}, {} {}", dname, st.wDay, mname);
            (hhmm, date)
        }
    }

    impl NativeRenderer {
        pub fn new(hwnd_raw: isize, width: u32, height: u32, dpi_scale: f32) -> Self {
            unsafe {
                let mut d3d_device = None;
                let mut d3d_ctx = None;
                let levels = [D3D_FEATURE_LEVEL_11_0];
                D3D11CreateDevice(
                    None,
                    D3D_DRIVER_TYPE_HARDWARE,
                    None,
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                    Some(&levels),
                    D3D11_SDK_VERSION,
                    Some(&mut d3d_device),
                    None,
                    Some(&mut d3d_ctx),
                )
                .expect("D3D11CreateDevice failed");
                let d3d_device = d3d_device.unwrap();
                let d3d_ctx = d3d_ctx.unwrap();

                let dxgi_device: IDXGIDevice = d3d_device.cast().unwrap();
                let adapter = dxgi_device.GetAdapter().unwrap();
                let factory: IDXGIFactory2 = adapter.GetParent().unwrap();

                let w = width.max(1);
                let h = height.max(1);
                let desc = DXGI_SWAP_CHAIN_DESC1 {
                    Width: w,
                    Height: h,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    Stereo: false.into(),
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    Scaling: DXGI_SCALING_STRETCH,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    Flags: 0,
                };
                let hwnd = HWND(hwnd_raw as *mut c_void);
                let swap_chain = factory
                    .CreateSwapChainForHwnd(&d3d_device, hwnd, &desc, None, None)
                    .expect("CreateSwapChainForHwnd failed");

                // Explicit CULL_NONE rasterizer state (fixes D3D11 back-face culling + D2D scissor bleed)
                let rs_desc = D3D11_RASTERIZER_DESC {
                    FillMode: D3D11_FILL_SOLID,
                    CullMode: D3D11_CULL_NONE,
                    FrontCounterClockwise: false.into(),
                    DepthClipEnable: true.into(),
                    ScissorEnable: false.into(),
                    ..Default::default()
                };
                let mut rs_fullscreen = None;
                d3d_device
                    .CreateRasterizerState(&rs_desc, Some(&mut rs_fullscreen))
                    .unwrap();
                let rs_fullscreen = rs_fullscreen.unwrap();

                // Additive emissive blend for Lumn edge lighting (pure luminance, never darkens glass)
                let mut blend_desc = D3D11_BLEND_DESC::default();
                blend_desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                    BlendEnable: true.into(),
                    SrcBlend: D3D11_BLEND_SRC_ALPHA,
                    DestBlend: D3D11_BLEND_ONE,
                    BlendOp: D3D11_BLEND_OP_ADD,
                    SrcBlendAlpha: D3D11_BLEND_ZERO,
                    DestBlendAlpha: D3D11_BLEND_ONE,
                    BlendOpAlpha: D3D11_BLEND_OP_ADD,
                    RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
                };
                let mut blend_lumn = None;
                d3d_device
                    .CreateBlendState(&blend_desc, Some(&mut blend_lumn))
                    .unwrap();
                let blend_lumn = blend_lumn.unwrap();

                // Compile embedded HLSL SM 5.0 shaders
                let vs_bc = compile_shader(FULLSCREEN_VS, "vs_5_0");
                let ps_bg_bc = compile_shader(BACKDROP_PS, "ps_5_0");
                let ps_lumn_bc = compile_shader(LUMN_PS, "ps_5_0");

                let mut vs = None;
                d3d_device.CreateVertexShader(&vs_bc, None, Some(&mut vs)).unwrap();
                let mut ps_backdrop = None;
                d3d_device
                    .CreatePixelShader(&ps_bg_bc, None, Some(&mut ps_backdrop))
                    .unwrap();
                let mut ps_lumn = None;
                d3d_device
                    .CreatePixelShader(&ps_lumn_bc, None, Some(&mut ps_lumn))
                    .unwrap();

                let make_cb = |sz: usize| {
                    let bd = D3D11_BUFFER_DESC {
                        ByteWidth: sz as u32,
                        Usage: D3D11_USAGE_DEFAULT,
                        BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                        ..Default::default()
                    };
                    let mut buf = None;
                    d3d_device.CreateBuffer(&bd, None, Some(&mut buf)).unwrap();
                    buf.unwrap()
                };
                let cb_backdrop = make_cb(size_of::<BackdropCB>());
                let cb_lumn = make_cb(size_of::<LumnCB>());

                // Direct2D 1.1 device & context sharing the D3D11 device
                let d2d_factory: ID2D1Factory1 =
                    D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap();
                let d2d_device = d2d_factory.CreateDevice(&dxgi_device).unwrap();
                let d2d_ctx = d2d_device
                    .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                    .unwrap();
                d2d_ctx.SetDpi(96.0, 96.0);

                let brush = d2d_ctx.CreateSolidColorBrush(&rgba(1.0, 1.0, 1.0, 1.0), None).unwrap();
                let brush_lyric_dim = d2d_ctx.CreateSolidColorBrush(&rgba(1.0, 1.0, 1.0, 0.30), None).unwrap();
                let brush_lyric_sung = d2d_ctx.CreateSolidColorBrush(&rgba(1.0, 1.0, 1.0, 0.68), None).unwrap();
                let brush_lyric_curr = d2d_ctx.CreateSolidColorBrush(&rgba(1.0, 1.0, 1.0, 1.0), None).unwrap();

                let stroke_props = D2D1_STROKE_STYLE_PROPERTIES1 {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    miterLimit: 4.0,
                    transformType: D2D1_STROKE_TRANSFORM_TYPE_FIXED,
                    ..Default::default()
                };
                let stroke_round = d2d_factory.CreateStrokeStyle(&stroke_props, None).unwrap();

                // Cached Gaussian Blur effect for baking blurred Cinema backdrop on track change
                let blur_fx: ID2D1Effect = d2d_ctx.CreateEffect(&CLSID_D2D1GaussianBlur).unwrap();
                let _ = blur_fx.SetValue(
                    D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
                    D2D1_PROPERTY_TYPE_FLOAT,
                    &14.0_f32.to_ne_bytes(),
                );
                let _ = blur_fx.SetValue(
                    D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32,
                    D2D1_PROPERTY_TYPE_ENUM,
                    &1u32.to_ne_bytes(),
                );
                let _ = blur_fx.SetValue(
                    D2D1_GAUSSIANBLUR_PROP_OPTIMIZATION.0 as u32,
                    D2D1_PROPERTY_TYPE_ENUM,
                    &(D2D1_GAUSSIANBLUR_OPTIMIZATION_SPEED.0 as u32).to_ne_bytes(),
                );

                // Static UI gradients
                let grad_glass_rim = make_linear_gradient(
                    &d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(1.0, 1.0, 1.0, 0.16) },
                        D2D1_GRADIENT_STOP { position: 0.35, color: rgba(1.0, 1.0, 1.0, 0.085) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(1.0, 1.0, 1.0, 0.05) },
                    ],
                );
                let grad_vignette = make_radial_gradient(
                    &d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(0.031, 0.039, 0.063, 0.16) },
                        D2D1_GRADIENT_STOP { position: 0.72, color: rgba(0.020, 0.024, 0.039, 0.72) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.012, 0.016, 0.031, 0.92) },
                    ],
                );
                let grad_word_glow = make_radial_gradient(
                    &d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(1.0, 0.95, 0.80, 0.24) },
                        D2D1_GRADIENT_STOP { position: 0.55, color: rgba(1.0, 1.0, 1.0, 0.10) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(1.0, 1.0, 1.0, 0.0) },
                    ],
                );
                let grad_lumn_active = make_linear_gradient(
                    &d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(1.0, 1.0, 1.0, 0.24) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(0.984, 0.749, 0.141, 0.34) },
                    ],
                );

                let icons = build_all_icons(&d2d_factory);

                // DirectWrite typography matching v3.2.0
                let dwrite: IDWriteFactory =
                    DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).unwrap();
                let tf_ui = make_text_format(&dwrite, "Segoe UI", 12.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);
                let tf_ui_sm = make_text_format(&dwrite, "Segoe UI", 11.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);
                let tf_ui_xs = make_text_format(&dwrite, "Segoe UI", 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);
                let tf_ui_bold = make_text_format(&dwrite, "Segoe UI", 12.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false);
                let tf_ui_left = make_text_format(&dwrite, "Segoe UI", 12.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, false);
                let tf_ui_left_sm = make_text_format(&dwrite, "Segoe UI", 11.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, false);
                let tf_ui_right_sm = make_text_format(&dwrite, "Segoe UI", 11.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_TRAILING, false);
                let tf_title = make_text_format(&dwrite, "Segoe UI", 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, false);
                let tf_artist = make_text_format(&dwrite, "Segoe UI", 12.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, false);
                let tf_clock_norm = make_text_format(&dwrite, "Segoe UI", 42.0, DWRITE_FONT_WEIGHT_LIGHT, DWRITE_TEXT_ALIGNMENT_TRAILING, false);
                let tf_clock_date_norm = make_text_format(&dwrite, "Segoe UI", 11.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_TRAILING, false);
                let tf_clock_cinema = make_text_format(&dwrite, "Segoe UI", 58.0, DWRITE_FONT_WEIGHT_EXTRA_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);
                let tf_clock_date_cinema = make_text_format(&dwrite, "Segoe UI", 11.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);
                let tf_normal_lyric_dim = make_text_format(&dwrite, "Segoe UI", 15.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true);
                let tf_normal_lyric_active = make_text_format(&dwrite, "Segoe UI", 26.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true);
                let tf_lyric_dim = make_text_format(&dwrite, "Segoe UI", 23.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true);
                let tf_lyric_dim_center = make_text_format(&dwrite, "Segoe UI", 26.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, true);
                let tf_lyric_active = make_text_format(&dwrite, "Segoe UI", 40.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true);
                let tf_const_upcoming = make_text_format(&dwrite, "Segoe UI", 22.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);
                let tf_const_sung = make_text_format(&dwrite, "Segoe UI", 26.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);
                let tf_const_active = make_text_format(&dwrite, "Segoe UI", 38.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, false);

                let (sig_bmp, sig_aspect) = decode_signature_bmp(&d2d_ctx);

                let mut this = Self {
                    width: w,
                    height: h,
                    dpi_scale: dpi_scale.clamp(1.0, 3.0),
                    d3d_device,
                    d3d_ctx,
                    swap_chain,
                    rtv: None,
                    rs_fullscreen,
                    blend_lumn,
                    vs: vs.unwrap(),
                    ps_backdrop: ps_backdrop.unwrap(),
                    ps_lumn: ps_lumn.unwrap(),
                    cb_backdrop,
                    cb_lumn,
                    d2d_factory,
                    _d2d_device: d2d_device,
                    d2d_ctx,
                    d2d_target: None,
                    brush,
                    brush_lyric_dim,
                    brush_lyric_sung,
                    brush_lyric_curr,
                    stroke_round,
                    blur_fx,
                    grad_glass_rim,
                    grad_vignette,
                    grad_word_glow,
                    grad_lumn_active,
                    pal_grads: None,
                    icons,
                    dwrite,
                    tf_ui,
                    tf_ui_sm,
                    tf_ui_xs,
                    tf_ui_bold,
                    tf_ui_left,
                    tf_ui_left_sm,
                    tf_ui_right_sm,
                    tf_title,
                    tf_artist,
                    tf_clock_norm,
                    tf_clock_date_norm,
                    tf_clock_cinema,
                    tf_clock_date_cinema,
                    tf_normal_lyric_dim,
                    tf_normal_lyric_active,
                    tf_lyric_dim,
                    tf_lyric_dim_center,
                    tf_lyric_active,
                    tf_const_upcoming,
                    tf_const_sung,
                    tf_const_active,
                    sig_bmp,
                    sig_aspect,
                    cover_bmp: None,
                    cover_blur_bmp: None,
                    cover_brush: None,
                    cover_dims: (1.0, 1.0),
                    cover_ver: 0,
                    lyric_cache: None,
                };
                this.bind_backbuffer();
                this
            }
        }

        fn bind_backbuffer(&mut self) {
            unsafe {
                let back_tex: ID3D11Texture2D = self.swap_chain.GetBuffer(0).unwrap();
                let mut rtv = None;
                self.d3d_device
                    .CreateRenderTargetView(&back_tex, None, Some(&mut rtv))
                    .unwrap();
                self.rtv = rtv;

                let surface: IDXGISurface = self.swap_chain.GetBuffer(0).unwrap();
                let dpi = 96.0 * self.dpi_scale;
                let bp = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: dpi,
                    dpiY: dpi,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                    ..Default::default()
                };
                let target = self.d2d_ctx.CreateBitmapFromDxgiSurface(&surface, Some(&bp)).unwrap();
                self.d2d_ctx.SetTarget(&target);
                self.d2d_ctx.SetDpi(dpi, dpi);
                self.d2d_target = Some(target);
            }
        }

        pub fn set_dpi_scale(&mut self, scale: f32) {
            let s = scale.clamp(1.0, 3.0);
            if (s - self.dpi_scale).abs() < 0.01 {
                return;
            }
            self.dpi_scale = s;
            unsafe {
                self.d2d_ctx.SetTarget(None);
                self.d2d_target = None;
                self.rtv = None;
            }
            self.bind_backbuffer();
        }

        pub fn resize(&mut self, width: u32, height: u32) {
            if width == 0 || height == 0 || (width == self.width && height == self.height) {
                return;
            }
            self.width = width;
            self.height = height;
            unsafe {
                self.d2d_ctx.SetTarget(None);
                self.d2d_target = None;
                self.rtv = None;
                self.d3d_ctx.OMSetRenderTargets(None, None);
                self.d3d_ctx.Flush();
                let _ = self.swap_chain.ResizeBuffers(
                    0,
                    width,
                    height,
                    DXGI_FORMAT_B8G8R8A8_UNORM,
                    DXGI_SWAP_CHAIN_FLAG(0),
                );
            }
            self.bind_backbuffer();
        }

        unsafe fn bind_fullscreen_d3d_state(&self, w: f32, h: f32, blend: Option<&ID3D11BlendState>) {
            let vp = D3D11_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: w,
                Height: h,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            };
            let rtv = self.rtv.as_ref().unwrap();
            self.d3d_ctx.OMSetRenderTargets(Some(&[Some(rtv.clone())]), None);
            self.d3d_ctx.OMSetDepthStencilState(None, 0);
            self.d3d_ctx.OMSetBlendState(blend, None, 0xFFFF_FFFF);
            self.d3d_ctx.RSSetState(&self.rs_fullscreen);
            self.d3d_ctx.RSSetViewports(Some(&[vp]));
            self.d3d_ctx.RSSetScissorRects(None);
            self.d3d_ctx.IASetInputLayout(None);
            self.d3d_ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            self.d3d_ctx.GSSetShader(None, None);
            self.d3d_ctx.HSSetShader(None, None);
            self.d3d_ctx.DSSetShader(None, None);
        }

        fn ensure_palette_gradients(&mut self, pal: [[f32; 3]; 3]) {
            let key = [
                [(pal[0][0] * 100.0) as i32, (pal[0][1] * 100.0) as i32, (pal[0][2] * 100.0) as i32],
                [(pal[1][0] * 100.0) as i32, (pal[1][1] * 100.0) as i32, (pal[1][2] * 100.0) as i32],
                [(pal[2][0] * 100.0) as i32, (pal[2][1] * 100.0) as i32, (pal[2][2] * 100.0) as i32],
            ];
            if self.pal_grads.as_ref().map(|g| g.key == key).unwrap_or(false) {
                return;
            }
            let [c0, c1, c2] = pal;
            unsafe {
                let corona = make_radial_gradient(
                    &self.d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(c0[0], c0[1], c0[2], 0.42) },
                        D2D1_GRADIENT_STOP { position: 0.55, color: rgba(c1[0], c1[1], c1[2], 0.15) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(c0[0], c0[1], c0[2], 0.0) },
                    ],
                );
                let ring_bars = make_radial_gradient(
                    &self.d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.45, color: rgba(c0[0], c0[1], c0[2], 0.95) },
                        D2D1_GRADIENT_STOP { position: 0.78, color: rgba(c1[0], c1[1], c1[2], 0.98) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(1.0, 0.965, 0.84, 1.0) },
                    ],
                );
                let bar_fill = make_linear_gradient(
                    &self.d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(c1[0], c1[1], c1[2], 0.98) },
                        D2D1_GRADIENT_STOP { position: 0.55, color: rgba(c0[0], c0[1], c0[2], 0.96) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(c2[0], c2[1], c2[2], 0.92) },
                    ],
                );
                let bar_refl = make_linear_gradient(
                    &self.d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(c2[0], c2[1], c2[2], 0.34) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(c2[0], c2[1], c2[2], 0.0) },
                    ],
                );
                let sun = make_linear_gradient(
                    &self.d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(c1[0], c1[1], c1[2], 1.0) },
                        D2D1_GRADIENT_STOP { position: 0.55, color: rgba(c0[0], c0[1], c0[2], 0.98) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(c2[0], c2[1], c2[2], 0.95) },
                    ],
                );
                let play_accent = make_linear_gradient(
                    &self.d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(c0[0], c0[1], c0[2], 1.0) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(c1[0], c1[1], c1[2], 1.0) },
                    ],
                );
                let orb_core = make_radial_gradient(
                    &self.d2d_ctx,
                    &[
                        D2D1_GRADIENT_STOP { position: 0.0, color: rgba(c0[0], c0[1], c0[2], 0.28) },
                        D2D1_GRADIENT_STOP { position: 1.0, color: rgba(c0[0], c0[1], c0[2], 0.0) },
                    ],
                );
                self.pal_grads = Some(PaletteGradients {
                    key,
                    corona,
                    ring_bars,
                    bar_fill,
                    bar_refl,
                    sun,
                    play_accent,
                    orb_core,
                });
            }
        }

        fn sync_cover(&mut self, cover: Option<&DecodedCover>) {
            let Some(cov) = cover else {
                return;
            };
            if cov.version == self.cover_ver {
                return;
            }
            self.cover_ver = cov.version;
            self.cover_dims = (cov.width.max(1) as f32, cov.height.max(1) as f32);

            unsafe {
                let props = D2D1_BITMAP_PROPERTIES1 {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
                    ..Default::default()
                };
                if let Ok(bmp) = self.d2d_ctx.CreateBitmap(
                    D2D_SIZE_U { width: cov.width, height: cov.height },
                    Some(cov.bgra.as_ptr() as *const c_void),
                    cov.width * 4,
                    &props,
                ) {
                    let bprops = D2D1_BITMAP_BRUSH_PROPERTIES1 {
                        extendModeX: D2D1_EXTEND_MODE_CLAMP,
                        extendModeY: D2D1_EXTEND_MODE_CLAMP,
                        interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
                    };
                    self.cover_brush = self.d2d_ctx.CreateBitmapBrush(&bmp, Some(&bprops), None).ok();
                    self.bake_blurred_cover(&bmp);
                    self.cover_bmp = Some(bmp);
                }
            }
        }

        unsafe fn bake_blurred_cover(&mut self, src: &ID2D1Bitmap1) {
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            let Ok(tmp) = self.d2d_ctx.CreateBitmap(D2D_SIZE_U { width: 256, height: 256 }, None, 0, &props) else {
                return;
            };
            let Ok(dst) = self.d2d_ctx.CreateBitmap(D2D_SIZE_U { width: 256, height: 256 }, None, 0, &props) else {
                return;
            };

            self.d2d_ctx.SetTarget(&tmp);
            self.d2d_ctx.SetDpi(96.0, 96.0);
            self.d2d_ctx.BeginDraw();
            self.d2d_ctx.SetTransform(&Matrix3x2::identity());
            self.d2d_ctx.Clear(Some(&rgba(0.02, 0.024, 0.04, 1.0)));
            self.d2d_ctx.DrawBitmap(
                src,
                Some(&D2D_RECT_F { left: 0.0, top: 0.0, right: 256.0, bottom: 256.0 }),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
            let _ = self.d2d_ctx.EndDraw(None, None);

            self.blur_fx.SetInput(0, &tmp, true);
            self.d2d_ctx.SetTarget(&dst);
            self.d2d_ctx.BeginDraw();
            self.d2d_ctx.Clear(Some(&rgba(0.02, 0.024, 0.04, 1.0)));
            if let Ok(out_img) = self.blur_fx.GetOutput() {
                self.d2d_ctx.DrawImage(
                    &out_img,
                    None,
                    Some(&D2D_RECT_F { left: 0.0, top: 0.0, right: 256.0, bottom: 256.0 }),
                    D2D1_INTERPOLATION_MODE_LINEAR,
                    D2D1_COMPOSITE_MODE_SOURCE_OVER,
                );
            }
            let _ = self.d2d_ctx.EndDraw(None, None);

            if let Some(target) = &self.d2d_target {
                self.d2d_ctx.SetTarget(target);
            }
            let dpi = 96.0 * self.dpi_scale;
            self.d2d_ctx.SetDpi(dpi, dpi);
            self.cover_blur_bmp = Some(dst);
        }

        unsafe fn draw_text(&self, text: &str, tf: &IDWriteTextFormat, rect: RectF, color: D2D1_COLOR_F) {
            let wide: Vec<u16> = text.encode_utf16().collect();
            self.brush.SetColor(&color);
            self.d2d_ctx.DrawText(
                &wide,
                tf,
                &D2D_RECT_F {
                    left: rect.x,
                    top: rect.y,
                    right: rect.x + rect.w,
                    bottom: rect.y + rect.h,
                },
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
        }

        unsafe fn draw_icon_stroke(
            &self,
            geo: &ID2D1PathGeometry1,
            cx: f32,
            cy: f32,
            size_px: f32,
            col: D2D1_COLOR_F,
            stroke_w: f32,
        ) {
            let s = size_px / 24.0;
            let xform = Matrix3x2 {
                M11: s,
                M12: 0.0,
                M21: 0.0,
                M22: s,
                M31: cx - size_px * 0.5,
                M32: cy - size_px * 0.5,
            };
            self.brush.SetColor(&col);
            self.d2d_ctx.SetTransform(&xform);
            self.d2d_ctx.DrawGeometry(geo, &self.brush, stroke_w, &self.stroke_round);
            self.d2d_ctx.SetTransform(&Matrix3x2::identity());
        }

        unsafe fn draw_icon_fill(
            &self,
            geo: &ID2D1PathGeometry1,
            cx: f32,
            cy: f32,
            size_px: f32,
            col: D2D1_COLOR_F,
        ) {
            let s = size_px / 24.0;
            let xform = Matrix3x2 {
                M11: s,
                M12: 0.0,
                M21: 0.0,
                M22: s,
                M31: cx - size_px * 0.5,
                M32: cy - size_px * 0.5,
            };
            self.brush.SetColor(&col);
            self.d2d_ctx.SetTransform(&xform);
            self.d2d_ctx.FillGeometry(geo, &self.brush, None);
            self.d2d_ctx.SetTransform(&Matrix3x2::identity());
        }

        unsafe fn draw_smoked_glass(
            &self,
            rect: RectF,
            radius: f32,
            tier: GlassTier,
            hovered: bool,
            ring_color: Option<D2D1_COLOR_F>,
        ) {
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.x,
                    top: rect.y,
                    right: rect.x + rect.w,
                    bottom: rect.y + rect.h,
                },
                radiusX: radius,
                radiusY: radius,
            };
            let bg = match (tier, hovered) {
                (GlassTier::Thin, true) => rgba(0.094, 0.102, 0.133, 0.72),
                (GlassTier::Thin, false) => rgba(0.055, 0.059, 0.078, 0.58),
                (GlassTier::Regular, true) => rgba(0.075, 0.082, 0.110, 0.76),
                (GlassTier::Regular, false) => rgba(0.051, 0.055, 0.075, 0.68),
                (GlassTier::Thick, _) => rgba(0.043, 0.047, 0.067, 0.84),
                (GlassTier::Clock, _) => rgba(0.047, 0.051, 0.071, 0.48),
            };
            self.brush.SetColor(&bg);
            self.d2d_ctx.FillRoundedRectangle(&rr, &self.brush);

            if let Some(rc) = ring_color {
                self.brush.SetColor(&rc);
                self.d2d_ctx.DrawRoundedRectangle(&rr, &self.brush, 1.2, None);
            } else if hovered {
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.16));
                self.d2d_ctx.DrawRoundedRectangle(&rr, &self.brush, 1.0, None);
            } else {
                self.grad_glass_rim.SetStartPoint(D2D_POINT_2F { x: rect.x, y: rect.y });
                self.grad_glass_rim.SetEndPoint(D2D_POINT_2F { x: rect.x, y: rect.y + rect.h });
                self.d2d_ctx.DrawRoundedRectangle(&rr, &self.grad_glass_rim, 1.0, None);
            }
        }

        unsafe fn draw_cover_circle(&self, cx: f32, cy: f32, r: f32, angle_rad: f32) -> bool {
            let Some(cb) = &self.cover_brush else {
                return false;
            };
            let (bw, bh) = self.cover_dims;
            let s = (2.0 * r) / bw.min(bh).max(1.0);
            let (sa, ca) = angle_rad.sin_cos();
            let hw = bw * 0.5;
            let hh = bh * 0.5;
            // Center -> scale -> rotate -> translate to (cx, cy)
            let m11 = ca * s;
            let m12 = sa * s;
            let m21 = -sa * s;
            let m22 = ca * s;
            let xform = Matrix3x2 {
                M11: m11,
                M12: m12,
                M21: m21,
                M22: m22,
                M31: cx - (hw * m11 + hh * m21),
                M32: cy - (hw * m12 + hh * m22),
            };
            cb.SetTransform(&xform);
            self.d2d_ctx.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: r,
                    radiusY: r,
                },
                cb,
            );
            true
        }

        unsafe fn draw_cover_rounded(&self, rect: RectF, radius: f32) -> bool {
            let Some(cb) = &self.cover_brush else {
                return false;
            };
            let (bw, bh) = self.cover_dims;
            let scale = (rect.w / bw).max(rect.h / bh);
            let ox = rect.x + (rect.w - bw * scale) * 0.5;
            let oy = rect.y + (rect.h - bh * scale) * 0.5;
            cb.SetTransform(&Matrix3x2 {
                M11: scale,
                M12: 0.0,
                M21: 0.0,
                M22: scale,
                M31: ox,
                M32: oy,
            });
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: rect.x,
                        top: rect.y,
                        right: rect.x + rect.w,
                        bottom: rect.y + rect.h,
                    },
                    radiusX: radius,
                    radiusY: radius,
                },
                cb,
            );
            true
        }

        pub fn render(&mut self, state: &mut AppState, audio: &AudioFrame, media: &MediaState, sp: &SpotifyState) {
            let now = std::time::Instant::now();
            let dt = (now - state.last_frame).as_secs_f32().clamp(0.001, 0.05);
            state.last_frame = now;
            let t = (now - state.start_time).as_secs_f32();

            self.sync_cover(media.cover.as_ref());

            let phys_w = self.width as f32;
            let phys_h = self.height as f32;
            let w = phys_w / self.dpi_scale;
            let h = phys_h / self.dpi_scale;

            // Musical ambient fallback matching v3.2.0 sampleAudio() when no live audio
            let live = audio.active && (audio.bass > 0.006 || audio.mid > 0.008);
            let sens = state.sensitivity.clamp(0.4, 2.4);
            let sm = state.smoothing.clamp(0.30, 0.95);
            let sm_inv = 1.0 - sm;
            let mut wave = [0.0f32; 128];
            let (bass, mid, high, energy) = if live {
                for i in 0..128 {
                    let target = (audio.freq[i] * sens).clamp(0.0, 1.0);
                    state.smooth_freq[i] = state.smooth_freq[i] * sm + target * sm_inv;
                }
                for i in 0..128 {
                    wave[i] = (audio.wave[i] * sens).clamp(-1.0, 1.0);
                }
                let b = (audio.bass * sens).clamp(0.0, 1.0);
                let m = (audio.mid * sens).clamp(0.0, 1.0);
                let hi = (audio.high * sens).clamp(0.0, 1.0);
                (b, m, hi, ((b + m + hi) / 3.0).clamp(0.0, 1.0))
            } else {
                let beat_phase = (t * 1.8) % 1.0;
                let kick_pulse = (-beat_phase * 6.5).exp() * 0.65;
                let mut b_acc = 0.0f32;
                let mut m_acc = 0.0f32;
                let mut h_acc = 0.0f32;
                for i in 0..128 {
                    let norm = i as f32 / 128.0;
                    let bass_env = (-norm * 6.5).exp() * (0.42 + kick_pulse);
                    let mid_wave = (t * 2.4 + i as f32 * 0.19).sin() * 0.18
                        + (t * 1.3 - i as f32 * 0.11).cos() * 0.14;
                    let high_spark = if norm > 0.45 {
                        (t * 5.2 + i as f32 * 0.7).sin().max(0.0) * 0.16
                    } else {
                        0.0
                    };
                    let target = ((bass_env + mid_wave.max(0.0) + high_spark) * (210.0 / 255.0) * sens).clamp(0.0, 1.0);
                    state.smooth_freq[i] = state.smooth_freq[i] * sm + target * sm_inv;
                    if i < 12 {
                        b_acc += state.smooth_freq[i];
                    } else if i <= 70 {
                        m_acc += state.smooth_freq[i];
                    } else {
                        h_acc += state.smooth_freq[i];
                    }
                    wave[i] = ((t * 7.0 + i as f32 * 0.18).sin() * (0.18 + kick_pulse * 0.27)
                        + (t * 3.1 + i as f32 * 0.07).cos() * 0.11)
                        .clamp(-1.0, 1.0);
                }
                let b = (b_acc / 12.0).clamp(0.0, 1.0);
                let m = (m_acc / 59.0).clamp(0.0, 1.0);
                let hi = (h_acc / 57.0).clamp(0.0, 1.0);
                (b, m, hi, (b * 0.5 + m * 0.35 + hi * 0.15).clamp(0.0, 1.0))
            };

            let is_beat = (bass - state.last_bass_avg > 0.11) && (bass > 0.42);
            state.last_bass_avg = state.last_bass_avg * 0.82 + bass * 0.18;

            if media.is_playing || live {
                state.ring_angle = (state.ring_angle + dt * 0.27) % std::f32::consts::TAU;
            }

            // Advance Lumn CCW phase (3.2 s/rev at 1.0x speed)
            let rev_sec = (3.2 / state.lumn.speed.max(0.25)).max(0.6);
            state.lumn.phase = (state.lumn.phase - (std::f32::consts::TAU / rev_sec) * dt)
                .rem_euclid(std::f32::consts::TAU);
            if bass > state.lumn.beat_env {
                state.lumn.beat_env += (bass - state.lumn.beat_env) * (dt * 18.0).min(1.0);
            } else {
                state.lumn.beat_env *= (1.0 - dt * 6.5).max(0.0);
            }

            let pal = state.active_palette(media.cover.as_ref().map(|c| c.palette));
            self.ensure_palette_gradients(pal);
            let [c0, c1, c2] = pal;

            // Update waterfall history (56 pts x 28 rows)
            if state.viz == VizId::Waterfall && !state.cinema_mode {
                let mut row = [0.0f32; 56];
                for i in 0..56 {
                    let u = i as f32 / 55.0;
                    let bell = 0.35 + (u * std::f32::consts::PI).sin() * 0.95;
                    let idx = ((i * 96) / 56).min(127);
                    row[i] = (state.smooth_freq[idx] * bell).clamp(0.0, 1.2);
                }
                state.waterfall_rows.pop();
                state.waterfall_rows.insert(0, row);
            }

            // Spawn SolarRing beat shockwaves
            if state.viz == VizId::SolarRing && !state.cinema_mode {
                let base_r = w.min(h) * 0.155;
                if is_beat && state.shockwaves.len() < 8 {
                    state.shockwaves.push(Shockwave {
                        r: base_r * 1.05,
                        alpha: 0.55,
                        speed: 2.6 + bass * 2.5,
                    });
                }
                for sw in &mut state.shockwaves {
                    sw.r += sw.speed * (dt * 60.0);
                    sw.alpha *= 0.96_f32.powf(dt * 60.0);
                }
                state.shockwaves.retain(|sw| sw.alpha > 0.02);
            }

            state.hits.clear();

            unsafe {
                // =============================================================
                // PASS 1: D3D11 Clear + HLSL Obsidian Aurora Backdrop
                // =============================================================
                self.bind_fullscreen_d3d_state(phys_w, phys_h, None);
                self.d3d_ctx.ClearRenderTargetView(
                    self.rtv.as_ref().unwrap(),
                    &[0.0314, 0.0353, 0.0510, 1.0],
                );
                let bg_void = !state.cinema_mode && state.backdrop_mode == BackdropMode::Void;
                let bg_cb = BackdropCB {
                    res: [phys_w, phys_h],
                    time: t,
                    bass: if bg_void { 0.0 } else { bass },
                    col0: if bg_void { [0.0, 0.0, 0.0, 0.0] } else { [c0[0], c0[1], c0[2], energy] },
                    col1: if bg_void { [0.0, 0.0, 0.0, 0.0] } else { [c1[0], c1[1], c1[2], if state.cinema_mode { 1.0 } else { 0.0 }] },
                    col2: if bg_void { [0.0, 0.0, 0.0, 0.0] } else { [c2[0], c2[1], c2[2], if state.album_mood_sync { 1.0 } else { 0.0 }] },
                    misc: [if state.cinema_card_mode { 0.0 } else { 1.0 }, 0.0, 0.0, 0.0],
                };
                self.d3d_ctx.UpdateSubresource(
                    &self.cb_backdrop,
                    0,
                    None,
                    &bg_cb as *const _ as *const c_void,
                    0,
                    0,
                );
                self.d3d_ctx.VSSetShader(&self.vs, None);
                self.d3d_ctx.PSSetShader(&self.ps_backdrop, None);
                self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_backdrop.clone())]));
                self.d3d_ctx.Draw(3, 0);

                // =============================================================
                // PASS 2: Direct2D / DirectWrite Visualizers, Cinema & UI
                // =============================================================
                self.d2d_ctx.BeginDraw();
                self.d2d_ctx.SetTransform(&Matrix3x2::identity());

                if state.cinema_mode {
                    self.draw_verci_cinema(state, media, w, h, c0, c1);
                } else {
                    if state.backdrop_mode == BackdropMode::Album {
                        self.draw_album_blur_backdrop(w, h, 0.42);
                    }
                    self.draw_visualizer(state, &wave, bass, high, t, dt, w, h, c0, c1, c2);
                    if state.music_object != MusicObject::None {
                        self.draw_music_object(state, media, bass, t, w, h, c0, c1, c2);
                    }
                    if state.show_normal_lyrics && !media.lyrics.is_empty() {
                        self.draw_normal_lyrics(media, w, h);
                    }
                }

                if !state.hide_chrome {
                    self.draw_top_bar(state, media, sp, c0);
                    if !state.cinema_mode {
                        if state.show_clock {
                            self.draw_clock_normal(w);
                        }
                        self.draw_media_dock_normal(state, media, w, h, c0, c1);
                        self.draw_signature(w, h);
                        self.draw_quick_viz_bar(state, w, h, c0);
                    }
                    if state.lumn.panel_open {
                        self.draw_lumn_panel(state, w, c0);
                    }
                    if state.playlist_drawer_open && !state.cinema_mode {
                        self.draw_playlist_drawer(state, media, sp, w, h, c0);
                    }
                    if state.studio_drawer_open {
                        self.draw_studio_drawer(state, h, c0, bass, mid, high);
                    }
                    if state.spotify_panel_open {
                        self.draw_spotify_panel(state, media, sp, w, h, c0);
                    }
                }

                if now < state.toast_until && !state.toast_msg.is_empty() {
                    let tw = (state.toast_msg.len() as f32 * 7.6 + 34.0).clamp(130.0, 340.0);
                    let ty = if state.cinema_mode { 16.0 } else { 64.0 };
                    let r = RectF { x: (w - tw) * 0.5, y: ty, w: tw, h: 30.0 };
                    self.draw_smoked_glass(r, 15.0, GlassTier::Thick, false, None);
                    self.draw_text(&state.toast_msg, &self.tf_ui_sm, r, rgba(1.0, 1.0, 1.0, 0.94));
                }

                let _ = self.d2d_ctx.EndDraw(None, None);

                // =============================================================
                // PASS 3: D3D11 HLSL Lumn Hollow-Frame SDF Edge Lighting Overlay
                // =============================================================
                if state.lumn.enabled {
                    self.bind_fullscreen_d3d_state(phys_w, phys_h, Some(&self.blend_lumn));
                    let use_manual = !state.lumn.album_sync && state.lumn.manual_color_idx != 0;
                    let lc0 = if state.lumn.album_sync { c0 } else { state.lumn.manual_color };
                    let lumn_cb = LumnCB {
                        res: [phys_w, phys_h],
                        time: t,
                        phase: state.lumn.phase,
                        params: [
                            state.lumn.thickness * self.dpi_scale,
                            state.lumn.spread * self.dpi_scale,
                            state.lumn.brightness,
                            1.0,
                        ],
                        audio: [
                            bass,
                            state.lumn.beat_env,
                            if state.lumn.audio_pulse { 1.0 } else { 0.0 },
                            state.lumn.mode as u32 as f32,
                        ],
                        flags: [
                            if state.lumn.album_sync { 1.0 } else { 0.0 },
                            if use_manual { 1.0 } else { 0.0 },
                            0.0,
                            0.0,
                        ],
                        col0: [lc0[0], lc0[1], lc0[2], 1.0],
                        col1: [c1[0], c1[1], c1[2], 1.0],
                    };
                    self.d3d_ctx.UpdateSubresource(
                        &self.cb_lumn,
                        0,
                        None,
                        &lumn_cb as *const _ as *const c_void,
                        0,
                        0,
                    );
                    self.d3d_ctx.VSSetShader(&self.vs, None);
                    self.d3d_ctx.PSSetShader(&self.ps_lumn, None);
                    self.d3d_ctx.PSSetConstantBuffers(0, Some(&[Some(self.cb_lumn.clone())]));
                    self.d3d_ctx.Draw(3, 0);
                }

                let _ = self.swap_chain.Present(1, DXGI_PRESENT(0));
            }
        }

        #[allow(clippy::too_many_arguments)]
        fn draw_visualizer(
            &mut self,
            state: &mut AppState,
            wave: &[f32; 128],
            bass: f32,
            high: f32,
            t: f32,
            dt: f32,
            w: f32,
            h: f32,
            c0: [f32; 3],
            c1: [f32; 3],
            c2: [f32; 3],
        ) {
            let cx = w * 0.5;
            let cy = h * 0.5;
            let min_dim = w.min(h);
            let grads = self.pal_grads.as_ref().unwrap();
            let freq = &state.smooth_freq;

            unsafe {
                match state.viz {
                    VizId::SolarRing => {
                        let base_r = (min_dim * 0.155).clamp(72.0, 148.0);
                        let r = base_r * (1.0 + bass * 0.085);

                        // Smooth radial gradient corona (zero banding)
                        let glow_r = r * (1.75 + 0.65 * state.glow_intensity.clamp(0.0, 1.8));
                        if state.glow_intensity > 0.05 {
                            grads.corona.SetCenter(D2D_POINT_2F { x: cx, y: cy });
                            grads.corona.SetRadiusX(glow_r);
                            grads.corona.SetRadiusY(glow_r);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F { x: cx, y: cy },
                                    radiusX: glow_r,
                                    radiusY: glow_r,
                                },
                                &grads.corona,
                            );
                        }

                        // Beat-spawned expanding shockwave rings
                        for sw in &state.shockwaves {
                            self.brush.SetColor(&rgba(c1[0], c1[1], c1[2], sw.alpha));
                            self.d2d_ctx.DrawEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F { x: cx, y: cy },
                                    radiusX: sw.r,
                                    radiusY: sw.r,
                                },
                                &self.brush,
                                2.0,
                                None,
                            );
                        }

                        // Mirrored radial bars scaled by Bar Density (48..144)
                        let bars = ((96.0 * state.bar_density.clamp(0.5, 1.5)).round() as usize).clamp(48, 144) & !1;
                        let stroke_w = ((std::f32::consts::TAU * r) / bars as f32 * 0.52).max(1.8);
                        let max_bar = base_r * 0.88;
                        grads.ring_bars.SetCenter(D2D_POINT_2F { x: cx, y: cy });
                        grads.ring_bars.SetRadiusX(r + max_bar);
                        grads.ring_bars.SetRadiusY(r + max_bar);

                        for i in 0..bars {
                            let half = bars / 2;
                            let idx = if i < half { i } else { bars - 1 - i };
                            let fidx = ((idx * 90) / half).min(127);
                            let mag = freq[fidx];
                            let len = 6.0 + mag.powf(1.35) * max_bar;
                            let ang = (i as f32 / bars as f32) * std::f32::consts::TAU
                                - std::f32::consts::FRAC_PI_2;
                            let (sa, ca) = ang.sin_cos();
                            let p0 = D2D_POINT_2F { x: cx + ca * (r + 4.0), y: cy + sa * (r + 4.0) };
                            let p1 = D2D_POINT_2F { x: cx + ca * (r + 4.0 + len), y: cy + sa * (r + 4.0 + len) };
                            self.d2d_ctx.DrawLine(p0, p1, &grads.ring_bars, stroke_w, &self.stroke_round);
                        }

                        // Circularly clipped spinning album cover (zero mask ring!)
                        if !self.draw_cover_circle(cx, cy, r - 1.0, state.ring_angle) {
                            self.brush.SetColor(&rgba(0.04, 0.045, 0.07, 0.96));
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r },
                                &self.brush,
                            );
                        }

                        // 2.5px luminous rim
                        self.brush.SetColor(&rgba(c1[0], c1[1], c1[2], 0.86));
                        self.d2d_ctx.DrawEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r },
                            &self.brush,
                            2.5,
                            None,
                        );
                    }

                    VizId::SpectrumBars => {
                        let count = ((44.0 * state.bar_density.clamp(0.5, 1.5)).round() as usize).clamp(24, 68);
                        let total_w = (w * 0.78).min(860.0);
                        let gap = if count > 52 { 4.0 } else { 6.0 };
                        let bar_w = ((total_w - gap * (count as f32 - 1.0)) / count as f32).max(4.0);
                        let start_x = (w - total_w) * 0.5;
                        let base_y = h * 0.62;
                        let max_h = h * 0.34;
                        let rad = (bar_w * 0.5).min(6.0);

                        for i in 0..count {
                            let fidx = ((i * 105) / count).min(127);
                            let mag = freq[fidx];
                            let bh = (5.0 + mag.powf(1.15) * max_h).min(max_h);

                            if bh > state.peak_caps[i] {
                                state.peak_caps[i] = bh;
                            } else {
                                state.peak_caps[i] = (state.peak_caps[i] - 1.6 * (dt * 60.0)).max(bh);
                            }

                            let x = start_x + i as f32 * (bar_w + gap);

                            // Vertical 3-stop gradient bar
                            grads.bar_fill.SetStartPoint(D2D_POINT_2F { x, y: base_y - max_h });
                            grads.bar_fill.SetEndPoint(D2D_POINT_2F { x, y: base_y });
                            self.d2d_ctx.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: D2D_RECT_F { left: x, top: base_y - bh, right: x + bar_w, bottom: base_y },
                                    radiusX: rad,
                                    radiusY: rad,
                                },
                                &grads.bar_fill,
                            );

                            // Floating white peak-hold cap
                            let cap_y = base_y - state.peak_caps[i] - 7.0;
                            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.85));
                            self.d2d_ctx.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: D2D_RECT_F { left: x, top: cap_y, right: x + bar_w, bottom: cap_y + 3.0 },
                                    radiusX: 1.5,
                                    radiusY: 1.5,
                                },
                                &self.brush,
                            );

                            // Fading reflection below baseline
                            let rh = bh * 0.36;
                            grads.bar_refl.SetStartPoint(D2D_POINT_2F { x, y: base_y + 6.0 });
                            grads.bar_refl.SetEndPoint(D2D_POINT_2F { x, y: base_y + 6.0 + rh });
                            self.d2d_ctx.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: D2D_RECT_F { left: x, top: base_y + 6.0, right: x + bar_w, bottom: base_y + 6.0 + rh },
                                    radiusX: rad,
                                    radiusY: rad,
                                },
                                &grads.bar_refl,
                            );
                        }
                    }

                    VizId::PlasmaOrb => {
                        // True 3D Fibonacci sphere (300 pts, back-to-front Z-sorted) + ambient core glow
                        let base_r = (min_dim * 0.22).clamp(90.0, 190.0);
                        if state.glow_intensity > 0.05 {
                            let orb_g = base_r * (1.2 + 0.55 * state.glow_intensity.clamp(0.0, 1.8));
                            grads.orb_core.SetCenter(D2D_POINT_2F { x: cx, y: cy });
                            grads.orb_core.SetRadiusX(orb_g);
                            grads.orb_core.SetRadiusY(orb_g);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F { x: cx, y: cy },
                                    radiusX: orb_g,
                                    radiusY: orb_g,
                                },
                                &grads.orb_core,
                            );
                        }

                        let rot_y = t * 0.55;
                        let rot_x = (t * 0.3).sin() * 0.35;
                        let (sy, cy_r) = rot_y.sin_cos();
                        let (sx, cx_r) = rot_x.sin_cos();

                        let mut projected: Vec<(f32, f32, f32, f32, bool)> = Vec::with_capacity(state.fib_sphere.len());
                        for (i, &(px, py, pz)) in state.fib_sphere.iter().enumerate() {
                            let f = freq[(i * 96 / state.fib_sphere.len()).min(127)];
                            let boost = 1.0 + (1.0 - py.abs()) * bass * 0.42 + py.abs() * high * 0.55 + f * 0.35;
                            let x0 = px * base_r * boost;
                            let y0 = py * base_r * boost;
                            let z0 = pz * base_r * boost;

                            let x1 = x0 * cy_r - z0 * sy;
                            let z1 = x0 * sy + z0 * cy_r;
                            let y2 = y0 * cx_r - z1 * sx;
                            let z2 = y0 * sx + z1 * cx_r;

                            let p = 600.0 / (600.0 + z2).max(80.0);
                            let sx_p = cx + x1 * p;
                            let sy_p = cy + y2 * p;
                            let dot_r = (2.2 + f * 3.2) * p;
                            projected.push((z2, sx_p, sy_p, dot_r, z2 < 0.0));
                        }
                        projected.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

                        for &(z2, px, py, dr, front) in &projected {
                            let alpha = ((1.0 - (z2 / (base_r * 1.8))) * 0.55 + 0.35).clamp(0.18, 0.96);
                            let col = if front { c0 } else { c2 };
                            self.brush.SetColor(&rgba(col[0], col[1], col[2], alpha));
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F { x: px, y: py },
                                    radiusX: dr,
                                    radiusY: dr,
                                },
                                &self.brush,
                            );
                        }
                    }

                    VizId::FluidWave => {
                        // True additive 7-blob orbiting nebula plasma matching v3.2.0
                        let cols = [c0, c1, c2];
                        self.d2d_ctx.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_ADD);
                        let mx = if state.mouse_x >= 0.0 { (state.mouse_x - cx) * 0.10 } else { 0.0 };
                        let my = if state.mouse_y >= 0.0 { (state.mouse_y - cy) * 0.10 } else { 0.0 };
                        for i in 0..7 {
                            let fi = i as f32;
                            let ang = t * (0.32 + fi * 0.06) + fi * 1.15;
                            let f = freq[(i * 14).min(127)];
                            let orbit_x = w * 0.22 * (ang * 0.85).cos() + mx * (0.4 + fi * 0.1);
                            let orbit_y = h * 0.18 * (ang * 1.15).sin() + my * (0.4 + fi * 0.1);
                            let bx = cx + orbit_x;
                            let by = cy + orbit_y;
                            let rad = min_dim * (0.16 + f * 0.22 + bass * 0.08);
                            let ca = cols[i % 3];
                            let cb = cols[(i + 1) % 3];
                            let blob_grad = make_radial_gradient(
                                &self.d2d_ctx,
                                &[
                                    D2D1_GRADIENT_STOP { position: 0.0, color: rgba(ca[0], ca[1], ca[2], 0.44) },
                                    D2D1_GRADIENT_STOP { position: 0.55, color: rgba(cb[0], cb[1], cb[2], 0.18) },
                                    D2D1_GRADIENT_STOP { position: 1.0, color: rgba(cb[0], cb[1], cb[2], 0.0) },
                                ],
                            );
                            blob_grad.SetCenter(D2D_POINT_2F { x: bx, y: by });
                            blob_grad.SetRadiusX(rad);
                            blob_grad.SetRadiusY(rad);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F { x: bx, y: by },
                                    radiusX: rad,
                                    radiusY: rad,
                                },
                                &blob_grad,
                            );
                        }
                        self.d2d_ctx.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
                    }

                    VizId::Waterfall => {
                        // 56 pts x 28 rows, back-to-front with perspective taper & opaque dark occlusion fill
                        let rows = state.waterfall_rows.len();
                        let top_y = h * 0.24;
                        let span_y = h * 0.54;
                        for r in (0..rows).rev() {
                            let depth = r as f32 / (rows.max(1) as f32);
                            let scale = 1.0 - depth * 0.52;
                            let row_w = (w * 0.76) * scale;
                            let x0 = (w - row_w) * 0.5;
                            let base_y = top_y + (1.0 - depth) * span_y;
                            let row = &state.waterfall_rows[r];

                            if let Ok(geo) = self.d2d_factory.CreatePathGeometry() {
                                if let Ok(sink) = geo.Open() {
                                    let first_y = base_y - row[0] * 115.0 * scale;
                                    sink.BeginFigure(D2D_POINT_2F { x: x0, y: base_y + 18.0 }, D2D1_FIGURE_BEGIN_FILLED);
                                    sink.AddLine(D2D_POINT_2F { x: x0, y: first_y });
                                    for i in 1..56 {
                                        let u = i as f32 / 55.0;
                                        let x = x0 + u * row_w;
                                        let y = base_y - row[i] * 115.0 * scale;
                                        sink.AddLine(D2D_POINT_2F { x, y });
                                    }
                                    sink.AddLine(D2D_POINT_2F { x: x0 + row_w, y: base_y + 18.0 });
                                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                                    let _ = sink.Close();

                                    self.brush.SetColor(&rgba(0.024, 0.027, 0.051, 0.78));
                                    self.d2d_ctx.FillGeometry(&geo, &self.brush, None);
                                }
                            }

                            let col = if r < 4 { c1 } else if r < 12 { c0 } else { c2 };
                            let alpha = (1.0 - depth * 0.72).max(0.18);
                            let lw = if r < 3 { 2.2 } else { 1.3 };
                            self.brush.SetColor(&rgba(col[0], col[1], col[2], alpha));
                            let mut prev = D2D_POINT_2F::default();
                            for i in 0..56 {
                                let u = i as f32 / 55.0;
                                let pt = D2D_POINT_2F {
                                    x: x0 + u * row_w,
                                    y: base_y - row[i] * 115.0 * scale,
                                };
                                if i > 0 {
                                    self.d2d_ctx.DrawLine(prev, pt, &self.brush, lw, &self.stroke_round);
                                }
                                prev = pt;
                            }
                        }
                    }

                    VizId::Oscilloscope => {
                        // 3-layer Lissajous vector oscilloscope matching v3.2.0
                        let cols = [c0, c1, c2];
                        let size = (min_dim * 0.25).clamp(110.0, 230.0);
                        let samples = 140usize;
                        for layer in 0..3 {
                            let lf = layer as f32;
                            let col = cols[layer];
                            let alpha = (0.85 - lf * 0.20).max(0.30);
                            let lw = (2.4 - lf * 0.5).max(1.2);
                            self.brush.SetColor(&rgba(col[0], col[1], col[2], alpha));
                            let mut prev = D2D_POINT_2F::default();
                            for i in 0..=samples {
                                let theta = (i as f32 / samples as f32) * std::f32::consts::TAU;
                                let idx_a = i % 128;
                                let idx_b = (i + 42 + layer * 18) % 128;
                                let wa = wave[idx_a];
                                let wb = wave[idx_b];
                                let x = cx + ((theta * (2.0 + lf) + t).cos() * 0.55 + wa * 0.85) * size;
                                let y = cy + ((theta * (3.0 + lf) - t * 1.2).sin() * 0.55 + wb * 0.85) * size;
                                let pt = D2D_POINT_2F { x, y };
                                if i > 0 {
                                    self.d2d_ctx.DrawLine(prev, pt, &self.brush, lw, &self.stroke_round);
                                }
                                prev = pt;
                            }
                        }
                    }

                    VizId::Particles => {
                        // Unified 3D Z-depth ember starfield (160 particles, 3-color cycle)
                        let cols = [c0, c1, c2];
                        let speed = (0.003 + bass * 0.022) * (dt * 60.0);
                        for p in &mut state.particles {
                            p.z -= speed;
                            if p.z <= 0.05 {
                                p.z = 1.0;
                            }
                            let sx = cx + (p.x / p.z) * (w * 0.42);
                            let sy = cy + (p.y / p.z) * (h * 0.42);
                            if sx < -20.0 || sx > w + 20.0 || sy < -20.0 || sy > h + 20.0 {
                                continue;
                            }
                            let rad = ((1.0 - p.z) * p.size * (1.2 + high * 2.2)).max(0.8);
                            let alpha = ((1.0 - p.z) * 1.25).clamp(0.0, 0.96);
                            let col = cols[p.hue_idx % 3];
                            self.brush.SetColor(&rgba(col[0], col[1], col[2], alpha));
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: D2D_POINT_2F { x: sx, y: sy },
                                    radiusX: rad,
                                    radiusY: rad,
                                },
                                &self.brush,
                            );
                        }
                    }

                    VizId::MatrixGrid => {
                        // 18x14 LED Matrix with 3-zone vertical VU coloring + white peak-hold cells
                        let cols_n = 18usize;
                        let rows_n = 14usize;
                        let grid_w = (w * 0.72).min(680.0);
                        let grid_h = (h * 0.42).min(300.0);
                        let gap = 6.0;
                        let cw = (grid_w - gap * (cols_n as f32 - 1.0)) / cols_n as f32;
                        let ch = (grid_h - gap * (rows_n as f32 - 1.0)) / rows_n as f32;
                        let x0 = (w - grid_w) * 0.5;
                        let y0 = (h - grid_h) * 0.5;

                        for c in 0..cols_n {
                            let fidx = ((c * 96) / cols_n).min(127);
                            let lit = (freq[fidx] * rows_n as f32 * 1.15).clamp(0.0, rows_n as f32);
                            if lit > state.matrix_peaks[c] {
                                state.matrix_peaks[c] = lit;
                            } else {
                                state.matrix_peaks[c] = (state.matrix_peaks[c] - 0.14 * (dt * 60.0)).max(0.0);
                            }
                            let lit_i = lit.round() as usize;
                            let peak_i = (state.matrix_peaks[c].round() as usize).min(rows_n.saturating_sub(1));

                            for r in 0..rows_n {
                                let from_bot = rows_n - 1 - r;
                                let x = x0 + c as f32 * (cw + gap);
                                let y = y0 + r as f32 * (ch + gap);
                                if from_bot == peak_i && state.matrix_peaks[c] > 0.6 {
                                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.94));
                                } else if from_bot < lit_i {
                                    let pct = from_bot as f32 / rows_n as f32;
                                    let col = if pct <= 0.35 { c1 } else if pct <= 0.72 { c0 } else { c2 };
                                    self.brush.SetColor(&rgba(col[0], col[1], col[2], 0.92));
                                } else {
                                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.05));
                                }
                                self.d2d_ctx.FillRoundedRectangle(
                                    &D2D1_ROUNDED_RECT {
                                        rect: D2D_RECT_F { left: x, top: y, right: x + cw, bottom: y + ch },
                                        radiusX: 3.0,
                                        radiusY: 3.0,
                                    },
                                    &self.brush,
                                );
                            }
                        }
                    }

                    VizId::RetroSun => {
                        // Half-sun above horizon with 3-stop gradient + 6 scanline cuts + scrolling mountain grid
                        let horizon = h * 0.56;
                        let sun_r = (min_dim * 0.175) * (1.0 + bass * 0.08);
                        let sun_cy = horizon - sun_r * 0.12;

                        // Clip sun to above horizon using PushAxisAlignedClip
                        self.d2d_ctx.PushAxisAlignedClip(
                            &D2D_RECT_F { left: 0.0, top: 0.0, right: w, bottom: horizon },
                            windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        );
                        grads.sun.SetStartPoint(D2D_POINT_2F { x: cx, y: sun_cy - sun_r });
                        grads.sun.SetEndPoint(D2D_POINT_2F { x: cx, y: horizon });
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: D2D_POINT_2F { x: cx, y: sun_cy },
                                radiusX: sun_r,
                                radiusY: sun_r,
                            },
                            &grads.sun,
                        );
                        // 6 obsidian scanline slices
                        self.brush.SetColor(&rgba(0.020, 0.024, 0.039, 1.0));
                        for k in 0..6 {
                            let sy = sun_cy + sun_r * (0.04 + k as f32 * 0.14);
                            let sh = 2.0 + k as f32 * 1.4;
                            self.d2d_ctx.FillRectangle(
                                &D2D_RECT_F { left: cx - sun_r - 4.0, top: sy, right: cx + sun_r + 4.0, bottom: sy + sh },
                                &self.brush,
                            );
                        }
                        self.d2d_ctx.PopAxisAlignedClip();

                        // 17 perspective meridians
                        self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.36));
                        for m in -8..=8 {
                            let bx = cx + m as f32 * (w * 0.105);
                            let tx = cx + m as f32 * (w * 0.024);
                            self.d2d_ctx.DrawLine(
                                D2D_POINT_2F { x: tx, y: horizon },
                                D2D_POINT_2F { x: bx, y: h },
                                &self.brush,
                                1.2,
                                None,
                            );
                        }

                        // 12 scrolling horizontal grid lines with audio-reactive side mountains
                        let scroll = (t * 0.5) % 1.0;
                        let segs = 40usize;
                        for k in 0..12 {
                            let p = ((k as f32 + scroll) / 12.0).clamp(0.0, 1.0);
                            let gy = horizon + p.powf(2.1) * (h - horizon);
                            self.brush.SetColor(&rgba(c1[0], c1[1], c1[2], 0.24 + p * 0.52));
                            let mut prev = D2D_POINT_2F::default();
                            for s in 0..=segs {
                                let u = s as f32 / segs as f32;
                                let x = u * w;
                                let dist_center = (u - 0.5).abs() * 2.0;
                                let lift = if dist_center > 0.25 {
                                    let fidx = ((s * 64) / segs).min(127);
                                    freq[fidx] * 52.0 * (1.0 - p * 0.6) * ((dist_center - 0.25) / 0.75)
                                } else {
                                    0.0
                                };
                                let pt = D2D_POINT_2F { x, y: gy - lift };
                                if s > 0 {
                                    self.d2d_ctx.DrawLine(prev, pt, &self.brush, 1.2, &self.stroke_round);
                                }
                                prev = pt;
                            }
                        }
                    }

                    VizId::Aurora => {
                        // Restored v3.2.0 Aurora: 4 additive silk ribbons with vertical gradient fills
                        let cols = [c0, c1, c2, c1];
                        self.d2d_ctx.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_ADD);
                        let steps = 64usize;
                        for r in 0..4 {
                            let rf = r as f32;
                            let base_y = h * (0.44 + rf * 0.055);
                            let col = cols[r];
                            if let Ok(geo) = self.d2d_factory.CreatePathGeometry() {
                                if let Ok(sink) = geo.Open() {
                                    sink.BeginFigure(D2D_POINT_2F { x: 0.0, y: h }, D2D1_FIGURE_BEGIN_FILLED);
                                    for i in 0..=steps {
                                        let u = i as f32 / steps as f32;
                                        let fidx = ((i * 96) / steps).min(127);
                                        let y = base_y
                                            + (u * 5.2 + t * (0.85 + rf * 0.22) + rf * 1.4).sin() * 34.0
                                            + (u * 2.8 - t * 0.55 + rf).cos() * 18.0
                                            - freq[fidx] * 110.0 * 0.65;
                                        sink.AddLine(D2D_POINT_2F { x: u * w, y });
                                    }
                                    sink.AddLine(D2D_POINT_2F { x: w, y: h });
                                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                                    let _ = sink.Close();

                                    let rib_grad = make_linear_gradient(
                                        &self.d2d_ctx,
                                        &[
                                            D2D1_GRADIENT_STOP { position: 0.0, color: rgba(col[0], col[1], col[2], 0.34) },
                                            D2D1_GRADIENT_STOP { position: 0.45, color: rgba(col[0], col[1], col[2], 0.12) },
                                            D2D1_GRADIENT_STOP { position: 1.0, color: rgba(col[0], col[1], col[2], 0.0) },
                                        ],
                                    );
                                    rib_grad.SetStartPoint(D2D_POINT_2F { x: 0.0, y: base_y - 95.0 });
                                    rib_grad.SetEndPoint(D2D_POINT_2F { x: 0.0, y: h });
                                    self.d2d_ctx.FillGeometry(&geo, &rib_grad, None);
                                }
                            }
                        }
                        self.d2d_ctx.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
                    }
                }
            }
        }

        fn draw_verci_cinema(&mut self, state: &mut AppState, media: &MediaState, w: f32, h: f32, c0: [f32; 3], c1: [f32; 3]) {
            unsafe {
                // 1. Pre-blurred full-bleed cover art (aspect-fill crop, never stretched!)
                let bg_bmp = if state.cinema_card_mode {
                    self.cover_blur_bmp.as_ref().or(self.cover_bmp.as_ref())
                } else {
                    self.cover_bmp.as_ref().or(self.cover_blur_bmp.as_ref())
                };
                if let Some(bmp) = bg_bmp {
                    let sz = bmp.GetSize();
                    let img_ar = sz.width / sz.height.max(1.0);
                    let win_ar = w / h.max(1.0);
                    let src = if win_ar > img_ar {
                        let crop_h = sz.width / win_ar;
                        let top = (sz.height - crop_h) * 0.5;
                        D2D_RECT_F { left: 0.0, top, right: sz.width, bottom: top + crop_h }
                    } else {
                        let crop_w = sz.height * win_ar;
                        let left = (sz.width - crop_w) * 0.5;
                        D2D_RECT_F { left, top: 0.0, right: left + crop_w, bottom: sz.height }
                    };
                    let pad_x = w * 0.04;
                    let pad_y = h * 0.04;
                    self.d2d_ctx.DrawBitmap(
                        bmp,
                        Some(&D2D_RECT_F { left: -pad_x, top: -pad_y, right: w + pad_x, bottom: h + pad_y }),
                        if state.cinema_card_mode { 0.44 } else { 0.48 },
                        D2D1_INTERPOLATION_MODE_LINEAR,
                        Some(&src),
                        None,
                    );
                }

                // 2. Radial obsidian vignette (centered at 50%, 42%)
                self.grad_vignette.SetCenter(D2D_POINT_2F { x: w * 0.5, y: h * 0.42 });
                self.grad_vignette.SetRadiusX(w * 0.68);
                self.grad_vignette.SetRadiusY(h * 0.72);
                self.d2d_ctx.FillRectangle(
                    &D2D_RECT_F { left: 0.0, top: 0.0, right: w, bottom: h },
                    &self.grad_vignette,
                );

                // 3. Top-center Cinema clock (large ExtraBold 56px matching image_b41e3c.jpg)
                let (hhmm, date) = local_clock_strings();
                let cw = 216.0;
                let ch = 96.0;
                let cr = RectF { x: (w - cw) * 0.5, y: 38.0, w: cw, h: ch };
                self.draw_smoked_glass(cr, 26.0, GlassTier::Clock, false, None);
                self.draw_text(
                    &hhmm,
                    &self.tf_clock_cinema,
                    RectF { x: cr.x, y: cr.y + 4.0, w: cr.w, h: 62.0 },
                    rgba(1.0, 1.0, 1.0, 0.94),
                );
                self.draw_text(
                    &date,
                    &self.tf_clock_date_cinema,
                    RectF { x: cr.x, y: cr.y + 66.0, w: cr.w, h: 20.0 },
                    rgba(1.0, 1.0, 1.0, 0.62),
                );

                // 4. Center stage: Card mode (left rounded album card + right lyrics) OR Bleed mode (centered lyrics)
                let grid_w = (w * 0.88).min(1080.0);
                let grid_x = (w - grid_w) * 0.5;
                let card_s = (w * 0.22).clamp(210.0, 290.0);
                let (lx, lw, centered) = if state.cinema_card_mode {
                    let card_x = grid_x;
                    let card_y = (h - card_s) * 0.5 - 6.0;

                    // Deep soft drop shadow behind album card
                    for (spread, dy, a) in [(6.0, 8.0, 0.22), (14.0, 14.0, 0.14), (24.0, 22.0, 0.08)] {
                        self.brush.SetColor(&rgba(0.0, 0.0, 0.0, a));
                        self.d2d_ctx.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: card_x - spread,
                                    top: card_y - spread + dy,
                                    right: card_x + card_s + spread,
                                    bottom: card_y + card_s + spread + dy,
                                },
                                radiusX: 30.0 + spread * 0.4,
                                radiusY: 30.0 + spread * 0.4,
                            },
                            &self.brush,
                        );
                    }

                    // Outer smoked glass bezel
                    self.draw_smoked_glass(
                        RectF { x: card_x, y: card_y, w: card_s, h: card_s },
                        28.0,
                        GlassTier::Regular,
                        false,
                        Some(rgba(1.0, 1.0, 1.0, 0.22)),
                    );

                    // Inner rounded 21px-clipped album cover
                    let inner = RectF {
                        x: card_x + 9.0,
                        y: card_y + 9.0,
                        w: card_s - 18.0,
                        h: card_s - 18.0,
                    };
                    if !self.draw_cover_rounded(inner, 20.0) {
                        self.draw_text("♪", &self.tf_clock_cinema, inner, rgba(1.0, 1.0, 1.0, 0.3));
                    }

                    let gap = (w * 0.045).clamp(32.0, 62.0);
                    let lx = card_x + card_s + gap;
                    let lw = (grid_x + grid_w - lx).max(260.0);
                    (lx, lw, false)
                } else {
                    let lw = (w * 0.72).min(780.0);
                    ((w - lw) * 0.5, lw, true)
                };

                // 5. Synced Word-by-Word Lyrics via cached IDWriteTextLayout (zero overlap / jitter!)
                let pos = media.live_position() as f32 + media.lyric_offset;
                let dim_tf = if centered { &self.tf_lyric_dim_center } else { &self.tf_lyric_dim };

                if media.lyrics.is_empty() {
                    let title_text = if media.title.is_empty() { "Cymatix Cinema" } else { &media.title };
                    self.draw_text(
                        title_text,
                        &self.tf_lyric_active,
                        RectF { x: lx, y: h * 0.44, w: lw, h: 64.0 },
                        rgba(1.0, 1.0, 1.0, 0.92),
                    );
                    self.draw_text(
                        &media.artist,
                        dim_tf,
                        RectF { x: lx, y: h * 0.53, w: lw, h: 40.0 },
                        rgba(1.0, 1.0, 1.0, 0.45),
                    );
                } else {
                    let mut cur_idx = 0usize;
                    for (i, line) in media.lyrics.iter().enumerate() {
                        if pos >= line.time {
                            cur_idx = i;
                        } else {
                            break;
                        }
                    }

                    let active = &media.lyrics[cur_idx];
                    let next_time = media
                        .lyrics
                        .get(cur_idx + 1)
                        .map(|l| l.time)
                        .unwrap_or(active.time + 4.5);
                    let dur = (next_time - active.time).max(0.6);
                    let line_pct = ((pos - active.time) / (dur * 0.92)).clamp(0.0, 1.0);

                    let font_size = (w * 0.032).clamp(28.0, 46.0);
                    let rebuild = self
                        .lyric_cache
                        .as_ref()
                        .map(|c| {
                            c.text != active.text
                                || (c.width - lw).abs() > 2.0
                                || (c.font_size - font_size).abs() > 1.0
                                || c.centered != centered
                        })
                        .unwrap_or(true);

                    if rebuild {
                        let wide: Vec<u16> = active.text.encode_utf16().collect();
                        let tf = make_text_format(
                            &self.dwrite,
                            "Segoe UI",
                            font_size,
                            DWRITE_FONT_WEIGHT_BOLD,
                            if centered { DWRITE_TEXT_ALIGNMENT_CENTER } else { DWRITE_TEXT_ALIGNMENT_LEADING },
                            true,
                        );
                        let _ = tf.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
                        if let Ok(layout) = self.dwrite.CreateTextLayout(&wide, &tf, lw, 240.0) {
                            let mut word_ranges = Vec::new();
                            let mut idx = 0usize;
                            while idx < wide.len() {
                                while idx < wide.len() && wide[idx] == b' ' as u16 {
                                    idx += 1;
                                }
                                let start = idx;
                                while idx < wide.len() && wide[idx] != b' ' as u16 {
                                    idx += 1;
                                }
                                if idx > start {
                                    word_ranges.push((start as u32, (idx - start) as u32));
                                }
                            }
                            let mut m = DWRITE_TEXT_METRICS::default();
                            let _ = layout.GetMetrics(&mut m);
                            self.lyric_cache = Some(CachedLyricLayout {
                                text: active.text.clone(),
                                width: lw,
                                font_size,
                                centered,
                                layout,
                                word_ranges,
                                last_word: -2,
                                metrics_h: m.height.max(48.0),
                            });
                        }
                    }

                    // Determine current active word index (always computed for both Constellation & Classic word-by-word)
                    let words_n = active.words.len().max(1);
                    let mut acc = 0.0f32;
                    let mut active_word: i32 = (words_n - 1) as i32;
                    let tw = active.total_weight.max(0.001);
                    for (wi, &wt) in active.weights.iter().enumerate() {
                        acc += wt / tw;
                        if line_pct <= acc {
                            active_word = wi as i32;
                            break;
                        }
                    }

                    if state.cinema_constellation {
                        // True Verci Constellation Mode: starry word nodes linked by luminous lines
                        let n = active.words.len().max(1);
                        let stage_top = h * 0.28;
                        let stage_h = (h * 0.42).max(200.0);
                        let mut pts: Vec<(f32, f32)> = Vec::with_capacity(n);
                        for i in 0..n {
                            let u = if n == 1 { 0.5 } else { i as f32 / (n as f32 - 1.0) };
                            let px = lx + 34.0 + u * (lw - 68.0).max(120.0);
                            let wave_y = ((i as f32 * 1.45 + cur_idx as f32 * 0.9).sin() * 0.34
                                + (i as f32 * 0.72).cos() * 0.14)
                                .clamp(-0.44, 0.44);
                            let py = stage_top + stage_h * (0.5 + wave_y);
                            pts.push((px, py));
                        }

                        // Constellation connecting lines
                        for i in 0..n.saturating_sub(1) {
                            let (x1, y1) = pts[i];
                            let (x2, y2) = pts[i + 1];
                            let lit = (i as i32) < active_word;
                            if lit {
                                self.brush.SetColor(&rgba(c1[0], c1[1], c1[2], 0.52));
                                self.d2d_ctx.DrawLine(
                                    D2D_POINT_2F { x: x1, y: y1 },
                                    D2D_POINT_2F { x: x2, y: y2 },
                                    &self.brush,
                                    1.6,
                                    &self.stroke_round,
                                );
                            } else {
                                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.14));
                                self.d2d_ctx.DrawLine(
                                    D2D_POINT_2F { x: x1, y: y1 },
                                    D2D_POINT_2F { x: x2, y: y2 },
                                    &self.brush,
                                    1.0,
                                    &self.stroke_round,
                                );
                            }
                        }

                        // Star nodes + word labels
                        for (wi, word) in active.words.iter().enumerate() {
                            let (px, py) = pts[wi];
                            let is_curr = wi as i32 == active_word;
                            let is_sung = (wi as i32) < active_word;

                            if is_curr {
                                self.grad_word_glow.SetCenter(D2D_POINT_2F { x: px, y: py + 24.0 });
                                self.grad_word_glow.SetRadiusX(96.0);
                                self.grad_word_glow.SetRadiusY(64.0);
                                self.d2d_ctx.FillEllipse(
                                    &D2D1_ELLIPSE {
                                        point: D2D_POINT_2F { x: px, y: py + 24.0 },
                                        radiusX: 96.0,
                                        radiusY: 64.0,
                                    },
                                    &self.grad_word_glow,
                                );
                            }

                            let star_r = if is_curr { 6.5 } else if is_sung { 4.2 } else { 3.0 };
                            let star_col = if is_curr {
                                rgba(1.0, 0.96, 0.80, 1.0)
                            } else if is_sung {
                                rgba(c0[0], c0[1], c0[2], 0.92)
                            } else {
                                rgba(1.0, 1.0, 1.0, 0.36)
                            };
                            self.brush.SetColor(&star_col);
                            self.d2d_ctx.FillEllipse(
                                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: px, y: py }, radiusX: star_r, radiusY: star_r },
                                &self.brush,
                            );

                            let char_px = if is_curr { 23.0 } else if is_sung { 16.0 } else { 13.5 };
                            let label_w = (word.len() as f32 * char_px + 48.0).clamp(96.0, 340.0);
                            let label_h = if is_curr { 52.0 } else { 40.0 };
                            let label_r = RectF { x: px - label_w * 0.5, y: py + 12.0, w: label_w, h: label_h };
                            let col = if is_curr {
                                rgba(1.0, 1.0, 1.0, 1.0)
                            } else if is_sung {
                                rgba(1.0, 1.0, 1.0, 0.78)
                            } else {
                                rgba(1.0, 1.0, 1.0, 0.42)
                            };
                            let tf_word = if is_curr {
                                &self.tf_const_active
                            } else if is_sung {
                                &self.tf_const_sung
                            } else {
                                &self.tf_const_upcoming
                            };
                            self.draw_text(word, tf_word, label_r, col);
                        }

                        // Subtle next-line preview below constellation
                        if let Some(next_line) = media.lyrics.get(cur_idx + 1) {
                            self.draw_text(
                                &next_line.text,
                                dim_tf,
                                RectF { x: lx, y: stage_top + stage_h + 18.0, w: lw, h: 36.0 },
                                rgba(1.0, 1.0, 1.0, 0.26),
                            );
                        }
                    } else {
                        // Classic 3-line word-by-word stack (top-aligned layout, zero overlap!)
                        let active_h = self.lyric_cache.as_ref().map(|c| c.metrics_h).unwrap_or(56.0);
                        let cur_y = (h * 0.5 - active_h * 0.5).clamp(180.0, h - 220.0);

                        if cur_idx > 0 {
                            self.draw_text(
                                &media.lyrics[cur_idx - 1].text,
                                dim_tf,
                                RectF { x: lx, y: cur_y - 54.0, w: lw, h: 42.0 },
                                rgba(1.0, 1.0, 1.0, 0.34),
                            );
                        }

                        if let Some(cache) = &mut self.lyric_cache {
                            if cache.last_word != active_word {
                                cache.last_word = active_word;
                                for (wi, &(st, len)) in cache.word_ranges.iter().enumerate() {
                                    let range = DWRITE_TEXT_RANGE { startPosition: st, length: len };
                                    if (wi as i32) < active_word {
                                        let _ = cache.layout.SetDrawingEffect(&self.brush_lyric_sung, range);
                                        let _ = cache.layout.SetFontWeight(DWRITE_FONT_WEIGHT_SEMI_BOLD, range);
                                    } else if (wi as i32) == active_word {
                                        let _ = cache.layout.SetDrawingEffect(&self.brush_lyric_curr, range);
                                        let _ = cache.layout.SetFontWeight(DWRITE_FONT_WEIGHT_EXTRA_BOLD, range);
                                    } else {
                                        let _ = cache.layout.SetDrawingEffect(&self.brush_lyric_dim, range);
                                        let _ = cache.layout.SetFontWeight(DWRITE_FONT_WEIGHT_NORMAL, range);
                                    }
                                }
                            }

                            if active_word >= 0 {
                                if let Some(&(st, len)) = cache.word_ranges.get(active_word as usize) {
                                    let mut htm = [DWRITE_HIT_TEST_METRICS::default(); 2];
                                    let mut cnt = 0u32;
                                    if cache.layout.HitTestTextRange(st, len, lx, cur_y, Some(&mut htm), &mut cnt).is_ok() && cnt > 0 {
                                        let b = htm[0];
                                        let gx = b.left + b.width * 0.5;
                                        let gy = b.top + b.height * 0.5;
                                        let rx = (b.width * 0.72).max(28.0);
                                        let ry = (b.height * 0.78).max(24.0);
                                        self.grad_word_glow.SetCenter(D2D_POINT_2F { x: gx, y: gy });
                                        self.grad_word_glow.SetRadiusX(rx);
                                        self.grad_word_glow.SetRadiusY(ry);
                                        self.d2d_ctx.FillEllipse(
                                            &D2D1_ELLIPSE {
                                                point: D2D_POINT_2F { x: gx, y: gy },
                                                radiusX: rx,
                                                radiusY: ry,
                                            },
                                            &self.grad_word_glow,
                                        );
                                    }
                                }
                            }

                            self.d2d_ctx.DrawTextLayout(
                                D2D_POINT_2F { x: lx, y: cur_y },
                                &cache.layout,
                                &self.brush_lyric_curr,
                                D2D1_DRAW_TEXT_OPTIONS_NONE,
                            );
                        }

                        if let Some(next_line) = media.lyrics.get(cur_idx + 1) {
                            self.draw_text(
                                &next_line.text,
                                dim_tf,
                                RectF { x: lx, y: cur_y + active_h + 20.0, w: lw, h: 42.0 },
                                rgba(1.0, 1.0, 1.0, 0.34),
                            );
                        }
                    }
                }

                // 6. Bottom-center Cinema Transport Capsule (exact v3.2.0 layout!)
                if !state.hide_chrome {
                    self.draw_verci_transport_pill(state, media, w, h);
                }
            }
        }

        unsafe fn draw_top_bar(&self, state: &mut AppState, media: &MediaState, sp: &SpotifyState, _c0: [f32; 3]) {
            let y = 16.0;
            let mut x = 16.0;
            let h = 32.0;

            // 1. Grip drag pill (34x32)
            {
                let r = RectF { x, y, w: 34.0, h };
                let hov = r.contains(state.mouse_x, state.mouse_y);
                self.draw_smoked_glass(r, 16.0, GlassTier::Thin, hov, None);
                self.draw_icon_fill(&self.icons.grip, r.x + r.w * 0.5, r.y + r.h * 0.5, 14.0, rgba(1.0, 1.0, 1.0, 0.72));
                state.hits.push(HitRegion { rect: r, action: HitAction::DragWindow });
                x += 34.0 + 8.0;
            }

            // 2. Cymatix + nested viz badge pill
            {
                let vname = state.viz.name();
                let badge_w = (vname.len() as f32 * 6.2 + 14.0).clamp(44.0, 86.0);
                let pw = 28.0 + 52.0 + badge_w + 14.0;
                let r = RectF { x, y, w: pw, h };
                let hov = r.contains(state.mouse_x, state.mouse_y);
                self.draw_smoked_glass(r, 16.0, GlassTier::Thin, hov, None);
                self.draw_icon_stroke(&self.icons.sliders, r.x + 17.0, r.y + 16.0, 13.0, rgba(1.0, 0.62, 0.28, 0.95), 1.6);
                self.draw_text("Cymatix", &self.tf_ui_bold, RectF { x: r.x + 28.0, y: r.y, w: 54.0, h }, rgba(1.0, 1.0, 1.0, 0.92));
                // Inner rounded badge
                let br = RectF { x: r.x + 82.0, y: r.y + 6.0, w: badge_w, h: 20.0 };
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.10));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: br.x, top: br.y, right: br.x + br.w, bottom: br.y + br.h },
                        radiusX: 10.0,
                        radiusY: 10.0,
                    },
                    &self.brush,
                );
                self.draw_text(vname, &self.tf_ui_xs, br, rgba(1.0, 1.0, 1.0, 0.78));
                state.hits.push(HitRegion { rect: r, action: HitAction::ToggleStudioDrawer });
                x += pw + 8.0;
            }

            // Helper for 32x32 circular icon buttons
            let draw_circle_icon = |x: &mut f32, icon: &ID2D1PathGeometry1, active: bool, action: HitAction, hits: &mut Vec<HitRegion>| {
                let r = RectF { x: *x, y, w: 32.0, h: 32.0 };
                let hov = r.contains(state.mouse_x, state.mouse_y);
                let ring = if active { Some(rgba(1.0, 1.0, 1.0, 0.55)) } else { None };
                self.draw_smoked_glass(r, 16.0, GlassTier::Thin, hov, ring);
                self.draw_icon_stroke(icon, r.x + 16.0, r.y + 16.0, 15.0, rgba(1.0, 1.0, 1.0, if active { 1.0 } else { 0.82 }), 1.5);
                hits.push(HitRegion { rect: r, action });
                *x += 32.0 + 8.0;
            };

            // 3. Sparkles (Cycle Viz)
            draw_circle_icon(&mut x, &self.icons.sparkles, false, HitAction::CycleViz, &mut state.hits);
            // 4. Palette (Cycle Theme)
            draw_circle_icon(&mut x, &self.icons.palette, false, HitAction::CycleTheme, &mut state.hits);
            // 5. Maximize (Fullscreen F)
            draw_circle_icon(&mut x, &self.icons.maximize, state.fullscreen, HitAction::ToggleFullscreen, &mut state.hits);

            // 6. TV + Cinema pill (white/60 ring when active, never solid orange)
            {
                let r = RectF { x, y, w: 78.0, h };
                let hov = r.contains(state.mouse_x, state.mouse_y);
                let ring = if state.cinema_mode { Some(rgba(1.0, 1.0, 1.0, 0.62)) } else { None };
                self.draw_smoked_glass(r, 16.0, GlassTier::Thin, hov, ring);
                self.draw_icon_stroke(&self.icons.tv, r.x + 17.0, r.y + 16.0, 13.0, rgba(1.0, 1.0, 1.0, 0.88), 1.5);
                self.draw_text("Cinema", &self.tf_ui_sm, RectF { x: r.x + 24.0, y: r.y, w: 50.0, h }, rgba(1.0, 1.0, 1.0, 0.90));
                state.hits.push(HitRegion { rect: r, action: HitAction::ToggleCinema });
                x += 78.0 + 8.0;
            }

            // 7. Sun + Lumn pill (#fde68a text, amber-300/70 ring when active)
            {
                let r = RectF { x, y, w: 74.0, h };
                let hov = r.contains(state.mouse_x, state.mouse_y);
                let ring = if state.lumn.enabled {
                    Some(rgba(0.988, 0.827, 0.302, 0.72))
                } else if hov {
                    Some(rgba(0.988, 0.827, 0.302, 0.40))
                } else {
                    None
                };
                self.draw_smoked_glass(r, 16.0, GlassTier::Thin, hov, ring);
                let amber = rgba(0.992, 0.902, 0.541, 0.96);
                self.draw_icon_stroke(&self.icons.sun, r.x + 16.0, r.y + 16.0, 13.5, amber, 1.5);
                self.draw_text("Lumn", &self.tf_ui_sm, RectF { x: r.x + 23.0, y: r.y, w: 46.0, h }, amber);
                state.hits.push(HitRegion { rect: r, action: HitAction::ToggleLumnPanel });
                x += 74.0 + 8.0;
            }

            // 8. Eye-off (Hide Chrome)
            draw_circle_icon(&mut x, &self.icons.eye_off, false, HitAction::ToggleHideChrome, &mut state.hits);

            // 9. Emerald dot + Spotify / Media / Live pill
            {
                let (label, pill_w, dot_col, txt_col) = if sp.connected && sp.api_error.is_empty() {
                    ("Spotify Live", 100.0, rgba(0.204, 0.827, 0.600, 1.0), rgba(0.431, 0.906, 0.718, 0.98))
                } else if sp.connected {
                    ("Spotify (!)", 92.0, rgba(0.984, 0.749, 0.141, 1.0), rgba(0.992, 0.902, 0.541, 0.95))
                } else if media.is_spotify {
                    ("Spotify", 80.0, rgba(0.204, 0.827, 0.600, 0.90), rgba(0.431, 0.906, 0.718, 0.95))
                } else {
                    ("Spotify", 80.0, rgba(0.204, 0.827, 0.600, 0.50), rgba(0.431, 0.906, 0.718, 0.88))
                };
                let r = RectF { x, y, w: pill_w, h };
                let hov = r.contains(state.mouse_x, state.mouse_y);
                let ring = if hov || state.spotify_panel_open { Some(rgba(0.204, 0.827, 0.600, 0.45)) } else { None };
                self.draw_smoked_glass(r, 16.0, GlassTier::Thin, hov || state.spotify_panel_open, ring);
                self.brush.SetColor(&dot_col);
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: r.x + 14.0, y: r.y + 16.0 }, radiusX: 3.6, radiusY: 3.6 },
                    &self.brush,
                );
                self.draw_text(label, &self.tf_ui_sm, RectF { x: r.x + 20.0, y: r.y, w: pill_w - 24.0, h }, txt_col);
                state.hits.push(HitRegion { rect: r, action: HitAction::ToggleSpotifyPanel });
                x += pill_w + 8.0;
            }

            // 10. Pin (Always on Top)
            draw_circle_icon(&mut x, &self.icons.pin, state.pinned, HitAction::TogglePin, &mut state.hits);
            // 11. Minus (Minimize to Tray)
            draw_circle_icon(&mut x, &self.icons.minus, false, HitAction::MinimizeToTray, &mut state.hits);
        }

        unsafe fn draw_clock_normal(&self, w: f32) {
            let (hhmm, date) = local_clock_strings();
            let cw = 154.0;
            let ch = 72.0;
            let r = RectF { x: w - cw - 28.0, y: 24.0, w: cw, h: ch };
            self.draw_smoked_glass(r, 20.0, GlassTier::Clock, false, None);
            self.draw_text(
                &hhmm,
                &self.tf_clock_norm,
                RectF { x: r.x + 12.0, y: r.y + 6.0, w: cw - 28.0, h: 40.0 },
                rgba(1.0, 1.0, 1.0, 0.90),
            );
            self.draw_text(
                &date,
                &self.tf_clock_date_norm,
                RectF { x: r.x + 12.0, y: r.y + 47.0, w: cw - 28.0, h: 16.0 },
                rgba(1.0, 1.0, 1.0, 0.50),
            );
        }

        unsafe fn draw_media_dock_normal(
            &self,
            state: &mut AppState,
            media: &MediaState,
            w: f32,
            h: f32,
            c0: [f32; 3],
            _c1: [f32; 3],
        ) {
            let dw = (w - 40.0).min(388.0);
            let dh = 138.0;
            let r = RectF { x: 20.0, y: h - dh - 20.0, w: dw, h: dh };
            self.draw_smoked_glass(r, 20.0, GlassTier::Regular, false, None);

            // Spinning 58x58 circular mini-disc with 2px accent rim
            let disc_r = 27.0;
            let dcx = r.x + 14.0 + disc_r;
            let dcy = r.y + 14.0 + disc_r;
            if !self.draw_cover_circle(dcx, dcy, disc_r, state.ring_angle) {
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.08));
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: dcx, y: dcy }, radiusX: disc_r, radiusY: disc_r },
                    &self.brush,
                );
            }
            self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.88));
            self.d2d_ctx.DrawEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: dcx, y: dcy }, radiusX: disc_r, radiusY: disc_r },
                &self.brush,
                2.0,
                None,
            );

            // Title & artist
            let tx = r.x + 80.0;
            let tw = (dw - 206.0).max(80.0);
            let title = if media.title.is_empty() { "Cymatix Ready" } else { &media.title };
            let artist = if media.artist.is_empty() { "Listening to system audio" } else { &media.artist };
            self.draw_text(title, &self.tf_title, RectF { x: tx, y: r.y + 16.0, w: tw, h: 20.0 }, rgba(1.0, 1.0, 1.0, 0.96));
            self.draw_text(artist, &self.tf_artist, RectF { x: tx, y: r.y + 38.0, w: tw, h: 17.0 }, rgba(1.0, 1.0, 1.0, 0.60));

            // Transport controls: Prev, accent-gradient Play/Pause circle, Next
            let btn_y = r.y + 37.0;
            let play_cx = r.x + dw - 56.0;
            let prev_cx = play_cx - 34.0;
            let next_cx = play_cx + 34.0;

            let r_prev = RectF { x: prev_cx - 14.0, y: btn_y - 14.0, w: 28.0, h: 28.0 };
            self.draw_icon_fill(&self.icons.prev, prev_cx, btn_y, 14.0, rgba(1.0, 1.0, 1.0, 0.85));
            state.hits.push(HitRegion { rect: r_prev, action: HitAction::PrevTrack });

            let r_play = RectF { x: play_cx - 18.0, y: btn_y - 18.0, w: 36.0, h: 36.0 };
            let grads = self.pal_grads.as_ref().unwrap();
            grads.play_accent.SetStartPoint(D2D_POINT_2F { x: r_play.x, y: r_play.y });
            grads.play_accent.SetEndPoint(D2D_POINT_2F { x: r_play.x + 36.0, y: r_play.y + 36.0 });
            self.d2d_ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: play_cx, y: btn_y }, radiusX: 18.0, radiusY: 18.0 },
                &grads.play_accent,
            );
            let p_icon = if media.is_playing { &self.icons.pause } else { &self.icons.play };
            self.draw_icon_fill(p_icon, play_cx, btn_y, 15.0, rgba(0.02, 0.02, 0.04, 1.0));
            state.hits.push(HitRegion { rect: r_play, action: HitAction::PlayPause });

            let r_next = RectF { x: next_cx - 14.0, y: btn_y - 14.0, w: 28.0, h: 28.0 };
            self.draw_icon_fill(&self.icons.next, next_cx, btn_y, 14.0, rgba(1.0, 1.0, 1.0, 0.85));
            state.hits.push(HitRegion { rect: r_next, action: HitAction::NextTrack });

            // Seekbar with white thumb
            let pos = media.live_position();
            let dur = media.duration;
            let pct = if dur > 0.0 { (pos / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
            let sy = r.y + 84.0;
            let sx = r.x + 48.0;
            let sw = (dw - 96.0).max(80.0);

            self.draw_text(&fmt_time(pos), &self.tf_ui_left_sm, RectF { x: r.x + 14.0, y: sy - 8.0, w: 34.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.52));
            self.draw_text(&fmt_time(dur), &self.tf_ui_right_sm, RectF { x: sx + sw + 4.0, y: sy - 8.0, w: 34.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.52));

            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.18));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: sx, top: sy - 2.5, right: sx + sw, bottom: sy + 2.5 },
                    radiusX: 2.5,
                    radiusY: 2.5,
                },
                &self.brush,
            );
            self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.96));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: sx, top: sy - 2.5, right: sx + sw * pct, bottom: sy + 2.5 },
                    radiusX: 2.5,
                    radiusY: 2.5,
                },
                &self.brush,
            );
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.98));
            self.d2d_ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: sx + sw * pct, y: sy }, radiusX: 6.0, radiusY: 6.0 },
                &self.brush,
            );
            state.hits.push(HitRegion { rect: RectF { x: sx, y: sy - 10.0, w: sw, h: 20.0 }, action: HitAction::SeekBar });

            // Quick Actions row: Audio | System·Live | Mic | Playlist (matching v3.2.0)
            let qy = r.y + 104.0;
            let qh = 24.0;
            let qgap = 6.0;
            let qw = (dw - 28.0 - qgap * 3.0) / 4.0;
            let sys_lbl = if state.audio_source == AudioSource::System { "● System" } else { "System" };
            let mic_lbl = if state.audio_source == AudioSource::Mic { "● Mic" } else { "Mic" };
            let aud_lbl = if state.audio_source == AudioSource::LocalFile { "● Audio" } else { "Audio" };
            let pl_lbl = if state.playlist_drawer_open { "Playlist ▾" } else { "Playlist" };
            let pills = [
                (aud_lbl, state.audio_source == AudioSource::LocalFile, HitAction::OpenLocalAudio),
                (sys_lbl, state.audio_source == AudioSource::System, HitAction::SelectAudioSystem),
                (mic_lbl, state.audio_source == AudioSource::Mic, HitAction::SelectAudioMic),
                (pl_lbl, state.playlist_drawer_open, HitAction::TogglePlaylistDrawer),
            ];
            for (idx, (lbl, active, act)) in pills.into_iter().enumerate() {
                let pr = RectF { x: r.x + 14.0 + idx as f32 * (qw + qgap), y: qy, w: qw, h: qh };
                let hov = pr.contains(state.mouse_x, state.mouse_y);
                let fill = if active {
                    if idx == 1 || idx == 2 {
                        rgba(0.204, 0.827, 0.600, 0.24)
                    } else {
                        rgba(c0[0], c0[1], c0[2], 0.28)
                    }
                } else if hov {
                    rgba(1.0, 1.0, 1.0, 0.13)
                } else {
                    rgba(1.0, 1.0, 1.0, 0.07)
                };
                self.brush.SetColor(&fill);
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: pr.x, top: pr.y, right: pr.x + pr.w, bottom: pr.y + pr.h },
                        radiusX: 12.0,
                        radiusY: 12.0,
                    },
                    &self.brush,
                );
                let rim = if active {
                    if idx == 1 || idx == 2 { rgba(0.204, 0.827, 0.600, 0.65) } else { rgba(c0[0], c0[1], c0[2], 0.70) }
                } else {
                    rgba(1.0, 1.0, 1.0, 0.14)
                };
                self.brush.SetColor(&rim);
                self.d2d_ctx.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: pr.x, top: pr.y, right: pr.x + pr.w, bottom: pr.y + pr.h },
                        radiusX: 12.0,
                        radiusY: 12.0,
                    },
                    &self.brush,
                    1.0,
                    None,
                );
                let tcol = if active {
                    if idx == 1 || idx == 2 { rgba(0.431, 0.945, 0.745, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.98) }
                } else {
                    rgba(1.0, 1.0, 1.0, 0.78)
                };
                self.draw_text(lbl, &self.tf_ui_xs, pr, tcol);
                state.hits.push(HitRegion { rect: pr, action: act });
            }
        }

        unsafe fn draw_verci_transport_pill(&self, state: &mut AppState, media: &MediaState, w: f32, h: f32) {
            let pw = (w * 0.92).min(640.0);
            let ph = 64.0;
            let r = RectF { x: (w - pw) * 0.5, y: h - ph - 28.0, w: pw, h: ph };
            self.draw_smoked_glass(r, ph * 0.5, GlassTier::Regular, false, None);

            // 40x40 circular cover on left
            let c_cx = r.x + 32.0;
            let c_cy = r.y + ph * 0.5;
            if !self.draw_cover_circle(c_cx, c_cy, 20.0, 0.0) {
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.10));
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: c_cx, y: c_cy }, radiusX: 20.0, radiusY: 20.0 },
                    &self.brush,
                );
            }
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.18));
            self.d2d_ctx.DrawEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: c_cx, y: c_cy }, radiusX: 20.0, radiusY: 20.0 },
                &self.brush,
                1.0,
                None,
            );

            // Right-side controls: Prev, WHITE Play/Pause circle, Next, ✦, Card/Bleed
            let style_w = 54.0;
            let style_r = RectF { x: r.x + pw - style_w - 14.0, y: r.y + 18.0, w: style_w, h: 28.0 };
            let star_r = RectF { x: style_r.x - 34.0, y: r.y + 18.0, w: 28.0, h: 28.0 };
            let next_cx = star_r.x - 20.0;
            let play_cx = next_cx - 32.0;
            let prev_cx = play_cx - 32.0;
            let mid_cy = r.y + ph * 0.5;

            // Text & flat 6px progress bar in center-left
            let tx = r.x + 64.0;
            let tw = (prev_cx - 22.0 - tx).max(110.0);
            let title = if media.title.is_empty() { "Cymatix" } else { &media.title };
            let artist = if media.artist.is_empty() { "Ready" } else { &media.artist };
            self.draw_text(title, &self.tf_ui_bold, RectF { x: tx, y: r.y + 10.0, w: tw, h: 17.0 }, rgba(1.0, 1.0, 1.0, 0.96));
            self.draw_text(artist, &self.tf_artist, RectF { x: tx, y: r.y + 27.0, w: tw, h: 15.0 }, rgba(1.0, 1.0, 1.0, 0.60));

            let pos = media.live_position();
            let dur = media.duration;
            let pct = if dur > 0.0 { (pos / dur).clamp(0.0, 1.0) as f32 } else { 0.0 };
            let sy = r.y + 49.0;
            let sx = tx + 32.0;
            let sw = (tw - 66.0).max(50.0);
            self.draw_text(&fmt_time(pos), &self.tf_ui_left_sm, RectF { x: tx, y: sy - 7.0, w: 30.0, h: 14.0 }, rgba(1.0, 1.0, 1.0, 0.58));
            self.draw_text(&fmt_time(dur), &self.tf_ui_right_sm, RectF { x: sx + sw + 4.0, y: sy - 7.0, w: 30.0, h: 14.0 }, rgba(1.0, 1.0, 1.0, 0.58));
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.16));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: sx, top: sy - 2.5, right: sx + sw, bottom: sy + 2.5 },
                    radiusX: 2.5,
                    radiusY: 2.5,
                },
                &self.brush,
            );
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.90));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: sx, top: sy - 2.5, right: sx + sw * pct, bottom: sy + 2.5 },
                    radiusX: 2.5,
                    radiusY: 2.5,
                },
                &self.brush,
            );
            state.hits.push(HitRegion { rect: RectF { x: sx, y: sy - 9.0, w: sw, h: 18.0 }, action: HitAction::SeekBar });

            // Prev / solid WHITE Play-Pause / Next
            self.draw_icon_fill(&self.icons.prev, prev_cx, mid_cy, 13.5, rgba(1.0, 1.0, 1.0, 0.86));
            state.hits.push(HitRegion { rect: RectF { x: prev_cx - 14.0, y: mid_cy - 14.0, w: 28.0, h: 28.0 }, action: HitAction::PrevTrack });

            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.98));
            self.d2d_ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: play_cx, y: mid_cy }, radiusX: 18.0, radiusY: 18.0 },
                &self.brush,
            );
            let p_icon = if media.is_playing { &self.icons.pause } else { &self.icons.play };
            self.draw_icon_fill(p_icon, play_cx, mid_cy, 15.0, rgba(0.02, 0.02, 0.04, 1.0));
            state.hits.push(HitRegion { rect: RectF { x: play_cx - 18.0, y: mid_cy - 18.0, w: 36.0, h: 36.0 }, action: HitAction::PlayPause });

            self.draw_icon_fill(&self.icons.next, next_cx, mid_cy, 13.5, rgba(1.0, 1.0, 1.0, 0.86));
            state.hits.push(HitRegion { rect: RectF { x: next_cx - 14.0, y: mid_cy - 14.0, w: 28.0, h: 28.0 }, action: HitAction::NextTrack });

            // ✦ lyric mode pill
            let star_hov = star_r.contains(state.mouse_x, state.mouse_y);
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if star_hov || state.cinema_constellation { 0.16 } else { 0.09 }));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: star_r.x, top: star_r.y, right: star_r.x + star_r.w, bottom: star_r.y + star_r.h },
                    radiusX: 14.0,
                    radiusY: 14.0,
                },
                &self.brush,
            );
            self.draw_text("✦", &self.tf_ui_sm, star_r, rgba(1.0, 1.0, 1.0, 0.92));
            state.hits.push(HitRegion { rect: star_r, action: HitAction::VerciToggleLyricMode });

            // Card / Bleed toggle pill
            let style_hov = style_r.contains(state.mouse_x, state.mouse_y);
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if style_hov { 0.18 } else { 0.10 }));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: style_r.x, top: style_r.y, right: style_r.x + style_r.w, bottom: style_r.y + style_r.h },
                    radiusX: 14.0,
                    radiusY: 14.0,
                },
                &self.brush,
            );
            let style_label = if state.cinema_card_mode { "Bleed" } else { "Card" };
            self.draw_text(style_label, &self.tf_ui_sm, style_r, rgba(1.0, 1.0, 1.0, 0.92));
            state.hits.push(HitRegion { rect: style_r, action: HitAction::VerciToggleStyle });
        }

        unsafe fn draw_lumn_panel(&self, state: &mut AppState, w: f32, _c0: [f32; 3]) {
            let pw = 280.0;
            let ph = 408.0;
            let px = w - pw - 20.0;
            let py = if state.cinema_mode || !state.show_clock { 76.0 } else { 106.0 };
            let panel = RectF { x: px, y: py, w: pw, h: ph };
            self.draw_smoked_glass(panel, 20.0, GlassTier::Thick, false, None);

            // Header: glowing amber dot + LUMN LIGHTING + 16x16 amber checkbox + close X
            self.brush.SetColor(&rgba(0.988, 0.827, 0.302, 0.98));
            self.d2d_ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: px + 21.0, y: py + 24.0 }, radiusX: 4.5, radiusY: 4.5 },
                &self.brush,
            );
            self.draw_text(
                "LUMN LIGHTING",
                &self.tf_ui_bold,
                RectF { x: px + 32.0, y: py + 14.0, w: 150.0, h: 20.0 },
                rgba(1.0, 1.0, 1.0, 0.92),
            );

            let r_chk = RectF { x: px + pw - 58.0, y: py + 16.0, w: 16.0, h: 16.0 };
            self.draw_checkbox(r_chk, state.lumn.enabled);
            state.hits.push(HitRegion { rect: RectF { x: r_chk.x - 4.0, y: r_chk.y - 4.0, w: 24.0, h: 24.0 }, action: HitAction::LumnToggleEnabled });

            let r_close = RectF { x: px + pw - 34.0, y: py + 13.0, w: 22.0, h: 22.0 };
            self.draw_icon_stroke(&self.icons.close_x, r_close.x + 11.0, r_close.y + 11.0, 12.0, rgba(1.0, 1.0, 1.0, 0.65), 1.6);
            state.hits.push(HitRegion { rect: r_close, action: HitAction::LumnClosePanel });

            // "Lighting Mode" + 2x2 grid
            self.draw_text("Lighting Mode", &self.tf_ui_left, RectF { x: px + 16.0, y: py + 42.0, w: 140.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.65));
            let modes = [
                ("Yellow Chase", LumnMode::Yellow),
                ("Beat Pulse", LumnMode::Pulse),
                ("RGB Chase", LumnMode::Rgb),
                ("Beat + RGB", LumnMode::Hybrid),
            ];
            let bw = (pw - 38.0) * 0.5;
            for (idx, (label, m)) in modes.iter().enumerate() {
                let col = (idx % 2) as f32;
                let row = (idx / 2) as f32;
                let r = RectF { x: px + 16.0 + col * (bw + 6.0), y: py + 62.0 + row * 32.0, w: bw, h: 26.0 };
                let active = state.lumn.mode == *m;
                let rr = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h },
                    radiusX: 10.0,
                    radiusY: 10.0,
                };
                if active {
                    self.grad_lumn_active.SetStartPoint(D2D_POINT_2F { x: r.x, y: r.y });
                    self.grad_lumn_active.SetEndPoint(D2D_POINT_2F { x: r.x + r.w, y: r.y + r.h });
                    self.d2d_ctx.FillRoundedRectangle(&rr, &self.grad_lumn_active);
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.52));
                } else {
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.08));
                    self.d2d_ctx.FillRoundedRectangle(&rr, &self.brush);
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.16));
                }
                self.d2d_ctx.DrawRoundedRectangle(&rr, &self.brush, 1.0, None);
                self.draw_text(label, &self.tf_ui_sm, r, rgba(1.0, 1.0, 1.0, if active { 1.0 } else { 0.85 }));
                state.hits.push(HitRegion { rect: r, action: HitAction::LumnSetMode(*m) });
            }

            // 4 exact sliders
            let sliders = [
                ("Brightness", format!("{}%", (state.lumn.brightness * 100.0).round() as i32), (state.lumn.brightness - 0.10) / 0.90, HitAction::LumnSliderBrightness),
                ("Edge Thickness", format!("{}px", state.lumn.thickness.round() as i32), (state.lumn.thickness - 6.0) / 90.0, HitAction::LumnSliderThickness),
                ("Glow Spread", format!("{}px", state.lumn.spread.round() as i32), (state.lumn.spread - 20.0) / 180.0, HitAction::LumnSliderSpread),
                ("Beat Sensitivity / Speed", format!("{:.1}x", state.lumn.speed), (state.lumn.speed - 0.40) / 2.20, HitAction::LumnSliderSpeed),
            ];
            let mut sy = py + 132.0;
            for (label, val, pct, act) in sliders {
                let p = pct.clamp(0.0, 1.0);
                self.draw_text(label, &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 185.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.72));
                self.draw_text(&val, &self.tf_ui_right_sm, RectF { x: px + pw - 74.0, y: sy, w: 58.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.90));
                let tr = RectF { x: px + 16.0, y: sy + 20.0, w: pw - 32.0, h: 5.0 };
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.18));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: tr.x, top: tr.y, right: tr.x + tr.w, bottom: tr.y + tr.h },
                        radiusX: 2.5,
                        radiusY: 2.5,
                    },
                    &self.brush,
                );
                self.brush.SetColor(&rgba(0.984, 0.749, 0.141, 0.95));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: tr.x, top: tr.y, right: tr.x + tr.w * p, bottom: tr.y + tr.h },
                        radiusX: 2.5,
                        radiusY: 2.5,
                    },
                    &self.brush,
                );
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.98));
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: tr.x + tr.w * p, y: tr.y + 2.5 }, radiusX: 6.5, radiusY: 6.5 },
                    &self.brush,
                );
                state.hits.push(HitRegion { rect: RectF { x: tr.x, y: tr.y - 8.0, w: tr.w, h: 20.0 }, action: act });
                sy += 36.0;
            }

            // Divider + full-width checkbox rows: Album Color Sync & Audio Reactive Pulse
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.10));
            self.d2d_ctx.DrawLine(D2D_POINT_2F { x: px + 16.0, y: sy + 2.0 }, D2D_POINT_2F { x: px + pw - 16.0, y: sy + 2.0 }, &self.brush, 1.0, None);
            sy += 10.0;

            for (label, checked, action) in [
                ("Album Color Sync", state.lumn.album_sync, HitAction::LumnToggleAlbumSync),
                ("Audio Reactive Pulse", state.lumn.audio_pulse, HitAction::LumnToggleAudioPulse),
            ] {
                let row_r = RectF { x: px + 16.0, y: sy, w: pw - 32.0, h: 22.0 };
                self.draw_text(label, &self.tf_ui_left, row_r, rgba(1.0, 1.0, 1.0, 0.82));
                self.draw_checkbox(RectF { x: px + pw - 32.0, y: sy + 3.0, w: 16.0, h: 16.0 }, checked);
                state.hits.push(HitRegion { rect: row_r, action });
                sy += 26.0;
            }

            // Divider + Manual Color 6 circular swatches + custom color box
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.10));
            self.d2d_ctx.DrawLine(D2D_POINT_2F { x: px + 16.0, y: sy + 4.0 }, D2D_POINT_2F { x: px + pw - 16.0, y: sy + 4.0 }, &self.brush, 1.0, None);
            sy += 10.0;
            self.draw_text("Manual Color", &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 120.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.65));
            sy += 22.0;

            let step = (pw - 32.0 - 24.0) / 6.0;
            for (idx, col) in LUMN_SWATCHES.iter().enumerate() {
                let cx = px + 28.0 + idx as f32 * step;
                let cy = sy + 12.0;
                let selected = !state.lumn.album_sync && state.lumn.manual_color_idx == idx;
                self.brush.SetColor(&rgba(col[0], col[1], col[2], 1.0));
                self.d2d_ctx.FillEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 11.0, radiusY: 11.0 },
                    &self.brush,
                );
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if selected { 0.95 } else { 0.22 }));
                self.d2d_ctx.DrawEllipse(
                    &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 11.5, radiusY: 11.5 },
                    &self.brush,
                    if selected { 2.0 } else { 1.2 },
                    None,
                );
                state.hits.push(HitRegion {
                    rect: RectF { x: cx - 12.0, y: cy - 12.0, w: 24.0, h: 24.0 },
                    action: HitAction::LumnSetManualColor(idx),
                });
            }
            // Custom square swatch at slot 6
            let custom_x = px + pw - 40.0;
            let custom_r = RectF { x: custom_x, y: sy, w: 24.0, h: 24.0 };
            let custom_col = state.lumn.manual_color;
            let custom_sel = !state.lumn.album_sync && state.lumn.manual_color_idx == 6;
            self.brush.SetColor(&rgba(custom_col[0], custom_col[1], custom_col[2], 1.0));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: custom_r.x + 2.0, top: custom_r.y + 2.0, right: custom_r.x + 22.0, bottom: custom_r.y + 22.0 },
                    radiusX: 5.0,
                    radiusY: 5.0,
                },
                &self.brush,
            );
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if custom_sel { 0.95 } else { 0.28 }));
            self.d2d_ctx.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: custom_r.x + 1.0, top: custom_r.y + 1.0, right: custom_r.x + 23.0, bottom: custom_r.y + 23.0 },
                    radiusX: 5.5,
                    radiusY: 5.5,
                },
                &self.brush,
                if custom_sel { 2.0 } else { 1.2 },
                None,
            );
            state.hits.push(HitRegion { rect: custom_r, action: HitAction::LumnCycleCustomColor });
        }

        unsafe fn draw_album_blur_backdrop(&self, w: f32, h: f32, opacity: f32) {
            if let Some(bmp) = self.cover_blur_bmp.as_ref().or(self.cover_bmp.as_ref()) {
                let sz = bmp.GetSize();
                let img_ar = sz.width / sz.height.max(1.0);
                let win_ar = w / h.max(1.0);
                let src = if win_ar > img_ar {
                    let crop_h = sz.width / win_ar;
                    let top = (sz.height - crop_h) * 0.5;
                    D2D_RECT_F { left: 0.0, top, right: sz.width, bottom: top + crop_h }
                } else {
                    let crop_w = sz.height * win_ar;
                    let left = (sz.width - crop_w) * 0.5;
                    D2D_RECT_F { left, top: 0.0, right: left + crop_w, bottom: sz.height }
                };
                let pad_x = w * 0.04;
                let pad_y = h * 0.04;
                self.d2d_ctx.DrawBitmap(
                    bmp,
                    Some(&D2D_RECT_F { left: -pad_x, top: -pad_y, right: w + pad_x, bottom: h + pad_y }),
                    opacity,
                    D2D1_INTERPOLATION_MODE_LINEAR,
                    Some(&src),
                    None,
                );
                self.grad_vignette.SetCenter(D2D_POINT_2F { x: w * 0.5, y: h * 0.5 });
                self.grad_vignette.SetRadiusX(w * 0.68);
                self.grad_vignette.SetRadiusY(h * 0.72);
                self.d2d_ctx.FillRectangle(
                    &D2D_RECT_F { left: 0.0, top: 0.0, right: w, bottom: h },
                    &self.grad_vignette,
                );
            }
        }

        #[allow(clippy::too_many_arguments)]
        unsafe fn draw_music_object(
            &self,
            state: &AppState,
            media: &MediaState,
            bass: f32,
            t: f32,
            w: f32,
            h: f32,
            c0: [f32; 3],
            c1: [f32; 3],
            c2: [f32; 3],
        ) {
            let cx = w * 0.5;
            let cy = h * 0.5;
            let oscale = state.object_scale.clamp(0.60, 1.60);
            match state.music_object {
                MusicObject::None => {}
                MusicObject::Vinyl => {
                    let r = (w.min(h) * 0.21).clamp(115.0, 165.0) * oscale * (1.0 + bass * 0.04);
                    // Outer dark vinyl disc
                    self.brush.SetColor(&rgba(0.055, 0.059, 0.082, 0.96));
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r },
                        &self.brush,
                    );
                    // Concentric vinyl grooves
                    for k in 1..11 {
                        let gr = r * (0.42 + k as f32 * 0.052);
                        self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if k % 2 == 0 { 0.06 } else { 0.025 }));
                        self.d2d_ctx.DrawEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: gr, radiusY: gr },
                            &self.brush,
                            1.0,
                            None,
                        );
                    }
                    // Accent rim
                    self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.88));
                    self.d2d_ctx.DrawEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r },
                        &self.brush,
                        2.5,
                        None,
                    );
                    // Center spinning album label
                    let lr = r * 0.38;
                    self.draw_cover_circle(cx, cy, lr, state.ring_angle);
                    // Center spindle hole
                    self.brush.SetColor(&rgba(0.03, 0.035, 0.05, 1.0));
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: 6.5, radiusY: 6.5 },
                        &self.brush,
                    );
                    // Stylized tonearm
                    let arm_x = cx + r * 0.92;
                    let arm_y = cy - r * 0.78;
                    self.brush.SetColor(&rgba(0.85, 0.88, 0.95, 0.75));
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: arm_x, y: arm_y }, radiusX: 9.0, radiusY: 9.0 },
                        &self.brush,
                    );
                    self.d2d_ctx.DrawLine(
                        D2D_POINT_2F { x: arm_x, y: arm_y },
                        D2D_POINT_2F { x: cx + r * 0.52, y: cy + r * 0.28 },
                        &self.brush,
                        3.0,
                        &self.stroke_round,
                    );
                }
                MusicObject::Cassette => {
                    let cw = 320.0 * oscale;
                    let ch = 200.0 * oscale;
                    let r = RectF { x: cx - cw * 0.5, y: cy - ch * 0.5, w: cw, h: ch };
                    self.draw_smoked_glass(r, 18.0, GlassTier::Thick, false, Some(rgba(c0[0], c0[1], c0[2], 0.52)));
                    // Label strip
                    let lbl = RectF { x: r.x + 18.0, y: r.y + 18.0, w: cw - 36.0, h: 48.0 };
                    self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.24));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: lbl.x, top: lbl.y, right: lbl.x + lbl.w, bottom: lbl.y + lbl.h },
                            radiusX: 10.0,
                            radiusY: 10.0,
                        },
                        &self.brush,
                    );
                    let title = if media.title.is_empty() { "CYMATIX TAPE" } else { &media.title };
                    self.draw_text(title, &self.tf_ui, RectF { x: lbl.x + 10.0, y: lbl.y + 6.0, w: lbl.w - 20.0, h: 18.0 }, rgba(1.0, 1.0, 1.0, 0.94));
                    self.draw_text(&media.artist, &self.tf_ui_xs, RectF { x: lbl.x + 10.0, y: lbl.y + 24.0, w: lbl.w - 20.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.65));

                    // Tape window + dual spinning spools
                    let win = RectF { x: r.x + 48.0, y: r.y + 84.0, w: cw - 96.0, h: 68.0 };
                    self.brush.SetColor(&rgba(0.02, 0.024, 0.038, 0.90));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: win.x, top: win.y, right: win.x + win.w, bottom: win.y + win.h },
                            radiusX: 12.0,
                            radiusY: 12.0,
                        },
                        &self.brush,
                    );
                    for &sx in &[win.x + 46.0, win.x + win.w - 46.0] {
                        let sy = win.y + win.h * 0.5;
                        self.brush.SetColor(&rgba(c1[0], c1[1], c1[2], 0.85));
                        self.d2d_ctx.DrawEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: sx, y: sy }, radiusX: 22.0, radiusY: 22.0 },
                            &self.brush,
                            2.2,
                            None,
                        );
                        for spoke in 0..3 {
                            let ang = state.ring_angle * 2.2 + spoke as f32 * (std::f32::consts::TAU / 3.0);
                            let (sa, ca) = ang.sin_cos();
                            self.d2d_ctx.DrawLine(
                                D2D_POINT_2F { x: sx + ca * 5.0, y: sy + sa * 5.0 },
                                D2D_POINT_2F { x: sx + ca * 19.0, y: sy + sa * 19.0 },
                                &self.brush,
                                2.0,
                                &self.stroke_round,
                            );
                        }
                    }
                }
                MusicObject::Cd => {
                    let r = (w.min(h) * 0.19).clamp(108.0, 152.0) * oscale * (1.0 + bass * 0.04);
                    // Cover clipped to CD circle
                    if !self.draw_cover_circle(cx, cy, r, state.ring_angle) {
                        self.brush.SetColor(&rgba(0.16, 0.18, 0.24, 0.90));
                        self.d2d_ctx.FillEllipse(
                            &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r },
                            &self.brush,
                        );
                    }
                    // Iridescent sheen arcs
                    for (idx, col) in [c0, c1, c2].iter().enumerate() {
                        let a = t * 0.7 + idx as f32 * 2.1;
                        let (sa, ca) = a.sin_cos();
                        self.brush.SetColor(&rgba(col[0], col[1], col[2], 0.24));
                        self.d2d_ctx.DrawLine(
                            D2D_POINT_2F { x: cx - ca * r * 0.92, y: cy - sa * r * 0.92 },
                            D2D_POINT_2F { x: cx + ca * r * 0.92, y: cy + sa * r * 0.92 },
                            &self.brush,
                            14.0,
                            &self.stroke_round,
                        );
                    }
                    // Outer silver rim + polycarbonate inner ring + center hole
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.55));
                    self.d2d_ctx.DrawEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r, radiusY: r },
                        &self.brush,
                        2.0,
                        None,
                    );
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.25));
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r * 0.26, radiusY: r * 0.26 },
                        &self.brush,
                    );
                    self.brush.SetColor(&rgba(0.03, 0.035, 0.05, 1.0));
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: cx, y: cy }, radiusX: r * 0.13, radiusY: r * 0.13 },
                        &self.brush,
                    );
                }
                MusicObject::Neon => {
                    let nw = (w * 0.42).clamp(280.0, 520.0) * oscale;
                    let nh = 112.0 * oscale;
                    let r = RectF { x: cx - nw * 0.5, y: cy - nh * 0.5, w: nw, h: nh };
                    // Soft neon outer bloom rings
                    for (spread, a) in [(10.0, 0.12 + bass * 0.10), (4.0, 0.24 + bass * 0.16)] {
                        self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], a));
                        self.d2d_ctx.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: r.x - spread,
                                    top: r.y - spread,
                                    right: r.x + r.w + spread,
                                    bottom: r.y + r.h + spread,
                                },
                                radiusX: 22.0,
                                radiusY: 22.0,
                            },
                            &self.brush,
                            3.0,
                            None,
                        );
                    }
                    self.draw_smoked_glass(r, 18.0, GlassTier::Clock, false, Some(rgba(c1[0], c1[1], c1[2], 0.92)));
                    let title = if media.title.is_empty() { "CYMATIX STUDIO" } else { &media.title };
                    self.draw_text(title, &self.tf_lyric_dim_center, RectF { x: r.x + 16.0, y: r.y + 18.0, w: nw - 32.0, h: 42.0 }, rgba(1.0, 1.0, 1.0, 0.96));
                    self.draw_text(&media.artist, &self.tf_ui, RectF { x: r.x + 16.0, y: r.y + 64.0, w: nw - 32.0, h: 24.0 }, rgba(c1[0], c1[1], c1[2], 0.92));
                }
            }
        }

        unsafe fn draw_normal_lyrics(&self, media: &MediaState, w: f32, h: f32) {
            let pos = media.live_position() as f32 + media.lyric_offset;
            let mut cur_idx = 0usize;
            for (i, line) in media.lyrics.iter().enumerate() {
                if pos >= line.time {
                    cur_idx = i;
                } else {
                    break;
                }
            }
            let lx = (w * 0.038).clamp(24.0, 60.0);
            let lw = (w * 0.29).clamp(230.0, 380.0);
            let cy = h * 0.47;
            if cur_idx > 0 {
                self.draw_text(
                    &media.lyrics[cur_idx - 1].text,
                    &self.tf_normal_lyric_dim,
                    RectF { x: lx, y: cy - 62.0, w: lw, h: 42.0 },
                    rgba(1.0, 1.0, 1.0, 0.34),
                );
            }
            self.draw_text(
                &media.lyrics[cur_idx].text,
                &self.tf_normal_lyric_active,
                RectF { x: lx, y: cy - 16.0, w: lw, h: 74.0 },
                rgba(1.0, 1.0, 1.0, 0.95),
            );
            if let Some(next_l) = media.lyrics.get(cur_idx + 1) {
                self.draw_text(
                    &next_l.text,
                    &self.tf_normal_lyric_dim,
                    RectF { x: lx, y: cy + 62.0, w: lw, h: 42.0 },
                    rgba(1.0, 1.0, 1.0, 0.40),
                );
            }
        }

        unsafe fn draw_studio_drawer(
            &self,
            state: &mut AppState,
            h: f32,
            c0: [f32; 3],
            bass: f32,
            mid: f32,
            high: f32,
        ) {
            let pw = 324.0;
            let ph = (h - 172.0).clamp(430.0, 540.0);
            let px = 16.0;
            let py = 58.0;
            let panel = RectF { x: px, y: py, w: pw, h: ph };
            self.draw_smoked_glass(panel, 20.0, GlassTier::Thick, false, None);

            self.draw_text("CYMATIX STUDIO", &self.tf_ui_bold, RectF { x: px + 16.0, y: py + 14.0, w: 180.0, h: 20.0 }, rgba(1.0, 1.0, 1.0, 0.94));
            let r_close = RectF { x: px + pw - 34.0, y: py + 12.0, w: 22.0, h: 22.0 };
            self.draw_icon_stroke(&self.icons.close_x, r_close.x + 11.0, r_close.y + 11.0, 12.0, rgba(1.0, 1.0, 1.0, 0.65), 1.6);
            state.hits.push(HitRegion { rect: r_close, action: HitAction::CloseStudioDrawer });

            // 3-Tab Switcher: Visuals | Tuning | Scene
            let mut sy = py + 42.0;
            let tab_w = (pw - 32.0 - 12.0) / 3.0;
            for (ti, tlbl) in ["Visuals", "Tuning", "Scene"].iter().enumerate() {
                let tr = RectF { x: px + 16.0 + ti as f32 * (tab_w + 6.0), y: sy, w: tab_w, h: 26.0 };
                let active = state.studio_tab == ti as u8;
                self.brush.SetColor(&if active { rgba(c0[0], c0[1], c0[2], 0.90) } else { rgba(1.0, 1.0, 1.0, 0.08) });
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: tr.x, top: tr.y, right: tr.x + tr.w, bottom: tr.y + tr.h }, radiusX: 9.0, radiusY: 9.0 },
                    &self.brush,
                );
                self.draw_text(tlbl, &self.tf_ui_sm, tr, if active { rgba(0.02, 0.02, 0.04, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.84) });
                state.hits.push(HitRegion { rect: tr, action: HitAction::StudioTab(ti as u8) });
            }
            sy += 36.0;

            let bw = (pw - 38.0) * 0.5;
            if state.studio_tab == 0 {
                // TAB 0: Visualizers + Music Objects + Background
                self.draw_text("Visualizers", &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 140.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.62));
                sy += 20.0;
                for (i, v) in VizId::ALL.iter().enumerate() {
                    let col = (i % 2) as f32;
                    let row = (i / 2) as f32;
                    let r = RectF { x: px + 16.0 + col * (bw + 6.0), y: sy + row * 28.0, w: bw, h: 24.0 };
                    let active = state.viz == *v;
                    self.brush.SetColor(&if active { rgba(c0[0], c0[1], c0[2], 0.90) } else { rgba(1.0, 1.0, 1.0, 0.08) });
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 8.0, radiusY: 8.0 },
                        &self.brush,
                    );
                    self.draw_text(v.name(), &self.tf_ui_sm, r, if active { rgba(0.02, 0.02, 0.04, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.86) });
                    state.hits.push(HitRegion { rect: r, action: HitAction::SelectViz(*v) });
                }
                sy += 5.0 * 28.0 + 12.0;

                self.draw_text("Music Objects", &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 140.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.62));
                sy += 20.0;
                let obw = (pw - 32.0 - 16.0) / 5.0;
                for (i, obj) in MusicObject::ALL.iter().enumerate() {
                    let r = RectF { x: px + 16.0 + i as f32 * (obw + 4.0), y: sy, w: obw, h: 24.0 };
                    let active = state.music_object == *obj;
                    self.brush.SetColor(&if active { rgba(c0[0], c0[1], c0[2], 0.90) } else { rgba(1.0, 1.0, 1.0, 0.08) });
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 8.0, radiusY: 8.0 },
                        &self.brush,
                    );
                    self.draw_text(obj.name(), &self.tf_ui_xs, r, if active { rgba(0.02, 0.02, 0.04, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.86) });
                    state.hits.push(HitRegion { rect: r, action: HitAction::SelectObject(*obj) });
                }
                sy += 36.0;

                self.draw_text("Background", &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 140.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.62));
                sy += 20.0;
                let bgw = (pw - 32.0 - 12.0) / 3.0;
                for (i, bg) in BackdropMode::ALL.iter().enumerate() {
                    let r = RectF { x: px + 16.0 + i as f32 * (bgw + 6.0), y: sy, w: bgw, h: 24.0 };
                    let active = state.backdrop_mode == *bg;
                    self.brush.SetColor(&if active { rgba(c0[0], c0[1], c0[2], 0.90) } else { rgba(1.0, 1.0, 1.0, 0.08) });
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 8.0, radiusY: 8.0 },
                        &self.brush,
                    );
                    self.draw_text(bg.name(), &self.tf_ui_xs, r, if active { rgba(0.02, 0.02, 0.04, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.86) });
                    state.hits.push(HitRegion { rect: r, action: HitAction::SelectBackdrop(*bg) });
                }
            } else if state.studio_tab == 1 {
                // TAB 1: Live Signal Meter + Objects / Bars / Intensity Sliders (v3.2.0)
                self.draw_text("Live Signal Meter", &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 160.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.68));
                sy += 22.0;

                let mw = (pw - 32.0 - 12.0) / 3.0;
                for (mi, (mlbl, mval)) in [("BASS", bass), ("MIDS", mid), ("HIGHS", high)].iter().enumerate() {
                    let mr = RectF { x: px + 16.0 + mi as f32 * (mw + 6.0), y: sy, w: mw, h: 46.0 };
                    self.brush.SetColor(&rgba(0.0, 0.0, 0.0, 0.32));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: mr.x, top: mr.y, right: mr.x + mr.w, bottom: mr.y + mr.h }, radiusX: 10.0, radiusY: 10.0 },
                        &self.brush,
                    );
                    self.draw_text(mlbl, &self.tf_ui_xs, RectF { x: mr.x, y: mr.y + 4.0, w: mr.w, h: 14.0 }, rgba(1.0, 1.0, 1.0, 0.55));
                    let pct_str = format!("{}%", (mval * 100.0).round() as i32);
                    self.draw_text(&pct_str, &self.tf_ui_sm, RectF { x: mr.x, y: mr.y + 18.0, w: mr.w, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.94));
                    let bar_w = (mr.w - 14.0) * mval.clamp(0.0, 1.0);
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.12));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: mr.x + 7.0, top: mr.y + 37.0, right: mr.x + mr.w - 7.0, bottom: mr.y + 41.0 }, radiusX: 2.0, radiusY: 2.0 },
                        &self.brush,
                    );
                    self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.94));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: mr.x + 7.0, top: mr.y + 37.0, right: mr.x + 7.0 + bar_w, bottom: mr.y + 41.0 }, radiusX: 2.0, radiusY: 2.0 },
                        &self.brush,
                    );
                }
                sy += 58.0;

                let sliders = [
                    ("Audio Intensity", format!("{:.2}x", state.sensitivity), ((state.sensitivity - 0.40) / 2.00).clamp(0.0, 1.0), HitAction::SliderSensitivity),
                    ("Bar Density / Detail", format!("{}%", (state.bar_density * 100.0).round() as i32), ((state.bar_density - 0.50) / 1.00).clamp(0.0, 1.0), HitAction::SliderDensity),
                    ("Motion Smoothing", format!("{}%", (state.smoothing * 100.0).round() as i32), ((state.smoothing - 0.30) / 0.65).clamp(0.0, 1.0), HitAction::SliderSmoothing),
                    ("Glow Intensity", format!("{}%", (state.glow_intensity * 100.0).round() as i32), (state.glow_intensity / 1.80).clamp(0.0, 1.0), HitAction::SliderGlow),
                    ("Object Scale", format!("{}%", (state.object_scale * 100.0).round() as i32), ((state.object_scale - 0.60) / 1.00).clamp(0.0, 1.0), HitAction::SliderObjectScale),
                ];
                for (label, val_str, pct, act) in sliders {
                    self.draw_text(label, &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 185.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.84));
                    self.draw_text(&val_str, &self.tf_ui_right_sm, RectF { x: px + pw - 74.0, y: sy, w: 58.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.94));
                    let tr = RectF { x: px + 16.0, y: sy + 22.0, w: pw - 32.0, h: 5.0 };
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.16));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: tr.x, top: tr.y, right: tr.x + tr.w, bottom: tr.y + tr.h }, radiusX: 2.5, radiusY: 2.5 },
                        &self.brush,
                    );
                    self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.95));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: tr.x, top: tr.y, right: tr.x + tr.w * pct, bottom: tr.y + tr.h }, radiusX: 2.5, radiusY: 2.5 },
                        &self.brush,
                    );
                    self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.98));
                    self.d2d_ctx.FillEllipse(
                        &D2D1_ELLIPSE { point: D2D_POINT_2F { x: tr.x + tr.w * pct, y: tr.y + 2.5 }, radiusX: 6.5, radiusY: 6.5 },
                        &self.brush,
                    );
                    state.hits.push(HitRegion { rect: RectF { x: tr.x, y: tr.y - 9.0, w: tr.w, h: 22.0 }, action: act });
                    sy += 44.0;
                }
            } else {
                // TAB 2: Color Themes + Toggles
                self.draw_text("Color Theme", &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 140.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.62));
                sy += 20.0;
                for (i, th) in THEMES.iter().enumerate() {
                    let col = (i % 2) as f32;
                    let row = (i / 2) as f32;
                    let r = RectF { x: px + 16.0 + col * (bw + 6.0), y: sy + row * 30.0, w: bw, h: 26.0 };
                    let active = !state.album_mood_sync && state.theme_idx == i;
                    self.brush.SetColor(&if active { rgba(th.c0[0], th.c0[1], th.c0[2], 0.90) } else { rgba(1.0, 1.0, 1.0, 0.08) });
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 8.0, radiusY: 8.0 },
                        &self.brush,
                    );
                    self.draw_text(th.name, &self.tf_ui_sm, r, if active { rgba(0.02, 0.02, 0.04, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.86) });
                    state.hits.push(HitRegion { rect: r, action: HitAction::SelectTheme(i) });
                }
                sy += 3.0 * 30.0 + 18.0;

                self.draw_text("Display Options", &self.tf_ui_left, RectF { x: px + 16.0, y: sy, w: 140.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.62));
                sy += 24.0;
                for (label, checked, act) in [
                    ("Album Mood Sync", state.album_mood_sync, HitAction::ToggleAlbumMoodSync),
                    ("Floating Lyrics (Normal)", state.show_normal_lyrics, HitAction::ToggleNormalLyrics),
                    ("Show Clock Widget", state.show_clock, HitAction::ToggleClock),
                ] {
                    let row = RectF { x: px + 16.0, y: sy, w: pw - 32.0, h: 24.0 };
                    self.draw_text(label, &self.tf_ui_left, row, rgba(1.0, 1.0, 1.0, 0.86));
                    self.draw_checkbox(RectF { x: px + pw - 32.0, y: sy + 4.0, w: 16.0, h: 16.0 }, checked);
                    state.hits.push(HitRegion { rect: row, action: act });
                    sy += 30.0;
                }
            }
        }

        unsafe fn draw_playlist_drawer(
            &self,
            state: &mut AppState,
            _media: &MediaState,
            sp: &SpotifyState,
            w: f32,
            h: f32,
            c0: [f32; 3],
        ) {
            let pw = (w - 40.0).min(388.0);
            let ph = 304.0;
            let px = 20.0;
            let py = (h - 138.0 - 20.0 - ph - 10.0).max(60.0);
            let panel = RectF { x: px, y: py, w: pw, h: ph };
            self.draw_smoked_glass(panel, 20.0, GlassTier::Thick, false, Some(rgba(c0[0], c0[1], c0[2], 0.32)));

            self.draw_text("PLAYLIST & QUEUE", &self.tf_ui_bold, RectF { x: px + 16.0, y: py + 12.0, w: 180.0, h: 20.0 }, rgba(1.0, 1.0, 1.0, 0.94));
            let r_close = RectF { x: px + pw - 34.0, y: py + 10.0, w: 22.0, h: 22.0 };
            self.draw_icon_stroke(&self.icons.close_x, r_close.x + 11.0, r_close.y + 11.0, 12.0, rgba(1.0, 1.0, 1.0, 0.65), 1.6);
            state.hits.push(HitRegion { rect: r_close, action: HitAction::ClosePlaylistDrawer });

            // 3 Tabs: Spotify Lists | Recent | Local Audio
            let mut sy = py + 38.0;
            let tw = (pw - 32.0 - 12.0) / 3.0;
            for (ti, lbl) in ["Spotify Lists", "Recent", "Local Audio"].iter().enumerate() {
                let tr = RectF { x: px + 16.0 + ti as f32 * (tw + 6.0), y: sy, w: tw, h: 24.0 };
                let active = state.playlist_tab == ti as u8;
                self.brush.SetColor(&if active { rgba(c0[0], c0[1], c0[2], 0.88) } else { rgba(1.0, 1.0, 1.0, 0.08) });
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: tr.x, top: tr.y, right: tr.x + tr.w, bottom: tr.y + tr.h }, radiusX: 8.0, radiusY: 8.0 },
                    &self.brush,
                );
                self.draw_text(lbl, &self.tf_ui_xs, tr, if active { rgba(0.02, 0.02, 0.04, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.84) });
                state.hits.push(HitRegion { rect: tr, action: HitAction::PlaylistTab(ti as u8) });
            }
            sy += 32.0;

            if state.playlist_tab == 0 {
                if !sp.connected {
                    self.draw_text(
                        "Connect Spotify Premium Sync (top bar) to browse your playlists.",
                        &self.tf_ui_left_sm,
                        RectF { x: px + 16.0, y: sy + 8.0, w: pw - 32.0, h: 36.0 },
                        rgba(1.0, 1.0, 1.0, 0.65),
                    );
                    let r_sp = RectF { x: px + 16.0, y: sy + 52.0, w: 170.0, h: 28.0 };
                    self.brush.SetColor(&rgba(0.204, 0.827, 0.600, 0.25));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_sp.x, top: r_sp.y, right: r_sp.x + r_sp.w, bottom: r_sp.y + r_sp.h }, radiusX: 10.0, radiusY: 10.0 },
                        &self.brush,
                    );
                    self.draw_text("Open Spotify Sync", &self.tf_ui_sm, r_sp, rgba(0.431, 0.945, 0.745, 0.98));
                    state.hits.push(HitRegion { rect: r_sp, action: HitAction::ToggleSpotifyPanel });
                } else if sp.playlists.is_empty() {
                    self.draw_text("No playlists loaded yet.", &self.tf_ui_left_sm, RectF { x: px + 16.0, y: sy + 8.0, w: pw - 32.0, h: 20.0 }, rgba(1.0, 1.0, 1.0, 0.58));
                } else {
                    for (idx, pl) in sp.playlists.iter().take(7).enumerate() {
                        let rr = RectF { x: px + 16.0, y: sy + idx as f32 * 31.0, w: pw - 32.0, h: 27.0 };
                        let hov = rr.contains(state.mouse_x, state.mouse_y);
                        self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if hov { 0.14 } else { 0.06 }));
                        self.d2d_ctx.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: rr.x, top: rr.y, right: rr.x + rr.w, bottom: rr.y + rr.h }, radiusX: 8.0, radiusY: 8.0 },
                            &self.brush,
                        );
                        self.draw_text(&pl.name, &self.tf_ui_left_sm, RectF { x: rr.x + 10.0, y: rr.y, w: rr.w - 72.0, h: rr.h }, rgba(1.0, 1.0, 1.0, 0.92));
                        let cnt = format!("{} tracks", pl.total);
                        self.draw_text(&cnt, &self.tf_ui_right_sm, RectF { x: rr.x + rr.w - 64.0, y: rr.y, w: 54.0, h: rr.h }, rgba(1.0, 1.0, 1.0, 0.50));
                        state.hits.push(HitRegion { rect: rr, action: HitAction::SpotifyPlayPlaylist(idx) });
                    }
                }
            } else if state.playlist_tab == 1 {
                if !sp.connected {
                    self.draw_text(
                        "Connect Spotify Premium Sync to view recently played tracks.",
                        &self.tf_ui_left_sm,
                        RectF { x: px + 16.0, y: sy + 8.0, w: pw - 32.0, h: 36.0 },
                        rgba(1.0, 1.0, 1.0, 0.65),
                    );
                } else if sp.recent.is_empty() {
                    self.draw_text("No recent tracks yet.", &self.tf_ui_left_sm, RectF { x: px + 16.0, y: sy + 8.0, w: pw - 32.0, h: 20.0 }, rgba(1.0, 1.0, 1.0, 0.58));
                } else {
                    for (idx, tr) in sp.recent.iter().take(7).enumerate() {
                        let rr = RectF { x: px + 16.0, y: sy + idx as f32 * 31.0, w: pw - 32.0, h: 27.0 };
                        let hov = rr.contains(state.mouse_x, state.mouse_y);
                        self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if hov { 0.14 } else { 0.06 }));
                        self.d2d_ctx.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: rr.x, top: rr.y, right: rr.x + rr.w, bottom: rr.y + rr.h }, radiusX: 8.0, radiusY: 8.0 },
                            &self.brush,
                        );
                        let line = format!("{} — {}", tr.title, tr.artist);
                        self.draw_text(&line, &self.tf_ui_left_sm, RectF { x: rr.x + 10.0, y: rr.y, w: rr.w - 20.0, h: rr.h }, rgba(1.0, 1.0, 1.0, 0.90));
                        state.hits.push(HitRegion { rect: rr, action: HitAction::SpotifyPlayRecent(idx) });
                    }
                }
            } else {
                // Local Audio Files
                let r_add = RectF { x: px + 16.0, y: sy, w: pw - 32.0, h: 28.0 };
                let hov_a = r_add.contains(state.mouse_x, state.mouse_y);
                self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], if hov_a { 0.34 } else { 0.22 }));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_add.x, top: r_add.y, right: r_add.x + r_add.w, bottom: r_add.y + r_add.h }, radiusX: 9.0, radiusY: 9.0 },
                    &self.brush,
                );
                self.draw_text("+ Open Local Audio File (MP3 / WAV / M4A / FLAC)", &self.tf_ui_sm, r_add, rgba(1.0, 1.0, 1.0, 0.96));
                state.hits.push(HitRegion { rect: r_add, action: HitAction::OpenLocalAudio });
                sy += 36.0;

                if state.local_tracks.is_empty() {
                    self.draw_text(
                        "No local audio files loaded yet. Click above or press Audio.",
                        &self.tf_ui_left_sm,
                        RectF { x: px + 16.0, y: sy + 6.0, w: pw - 32.0, h: 32.0 },
                        rgba(1.0, 1.0, 1.0, 0.58),
                    );
                } else {
                    for (idx, lt) in state.local_tracks.iter().take(6).enumerate() {
                        let rr = RectF { x: px + 16.0, y: sy + idx as f32 * 30.0, w: pw - 32.0, h: 26.0 };
                        let active = state.audio_source == AudioSource::LocalFile && state.local_track_idx == Some(idx);
                        let hov = rr.contains(state.mouse_x, state.mouse_y);
                        self.brush.SetColor(&if active {
                            rgba(c0[0], c0[1], c0[2], 0.28)
                        } else if hov {
                            rgba(1.0, 1.0, 1.0, 0.14)
                        } else {
                            rgba(1.0, 1.0, 1.0, 0.06)
                        });
                        self.d2d_ctx.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: rr.x, top: rr.y, right: rr.x + rr.w, bottom: rr.y + rr.h }, radiusX: 8.0, radiusY: 8.0 },
                            &self.brush,
                        );
                        self.draw_text(&lt.title, &self.tf_ui_left_sm, RectF { x: rr.x + 10.0, y: rr.y, w: rr.w - 20.0, h: rr.h }, rgba(1.0, 1.0, 1.0, if active { 1.0 } else { 0.88 }));
                        state.hits.push(HitRegion { rect: rr, action: HitAction::PlayLocalTrack(idx) });
                    }
                }
            }
        }

        unsafe fn draw_spotify_panel(
            &self,
            state: &mut AppState,
            media: &MediaState,
            sp: &SpotifyState,
            w: f32,
            h: f32,
            _c0: [f32; 3],
        ) {
            let pw = 356.0;
            let ph = if sp.connected { (h - 126.0).clamp(420.0, 520.0) } else { 378.0 };
            let px = (340.0_f32).min((w - pw - 16.0).max(16.0));
            let py = 58.0;
            let panel = RectF { x: px, y: py, w: pw, h: ph };
            self.draw_smoked_glass(panel, 20.0, GlassTier::Thick, false, Some(rgba(0.204, 0.827, 0.600, 0.38)));

            // Header
            let dot_col = if sp.connected && sp.api_error.is_empty() {
                rgba(0.204, 0.827, 0.600, 1.0)
            } else if sp.connected || sp.oauth_pending {
                rgba(0.984, 0.749, 0.141, 1.0)
            } else {
                rgba(0.204, 0.827, 0.600, 0.60)
            };
            self.brush.SetColor(&dot_col);
            self.d2d_ctx.FillEllipse(
                &D2D1_ELLIPSE { point: D2D_POINT_2F { x: px + 22.0, y: py + 24.0 }, radiusX: 4.5, radiusY: 4.5 },
                &self.brush,
            );
            self.draw_text(
                "SPOTIFY PREMIUM SYNC",
                &self.tf_ui_bold,
                RectF { x: px + 34.0, y: py + 14.0, w: 185.0, h: 20.0 },
                rgba(0.431, 0.906, 0.718, 0.98),
            );
            let r_close = RectF { x: px + pw - 34.0, y: py + 12.0, w: 22.0, h: 22.0 };
            self.draw_icon_stroke(&self.icons.close_x, r_close.x + 11.0, r_close.y + 11.0, 12.0, rgba(1.0, 1.0, 1.0, 0.68), 1.6);
            state.hits.push(HitRegion { rect: r_close, action: HitAction::CloseSpotifyPanel });

            // Status line
            let status_str = if sp.oauth_pending {
                "Waiting for browser OAuth login..."
            } else if sp.connected && sp.api_error.is_empty() {
                "Connected via OAuth PKCE (Live API + Remote)"
            } else if sp.connected {
                "Logged in (Windows SMTC active fallback)"
            } else if media.is_spotify {
                "Windows SMTC Live · Connect OAuth for Playlists"
            } else {
                "Connect via OAuth PKCE (No Client Secret Needed)"
            };
            self.draw_text(status_str, &self.tf_ui_left_sm, RectF { x: px + 16.0, y: py + 38.0, w: pw - 32.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.74));

            let mut sy = py + 62.0;

            // Client ID Input + Paste button
            self.draw_text("Spotify Client ID", &self.tf_ui_left_sm, RectF { x: px + 16.0, y: sy, w: 150.0, h: 16.0 }, rgba(1.0, 1.0, 1.0, 0.85));
            let r_dash = RectF { x: px + pw - 144.0, y: sy - 2.0, w: 128.0, h: 18.0 };
            self.draw_text("Open Dashboard ↗", &self.tf_ui_right_sm, r_dash, rgba(0.431, 0.906, 0.718, 0.92));
            state.hits.push(HitRegion { rect: r_dash, action: HitAction::OpenSpotifyDashboard });
            sy += 20.0;

            let paste_w = 56.0;
            let r_inp = RectF { x: px + 16.0, y: sy, w: pw - 32.0 - paste_w - 6.0, h: 28.0 };
            self.brush.SetColor(&rgba(0.02, 0.024, 0.04, 0.72));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_inp.x, top: r_inp.y, right: r_inp.x + r_inp.w, bottom: r_inp.y + r_inp.h }, radiusX: 8.0, radiusY: 8.0 },
                &self.brush,
            );
            self.brush.SetColor(&if state.spotify_input_focused {
                rgba(0.204, 0.827, 0.600, 0.85)
            } else {
                rgba(1.0, 1.0, 1.0, 0.18)
            });
            self.d2d_ctx.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_inp.x, top: r_inp.y, right: r_inp.x + r_inp.w, bottom: r_inp.y + r_inp.h }, radiusX: 8.0, radiusY: 8.0 },
                &self.brush,
                1.2,
                None,
            );
            let shown_id = if state.spotify_client_id_input.is_empty() {
                if state.spotify_input_focused { "|".to_string() } else { "Paste 32-char Client ID...".to_string() }
            } else if state.spotify_input_focused {
                format!("{}|", state.spotify_client_id_input)
            } else {
                state.spotify_client_id_input.clone()
            };
            let id_col = if state.spotify_client_id_input.is_empty() && !state.spotify_input_focused {
                rgba(1.0, 1.0, 1.0, 0.36)
            } else {
                rgba(1.0, 1.0, 1.0, 0.94)
            };
            self.draw_text(&shown_id, &self.tf_ui_left_sm, RectF { x: r_inp.x + 8.0, y: r_inp.y, w: r_inp.w - 16.0, h: r_inp.h }, id_col);
            state.hits.push(HitRegion { rect: r_inp, action: HitAction::FocusSpotifyClientId });

            let r_paste = RectF { x: r_inp.x + r_inp.w + 6.0, y: sy, w: paste_w, h: 28.0 };
            let hov_p = r_paste.contains(state.mouse_x, state.mouse_y);
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if hov_p { 0.20 } else { 0.12 }));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_paste.x, top: r_paste.y, right: r_paste.x + r_paste.w, bottom: r_paste.y + r_paste.h }, radiusX: 8.0, radiusY: 8.0 },
                &self.brush,
            );
            self.draw_text("Paste", &self.tf_ui_sm, r_paste, rgba(1.0, 1.0, 1.0, 0.92));
            state.hits.push(HitRegion { rect: r_paste, action: HitAction::PasteSpotifyClientId });
            sy += 34.0;

            // Redirect URI row + Copy button
            let r_uri_box = RectF { x: px + 16.0, y: sy, w: pw - 32.0, h: 26.0 };
            self.brush.SetColor(&rgba(0.0, 0.0, 0.0, 0.38));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_uri_box.x, top: r_uri_box.y, right: r_uri_box.x + r_uri_box.w, bottom: r_uri_box.y + r_uri_box.h }, radiusX: 8.0, radiusY: 8.0 },
                &self.brush,
            );
            self.draw_text(SPOTIFY_REDIRECT_URI, &self.tf_ui_left_sm, RectF { x: r_uri_box.x + 8.0, y: r_uri_box.y, w: r_uri_box.w - 64.0, h: 26.0 }, rgba(1.0, 1.0, 1.0, 0.80));
            let r_copy = RectF { x: r_uri_box.x + r_uri_box.w - 50.0, y: r_uri_box.y + 3.0, w: 46.0, h: 20.0 };
            self.brush.SetColor(&rgba(0.204, 0.827, 0.600, 0.22));
            self.d2d_ctx.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_copy.x, top: r_copy.y, right: r_copy.x + r_copy.w, bottom: r_copy.y + r_copy.h }, radiusX: 6.0, radiusY: 6.0 },
                &self.brush,
            );
            self.draw_text("Copy", &self.tf_ui_xs, r_copy, rgba(0.431, 0.906, 0.718, 0.96));
            state.hits.push(HitRegion { rect: r_copy, action: HitAction::CopySpotifyRedirectUri });
            sy += 34.0;

            // Primary OAuth Login / Disconnect row
            if sp.connected {
                let r_relog = RectF { x: px + 16.0, y: sy, w: (pw - 38.0) * 0.56, h: 30.0 };
                let hov1 = r_relog.contains(state.mouse_x, state.mouse_y);
                self.brush.SetColor(&rgba(0.114, 0.725, 0.329, if hov1 { 1.0 } else { 0.88 }));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_relog.x, top: r_relog.y, right: r_relog.x + r_relog.w, bottom: r_relog.y + r_relog.h }, radiusX: 10.0, radiusY: 10.0 },
                    &self.brush,
                );
                self.draw_text("Reconnect OAuth", &self.tf_ui_sm, r_relog, rgba(0.02, 0.04, 0.02, 1.0));
                state.hits.push(HitRegion { rect: r_relog, action: HitAction::SpotifyLogin });

                let r_disc = RectF { x: r_relog.x + r_relog.w + 6.0, y: sy, w: (pw - 38.0) * 0.44, h: 30.0 };
                let hov2 = r_disc.contains(state.mouse_x, state.mouse_y);
                self.brush.SetColor(&rgba(0.937, 0.267, 0.267, if hov2 { 0.32 } else { 0.18 }));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_disc.x, top: r_disc.y, right: r_disc.x + r_disc.w, bottom: r_disc.y + r_disc.h }, radiusX: 10.0, radiusY: 10.0 },
                    &self.brush,
                );
                self.draw_text("Disconnect", &self.tf_ui_sm, r_disc, rgba(0.996, 0.792, 0.792, 0.96));
                state.hits.push(HitRegion { rect: r_disc, action: HitAction::SpotifyDisconnect });
            } else {
                let r_login = RectF { x: px + 16.0, y: sy, w: pw - 32.0, h: 32.0 };
                let hov = r_login.contains(state.mouse_x, state.mouse_y);
                self.brush.SetColor(&rgba(0.114, 0.725, 0.329, if hov { 1.0 } else { 0.90 }));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_login.x, top: r_login.y, right: r_login.x + r_login.w, bottom: r_login.y + r_login.h }, radiusX: 10.0, radiusY: 10.0 },
                    &self.brush,
                );
                let lbl = if sp.oauth_pending { "Waiting for Browser Login..." } else { "Login with Spotify (Browser PKCE)" };
                self.draw_text(lbl, &self.tf_ui_sm, r_login, rgba(0.02, 0.04, 0.02, 1.0));
                state.hits.push(HitRegion { rect: r_login, action: HitAction::SpotifyLogin });
            }
            sy += 38.0;

            // Optional API Error Banner
            if !sp.api_error.is_empty() {
                let r_err = RectF { x: px + 16.0, y: sy, w: pw - 32.0, h: 32.0 };
                self.brush.SetColor(&rgba(0.961, 0.620, 0.043, 0.14));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r_err.x, top: r_err.y, right: r_err.x + r_err.w, bottom: r_err.y + r_err.h }, radiusX: 8.0, radiusY: 8.0 },
                    &self.brush,
                );
                self.draw_text(&sp.api_error, &self.tf_ui_left_sm, RectF { x: r_err.x + 8.0, y: r_err.y, w: r_err.w - 16.0, h: r_err.h }, rgba(0.992, 0.902, 0.541, 0.96));
                sy += 38.0;
            }

            // Connected Library (Playlists & Recent Tracks)
            if sp.connected {
                let tw = 88.0;
                let r_pl = RectF { x: px + 16.0, y: sy, w: tw, h: 24.0 };
                let r_rc = RectF { x: px + 16.0 + tw + 6.0, y: sy, w: tw, h: 24.0 };
                let r_rf = RectF { x: px + pw - 74.0, y: sy, w: 58.0, h: 24.0 };
                for (r, lbl, active, act) in [
                    (r_pl, "Playlists", !state.spotify_tab_recent, HitAction::SpotifyTabPlaylists),
                    (r_rc, "Recent", state.spotify_tab_recent, HitAction::SpotifyTabRecent),
                    (r_rf, "Refresh", false, HitAction::SpotifyRefreshLibrary),
                ] {
                    self.brush.SetColor(&if active {
                        rgba(0.204, 0.827, 0.600, 0.26)
                    } else {
                        rgba(1.0, 1.0, 1.0, 0.08)
                    });
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 8.0, radiusY: 8.0 },
                        &self.brush,
                    );
                    self.draw_text(lbl, &self.tf_ui_xs, r, if active { rgba(0.431, 0.906, 0.718, 0.98) } else { rgba(1.0, 1.0, 1.0, 0.80) });
                    state.hits.push(HitRegion { rect: r, action: act });
                }
                sy += 30.0;

                let max_rows = (((py + ph - 92.0) - sy) / 28.0).floor().max(1.0) as usize;
                if !state.spotify_tab_recent {
                    if sp.playlists.is_empty() {
                        let empty_msg = if sp.loading_library { "Loading Spotify playlists..." } else { "No playlists yet — click Refresh" };
                        self.draw_text(empty_msg, &self.tf_ui_left_sm, RectF { x: px + 18.0, y: sy + 6.0, w: pw - 36.0, h: 20.0 }, rgba(1.0, 1.0, 1.0, 0.48));
                    } else {
                        for (idx, pl) in sp.playlists.iter().take(max_rows).enumerate() {
                            let r = RectF { x: px + 16.0, y: sy + idx as f32 * 28.0, w: pw - 32.0, h: 25.0 };
                            let hov = r.contains(state.mouse_x, state.mouse_y);
                            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if hov { 0.14 } else { 0.05 }));
                            self.d2d_ctx.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 7.0, radiusY: 7.0 },
                                &self.brush,
                            );
                            self.draw_text(&pl.name, &self.tf_ui_left_sm, RectF { x: r.x + 10.0, y: r.y, w: r.w - 64.0, h: 25.0 }, rgba(1.0, 1.0, 1.0, 0.92));
                            self.draw_text(&format!("{} trk", pl.total), &self.tf_ui_right_sm, RectF { x: r.x + r.w - 58.0, y: r.y, w: 50.0, h: 25.0 }, rgba(0.431, 0.906, 0.718, 0.82));
                            state.hits.push(HitRegion { rect: r, action: HitAction::SpotifyPlayPlaylist(idx) });
                        }
                    }
                } else if sp.recent.is_empty() {
                    let empty_msg = if sp.loading_library { "Loading recent tracks..." } else { "No recent tracks — click Refresh" };
                    self.draw_text(empty_msg, &self.tf_ui_left_sm, RectF { x: px + 18.0, y: sy + 6.0, w: pw - 36.0, h: 20.0 }, rgba(1.0, 1.0, 1.0, 0.48));
                } else {
                    for (idx, trk) in sp.recent.iter().take(max_rows).enumerate() {
                        let r = RectF { x: px + 16.0, y: sy + idx as f32 * 28.0, w: pw - 32.0, h: 25.0 };
                        let hov = r.contains(state.mouse_x, state.mouse_y);
                        self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if hov { 0.14 } else { 0.05 }));
                        self.d2d_ctx.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 7.0, radiusY: 7.0 },
                            &self.brush,
                        );
                        let line = format!("{} — {}", trk.title, trk.artist);
                        self.draw_text(&line, &self.tf_ui_left_sm, RectF { x: r.x + 10.0, y: r.y, w: r.w - 20.0, h: 25.0 }, rgba(1.0, 1.0, 1.0, 0.90));
                        state.hits.push(HitRegion { rect: r, action: HitAction::SpotifyPlayRecent(idx) });
                    }
                }
            }

            // Bottom quick actions + Lyrics Timing Offset (pinned cleanly at bottom of panel)
            let bot_y = py + ph - 82.0;
            let hw = (pw - 38.0) * 0.5;
            for (i, (lbl, act)) in [
                ("Open Spotify App", HitAction::LaunchSpotifyApp),
                ("Spotify Web ↗", HitAction::OpenSpotifyWeb),
            ]
            .iter()
            .enumerate()
            {
                let r = RectF { x: px + 16.0 + i as f32 * (hw + 6.0), y: bot_y, w: hw, h: 26.0 };
                let hov = r.contains(state.mouse_x, state.mouse_y);
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, if hov { 0.16 } else { 0.09 }));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 8.0, radiusY: 8.0 },
                    &self.brush,
                );
                self.draw_text(lbl, &self.tf_ui_xs, r, rgba(1.0, 1.0, 1.0, 0.90));
                state.hits.push(HitRegion { rect: r, action: *act });
            }

            let off_y = bot_y + 32.0;
            let off_label = format!("Lyrics Offset ({:+.1}s)", media.lyric_offset);
            self.draw_text(&off_label, &self.tf_ui_left_sm, RectF { x: px + 16.0, y: off_y, w: 128.0, h: 24.0 }, rgba(1.0, 1.0, 1.0, 0.65));
            let bw = 58.0;
            for (i, (lbl, act)) in [
                ("-0.5s", HitAction::LyricOffsetLater),
                ("Reset", HitAction::LyricOffsetReset),
                ("+0.5s", HitAction::LyricOffsetEarlier),
            ]
            .iter()
            .enumerate()
            {
                let r = RectF { x: px + pw - 16.0 - (3 - i) as f32 * bw - (2 - i) as f32 * 5.0, y: off_y, w: bw, h: 24.0 };
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.10));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h }, radiusX: 8.0, radiusY: 8.0 },
                    &self.brush,
                );
                self.draw_text(lbl, &self.tf_ui_xs, r, rgba(1.0, 1.0, 1.0, 0.88));
                state.hits.push(HitRegion { rect: r, action: *act });
            }
        }

        unsafe fn draw_checkbox(&self, r: RectF, checked: bool) {
            let rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h },
                radiusX: 4.0,
                radiusY: 4.0,
            };
            if checked {
                self.brush.SetColor(&rgba(0.984, 0.749, 0.141, 0.98));
                self.d2d_ctx.FillRoundedRectangle(&rr, &self.brush);
                self.draw_icon_stroke(&self.icons.check, r.x + r.w * 0.5, r.y + r.h * 0.5, 12.0, rgba(0.04, 0.04, 0.06, 1.0), 2.2);
            } else {
                self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.92));
                self.d2d_ctx.FillRoundedRectangle(&rr, &self.brush);
            }
        }

        unsafe fn draw_signature(&self, w: f32, h: f32) {
            if let Some(bmp) = &self.sig_bmp {
                let sh = 36.0;
                let sw = (sh * self.sig_aspect).clamp(64.0, 132.0);
                self.d2d_ctx.DrawBitmap(
                    bmp,
                    Some(&D2D_RECT_F {
                        left: w - sw - 24.0,
                        top: h - 66.0 - sh,
                        right: w - 24.0,
                        bottom: h - 66.0,
                    }),
                    0.86,
                    D2D1_INTERPOLATION_MODE_LINEAR,
                    None,
                    None,
                );
            }
        }

        unsafe fn draw_quick_viz_bar(&self, state: &mut AppState, w: f32, h: f32, c0: [f32; 3]) {
            let items = VizId::QUICK_BAR;
            let item_w = 54.0;
            let next_w = 52.0;
            let bar_w = items.len() as f32 * item_w + 14.0 + next_w + 28.0;
            let bar = RectF { x: w - bar_w - 20.0, y: h - 54.0, w: bar_w, h: 34.0 };
            self.draw_smoked_glass(bar, 17.0, GlassTier::Thin, false, None);

            let mut x = bar.x + 8.0;
            for v in items {
                let r = RectF { x, y: bar.y + 4.0, w: item_w - 2.0, h: 26.0 };
                let active = state.viz == v;
                if active {
                    self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.96));
                    self.d2d_ctx.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: r.x, top: r.y, right: r.x + r.w, bottom: r.y + r.h },
                            radiusX: 13.0,
                            radiusY: 13.0,
                        },
                        &self.brush,
                    );
                }
                self.draw_text(
                    v.short_name(),
                    &self.tf_ui_sm,
                    r,
                    if active { rgba(0.02, 0.024, 0.039, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.72) },
                );
                state.hits.push(HitRegion { rect: r, action: HitAction::SelectViz(v) });
                x += item_w;
            }

            // 1x14px divider
            self.brush.SetColor(&rgba(1.0, 1.0, 1.0, 0.16));
            self.d2d_ctx.DrawLine(
                D2D_POINT_2F { x: x + 5.0, y: bar.y + 10.0 },
                D2D_POINT_2F { x: x + 5.0, y: bar.y + 24.0 },
                &self.brush,
                1.0,
                None,
            );
            x += 12.0;

            let r_obj = RectF { x, y: bar.y + 4.0, w: next_w + 10.0, h: 26.0 };
            let obj_active = state.music_object != MusicObject::None;
            if obj_active {
                self.brush.SetColor(&rgba(c0[0], c0[1], c0[2], 0.96));
                self.d2d_ctx.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F { left: r_obj.x, top: r_obj.y, right: r_obj.x + r_obj.w, bottom: r_obj.y + r_obj.h },
                        radiusX: 13.0,
                        radiusY: 13.0,
                    },
                    &self.brush,
                );
            }
            let obj_label = if obj_active { state.music_object.name() } else { "Objects" };
            self.draw_text(
                obj_label,
                &self.tf_ui_sm,
                r_obj,
                if obj_active { rgba(0.02, 0.024, 0.039, 1.0) } else { rgba(1.0, 1.0, 1.0, 0.78) },
            );
            state.hits.push(HitRegion { rect: r_obj, action: HitAction::CycleObject });
        }
    }
}

#[cfg(windows)]
pub use win_impl::NativeRenderer;
