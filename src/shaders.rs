/// Embedded HLSL SM 5.0 shaders for Cymatix v4.1.0 Pure Native Engine:
/// 1. FULLSCREEN_VS — clockwise full-screen triangle (fixes D3D11 back-face culling)
/// 2. BACKDROP_PS   — smoked obsidian aurora + album mood bloom + vignette + IGN dither
/// 3. LUMN_PS       — video-calibrated Hollow-Frame SDF edge lighting with manual color & 4 modes

pub const FULLSCREEN_VS: &str = r#"
struct VSOut {
    float4 pos : SV_Position;
    float2 uv  : TEXCOORD0;
};

VSOut main(uint vid : SV_VertexID) {
    VSOut o;
    float2 uv = float2((vid << 1) & 2, vid & 2);
    o.uv  = uv;
    // Clockwise in D3D11 clip space: (-1,+1) -> (+3,+1) -> (-1,-3)
    o.pos = float4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    return o;
}
"#;

pub const BACKDROP_PS: &str = r#"
cbuffer BackdropCB : register(b0) {
    float2 uRes;
    float  uTime;
    float  uBass;
    float4 uCol0; // primary accent RGB + energy
    float4 uCol1; // secondary accent RGB + cinema_mode (0 or 1)
    float4 uCol2; // tertiary accent RGB + album_sync
    float4 uMisc; // x=cinema_bleed, y=0, z=0, w=0
};

struct VSOut {
    float4 pos : SV_Position;
    float2 uv  : TEXCOORD0;
};

float ign(float2 p) {
    return frac(52.9829189 * frac(dot(p, float2(0.06711056, 0.00583715))));
}

float4 main(VSOut i) : SV_Target {
    float2 uv = i.uv;
    float aspect = uRes.x / max(uRes.y, 1.0);
    float2 p = (uv - 0.5) * float2(aspect, 1.0);

    // Smoked obsidian base (#08090d) matching v3.2.0
    float3 base = float3(0.0314, 0.0353, 0.0510);

    // Soft orbiting ambient mood blooms
    float t = uTime * 0.24;
    float2 c0p = float2(cos(t * 0.8) * 0.42, sin(t * 0.6) * 0.28);
    float2 c1p = float2(-cos(t * 0.65) * 0.46, -sin(t * 0.75) * 0.30);
    float2 c2p = float2(sin(t * 0.5) * 0.24, cos(t * 0.9) * 0.36);

    float b0 = exp(-dot(p - c0p, p - c0p) * 2.2);
    float b1 = exp(-dot(p - c1p, p - c1p) * 2.5);
    float b2 = exp(-dot(p - c2p, p - c2p) * 3.0);

    float cinema = uCol1.w;
    float boost = lerp(0.24 + uBass * 0.16, 0.14 + uBass * 0.08, cinema);
    float3 col = base
        + uCol0.rgb * (b0 * boost)
        + uCol1.rgb * (b1 * boost * 0.78)
        + uCol2.rgb * (b2 * boost * 0.55);

    // Subtle radial vignette (centered at 50% 42% in Cinema Mode, 50% 50% in Normal Mode)
    float2 vigCenter = lerp(float2(0.5, 0.5), float2(0.5, 0.42), cinema);
    float2 vp = (uv - vigCenter) * float2(aspect, 1.0);
    float vig = 1.0 - smoothstep(0.32, 1.18, length(vp)) * lerp(0.58, 0.72, cinema);
    col *= vig;

    // 1-LSB Interleaved Gradient Noise dither (zero banding on 8-bit displays)
    col += (ign(i.pos.xy) - 0.5) / 255.0;
    return float4(saturate(col), 1.0);
}
"#;

pub const LUMN_PS: &str = r#"
cbuffer LumnCB : register(b0) {
    float2 uRes;
    float  uTime;
    float  uPhase;
    float4 uParams;   // x=thickness, y=spread, z=brightness, w=enabled
    float4 uAudio;    // x=bass, y=beatEnv, z=audioPulse, w=mode (0=Yellow,1=Pulse,2=Rgb,3=Hybrid)
    float4 uFlags;    // x=albumSync, y=useManualTint, z=0, w=0
    float4 uCol0;     // album primary or manual color
    float4 uCol1;     // album secondary
};

struct VSOut {
    float4 pos : SV_Position;
    float2 uv  : TEXCOORD0;
};

static const float TAU = 6.28318530718;

