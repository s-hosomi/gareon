//! 共通ユーティリティ(TS版 util.ts に対応)
#![allow(dead_code)]

pub const DEG: f32 = std::f32::consts::PI / 180.0;

pub fn clamp(v: f32, a: f32, b: f32) -> f32 {
    v.max(a).min(b)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// smoothstep(TS版 sstep)
pub fn sstep(a: f32, b: f32, x: f32) -> f32 {
    let x = clamp((x - a) / (b - a), 0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 角度を -π..π に正規化
pub fn wrap_pi(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}

/// TS版で頻出の `lerp(cur, target, 1-exp(-dt*k))` — フレームレート非依存の追従
pub fn approach(cur: f32, target: f32, k: f32, dt: f32) -> f32 {
    lerp(cur, target, 1.0 - (-dt * k).exp())
}
