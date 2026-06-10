//! 波スペクトラム — CPU(浮力・着弾)とGPU(海面WGSL)の単一ソース
//! 高調波・チョップ係数もここだけで定義し、WGSLチャンクを文字列生成する。
//! TS版 waves.ts に対応。
#![allow(dead_code)]

use crate::util::{clamp, lerp, DEG};
use crate::wind::Wind;
use bevy::prelude::*;

pub struct WaveDef {
    pub dir: f32,
    pub len: f32,
    pub amp: f32,
    pub speed_mul: f32,
}

pub const WAVE_DEFS: [WaveDef; 8] = [
    WaveDef { dir: 8.0 * DEG, len: 85.0, amp: 0.34, speed_mul: 1.0 }, // 長いうねり
    WaveDef { dir: 0.0 * DEG, len: 52.0, amp: 0.50, speed_mul: 1.0 },
    WaveDef { dir: 16.0 * DEG, len: 34.0, amp: 0.36, speed_mul: 1.0 },
    WaveDef { dir: -24.0 * DEG, len: 21.0, amp: 0.22, speed_mul: 1.05 },
    WaveDef { dir: 33.0 * DEG, len: 13.0, amp: 0.12, speed_mul: 1.1 },
    WaveDef { dir: -44.0 * DEG, len: 8.0, amp: 0.07, speed_mul: 1.15 },
    WaveDef { dir: 57.0 * DEG, len: 5.0, amp: 0.04, speed_mul: 1.25 }, // 風浪
    WaveDef { dir: -66.0 * DEG, len: 3.2, amp: 0.024, speed_mul: 1.35 },
];

pub const NW: usize = WAVE_DEFS.len();
pub const GRAV: f32 = 9.81;

/// 山が鋭く谷が広い波形を作る高調波(CPU/GPU共有)
pub const HARM_A2: f32 = 0.18;
pub const HARM_P2: f32 = 1.2;
pub const HARM_A3: f32 = 0.07;
pub const HARM_P3: f32 = 2.1;
/// ゲルストナー水平変位(チョップ)の係数
pub const CHOP: f32 = 0.52;

#[derive(Clone, Copy)]
pub struct WaveComp {
    pub dir_x: f32,
    pub dir_z: f32,
    pub k: f32,
    pub omega: f32,
    pub amp: f32,
    pub base_amp: f32,
    pub base_dir: f32,
    pub cur_dir: f32,
}

#[derive(Resource)]
pub struct WaveState(pub [WaveComp; NW]);

impl Default for WaveState {
    fn default() -> Self {
        let comps = std::array::from_fn(|i| {
            let w = &WAVE_DEFS[i];
            WaveComp {
                dir_x: w.dir.sin(),
                dir_z: w.dir.cos(),
                k: 2.0 * std::f32::consts::PI / w.len,
                omega: (GRAV * 2.0 * std::f32::consts::PI / w.len).sqrt() * w.speed_mul,
                amp: w.amp,
                base_amp: w.amp,
                base_dir: w.dir,
                cur_dir: w.dir,
            }
        });
        WaveState(comps)
    }
}

/// 風で波の振幅と向きが育つ(毎フレーム)
pub fn update_waves(time: Res<Time>, wind: Res<Wind>, mut waves: ResMut<WaveState>) {
    let dt = time.delta_secs().min(0.05);
    let wind_factor = clamp(wind.speed / 7.0, 0.35, 3.1); // 風速→波高(嵐は3倍超)
    for w in waves.0.iter_mut() {
        let target_amp = w.base_amp * wind_factor;
        w.amp = lerp(w.amp, target_amp, 1.0 - (-dt * 0.15).exp()); // 海はゆっくり育つ
        let target_dir = w.base_dir * 0.45 + wind.dir * 0.55; // 風向へ寄る
        w.cur_dir = lerp(w.cur_dir, target_dir, 1.0 - (-dt * 0.05).exp());
        w.dir_x = w.cur_dir.sin();
        w.dir_z = w.cur_dir.cos();
    }
}

/// CPU側 波高サンプリング(浮力・着弾用) — WGSLのwave_h()と同一式
pub fn sea_height(waves: &WaveState, x: f32, z: f32, t: f32) -> f32 {
    let mut h = 0.0;
    for w in waves.0.iter() {
        let f = w.k * (w.dir_x * x + w.dir_z * z) - w.omega * t;
        h += w.amp * (f.sin() + HARM_A2 * (2.0 * f + HARM_P2).sin() + HARM_A3 * (3.0 * f + HARM_P3).sin());
    }
    h
}

/// GPU側 波高関数のWGSLチャンク。定数はすべて上のRust定義から埋め込まれる。
/// OceanUniforms の dirs/k_omega 配列(各vec4)を引数で受ける前提:
///   dirs[i]  = vec4(dir_x, dir_z, amp, 0)
///   k_omega[i] = vec4(k, omega, 0, 0)
pub fn wave_wgsl() -> String {
    format!(
        r#"
const NW: i32 = {nw};
const HARM_A2: f32 = {a2:.6};
const HARM_P2: f32 = {p2:.6};
const HARM_A3: f32 = {a3:.6};
const HARM_P3: f32 = {p3:.6};
const CHOP: f32 = {chop:.6};

fn wave_h(dirs: array<vec4<f32>, {nw}>, k_omega: array<vec4<f32>, {nw}>, p: vec2<f32>, tt: f32) -> f32 {{
    var h = 0.0;
    for (var i = 0; i < NW; i++) {{
        let f = k_omega[i].x * (dirs[i].x * p.x + dirs[i].y * p.y) - k_omega[i].y * tt;
        // 山が鋭く谷が広い実海面の波形(高調波を重ねる)
        h += dirs[i].z * (sin(f) + HARM_A2 * sin(2.0 * f + HARM_P2) + HARM_A3 * sin(3.0 * f + HARM_P3));
    }}
    return h;
}}

fn wave_chop(dirs: array<vec4<f32>, {nw}>, k_omega: array<vec4<f32>, {nw}>, p: vec2<f32>, tt: f32) -> vec2<f32> {{
    var disp = vec2(0.0);
    for (var i = 0; i < NW; i++) {{
        let f = k_omega[i].x * (dirs[i].x * p.x + dirs[i].y * p.y) - k_omega[i].y * tt;
        disp += vec2(dirs[i].x, dirs[i].y) * dirs[i].z * CHOP * cos(f);
    }}
    return disp;
}}
"#,
        nw = NW,
        a2 = HARM_A2,
        p2 = HARM_P2,
        a3 = HARM_A3,
        p3 = HARM_P3,
        chop = CHOP,
    )
}