float sdRoundedBox(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

// Video-calibrated blackbody amber ramp:
// #3B0E0A -> #8F321E -> #C96E32 -> #E8AD5A -> #F4E4B8 -> #FFF8E6
float3 blackbodyAmber(float x) {
    float3 c0 = float3(0.231, 0.055, 0.039);
    float3 c1 = float3(0.561, 0.196, 0.118);
    float3 c2 = float3(0.788, 0.431, 0.196);
    float3 c3 = float3(0.910, 0.678, 0.353);
    float3 c4 = float3(0.957, 0.894, 0.722);
    float3 c5 = float3(1.000, 0.973, 0.902);
    float t = saturate(x) * 5.0;
    if (t < 1.0) return lerp(c0, c1, t);
    if (t < 2.0) return lerp(c1, c2, t - 1.0);
    if (t < 3.0) return lerp(c2, c3, t - 2.0);
    if (t < 4.0) return lerp(c3, c4, t - 3.0);
    return lerp(c4, c5, t - 4.0);
}

// Custom/manual tint ramp preserving hot-core white bloom
float3 tintedRamp(float x, float3 tint) {
    float t = saturate(x);
    float3 deep = tint * 0.28;
    float3 mid  = tint;
    float3 hot  = lerp(tint, float3(1.0, 0.98, 0.94), 0.78);
    return (t < 0.55) ? lerp(deep, mid, t / 0.55) : lerp(mid, hot, (t - 0.55) / 0.45);
}

float3 hsv2rgb(float3 c) {
    float4 K = float4(1.0, 2.0 / 3.0, 1.0 / 3.0, 3.0);
    float3 p = abs(frac(c.xxx + K.xyz) * 6.0 - K.www);
    return c.z * lerp(K.xxx, saturate(p - K.xxx), c.y);
}

float ign(float2 p) {
    return frac(52.9829189 * frac(dot(p, float2(0.06711056, 0.00583715))));
}

float4 main(VSOut i) : SV_Target {
    if (uParams.w < 0.5) discard;

    float2 res = max(uRes, float2(1.0, 1.0));
    float2 halfRes = res * 0.5;
    float2 p = i.pos.xy - halfRes;

    // Inward distance d from the rounded screen perimeter (d = 0 at edge, > 0 inward)
    float cornerR = min(min(res.x, res.y) * 0.045, 36.0);
    float sd = sdRoundedBox(p, halfRes, cornerR);
    float d = max(0.0, -sd);

    float rimPx = max(6.0, uParams.x);
    float bloomPx = max(24.0, uParams.y * 1.15);

    // Early discard for hollow interior
    if (d > bloomPx * 4.5) discard;

    // Two-term video-calibrated optical falloff (tight Gaussian rim + exponential bloom)
    float falloff = 0.55 * exp(-(d * d) / (rimPx * rimPx))
                  + 0.45 * exp(-d / bloomPx);

    // Polar angle around perimeter
    float theta = atan2(p.y, p.x);

    // Mode selection: 0=Yellow Chase, 1=Beat Pulse, 2=RGB Chase, 3=Beat+RGB
    int mode = (int)(uAudio.w + 0.5);
    float beatBoost = (uAudio.z > 0.5) ? (uAudio.y * 0.55 + uAudio.x * 0.25) : 0.0;

    // Single continuous 161-deg FWHM CCW chase lobe
    float lobe = 0.14 + 0.86 * pow(0.5 + 0.5 * cos(theta - uPhase), 1.6);

    float angular = 1.0;
    if (mode == 0) {
        angular = lobe;
    } else if (mode == 1) {
        float breathe = 0.72 + 0.28 * sin(uTime * 2.2);
        angular = lerp(breathe, 1.0, saturate(beatBoost * 1.2));
    } else if (mode == 2) {
        angular = 0.35 + 0.65 * lobe;
    } else {
        angular = lerp(0.55 + 0.45 * lobe, 1.0, saturate(beatBoost));
    }

    float intensity = falloff * angular * (uParams.z * (0.95 + beatBoost * 0.75));
    float rampX = saturate(intensity * 1.15);

    float3 col;
    if (mode == 2 || mode == 3) {
        float hue = frac((theta / TAU) - uPhase / TAU + uTime * 0.05);
        float3 rgb = hsv2rgb(float3(hue, 0.88, 1.0));
        col = lerp(rgb * 0.55, lerp(rgb, float3(1.0, 0.98, 0.95), 0.55), rampX);
    } else if (uFlags.x > 0.5) {
        float3 alb = lerp(uCol0.rgb, uCol1.rgb, 0.5 + 0.5 * sin(theta - uPhase));
        col = tintedRamp(rampX, alb);
    } else if (uFlags.y > 0.5) {
        col = tintedRamp(rampX, uCol0.rgb);
    } else {
        col = blackbodyAmber(rampX);
    }

    // Add 1-LSB IGN dither to keep dark obsidian gradients velvety smooth
    float alpha = saturate(intensity);
    col = saturate(col + (ign(i.pos.xy) - 0.5) / 255.0);
    return float4(col, alpha);
}
"#;
