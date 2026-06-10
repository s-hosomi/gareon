//! 世界システム:昼夜サイクル・天候・霧・光源・稲妻トリガ
//! TS版 okitsunami/src/game/world.ts の移植。
//!
//! 実装エージェントへ:
//! - `update_world` を TS版 updateWorld と同一ロジックで実装する(夜は時間2.5倍速も含む)
//! - PALETTE/STORM の色は hex() でリニアVec3へ変換して保持
//! - DirectionalLight(SunLightマーカー)の位置(船基準+activeDir*300)・色・照度、
//!   AmbientLightリソース、カメラの DistanceFog を毎フレーム更新
//! - 照度: Bevyの DirectionalLight.illuminance は lux。
//!   昼の基準を lux = light_int * 32000.0 程度とし、夜・嵐で下げる(統合時に調整あり)
//! - 稲妻トリガは lightning::strike_lightning() を呼ぶ代わりに `world.strike_requested = true`
//!   を立てる(lightning.rs 側のシステムが消費)
//! - 雷鳴キューは thunder_queue を減算し、時間が来たら SoundEvent::Thunder を送る
//! - sky uniforms への転送は sky.rs の sync_sky_uniforms が WorldState を読む(ここでは不要)
//! - ocean uniforms への転送も ocean.rs 側(ここでは不要)
#![allow(dead_code)]

use crate::core::{BoatLamp, LanternLight, PlayerShip, SoundEvent, SunLight};
use crate::util::*;
use crate::wind::Wind;
use bevy::pbr::DistanceFog;
use bevy::prelude::*;

/// sRGB 16進 → リニアVec3
pub fn hex(h: u32) -> Vec3 {
    let s = Vec3::new(
        ((h >> 16) & 0xff) as f32 / 255.0,
        ((h >> 8) & 0xff) as f32 / 255.0,
        (h & 0xff) as f32 / 255.0,
    );
    // sRGB→linear(2.2近似で十分。TS版もシェーダーでpow2.2を使用)
    Vec3::new(s.x.powf(2.2), s.y.powf(2.2), s.z.powf(2.2))
}

#[derive(Clone, Copy, Default)]
pub struct WorldColors {
    pub horizon: Vec3,
    pub mid: Vec3,
    pub zenith: Vec3,
    pub sun: Vec3,
    pub glow: Vec3,
    pub fog: Vec3,
    pub amb: Vec3,
    pub cloud_lit: Vec3,
    pub cloud_shadow: Vec3,
}

#[derive(Resource)]
pub struct WorldState {
    /// 時刻(h)。開始は13:30(PC版仕様)
    pub time_h: f32,
    /// 1日=1800秒(PC版仕様)。夜は2.5倍速で経過
    pub day_sec: f32,
    pub storminess: f32,
    pub target_storm: f32,
    pub storm_timer: f32,
    pub rain_amt: f32,
    pub flash: f32,
    pub night: f32,
    pub bolt_life: f32,
    /// (残り秒, 音量)
    pub thunder_queue: Vec<(f32, f32)>,
    /// 稲妻発生要求(lightning.rsが消費してfalseに戻す)
    pub strike_requested: bool,
    pub colors: WorldColors,
    pub sun_dir: Vec3,
    pub moon_dir: Vec3,
    /// 太陽⇄月をブレンドした実効光源方向
    pub active_dir: Vec3,
    pub active_col: Vec3,
    /// 海シェーダー用の光源色(active_col * lerp(0.5,1.0,wt))
    pub ocean_sun_col: Vec3,
    pub pal_sun_int: f32,
    pub pal_amb_int: f32,
    pub pal_star: f32,
    pub cloud_cover: f32,
    pub fog_near: f32,
    pub fog_far: f32,
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            time_h: 13.5,
            day_sec: 1800.0,
            storminess: 0.12,
            target_storm: 0.12,
            storm_timer: 150.0,
            rain_amt: 0.0,
            flash: 0.0,
            night: 0.0,
            bolt_life: 0.0,
            thunder_queue: Vec::new(),
            strike_requested: false,
            colors: WorldColors::default(),
            sun_dir: Vec3::new(-0.6, 0.32, -0.35).normalize(),
            moon_dir: Vec3::new(0.6, 0.4, 0.35).normalize(),
            active_dir: Vec3::new(-0.6, 0.32, -0.35).normalize(),
            active_col: Vec3::ONE,
            ocean_sun_col: Vec3::ONE,
            pal_sun_int: 1.25,
            pal_amb_int: 0.75,
            pal_star: 0.0,
            cloud_cover: 0.3,
            fog_near: 90.0,
            fog_far: 460.0,
        }
    }
}

pub fn weather_name(world: &WorldState) -> &'static str {
    let s = world.storminess;
    if s < 0.20 {
        "快晴"
    } else if s < 0.45 {
        "晴れ"
    } else if s < 0.62 {
        "曇り"
    } else if s < 0.80 {
        "スコール"
    } else {
        "嵐"
    }
}

/// 起動時:主光源(太陽/月兼用 DirectionalLight + SunLight マーカー)と
/// AmbientLight リソースを設定する。影有効(CascadeShadowConfig調整)。
pub fn spawn_world_lighting(mut _commands: Commands) {
    todo!("TS版 game.ts buildLights() 相当。DirectionalLight(shadows_enabled:true, illuminance≈32000)+SunLightマーカーをspawnし、AmbientLightリソースをinsert_resourceする")
}

/// 毎フレーム:時刻・天候・パレット・光源・霧・稲妻トリガ・雷鳴キュー
/// TS版 updateWorld(dt,t) を忠実に移植する。
#[allow(clippy::too_many_arguments)]
pub fn update_world(
    _time: Res<Time>,
    mut _world: ResMut<WorldState>,
    mut _wind: ResMut<Wind>,
    _ship: Res<PlayerShip>,
    mut _sun: Query<(&mut Transform, &mut DirectionalLight), With<SunLight>>,
    mut _ambient: ResMut<AmbientLight>,
    mut _fog: Query<&mut DistanceFog>,
    mut _lamps: Query<&BoatLamp>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
    mut _lantern: Query<&mut PointLight, With<LanternLight>>,
    mut _sounds: EventWriter<SoundEvent>,
) {
    todo!("TS版 world.ts updateWorld の移植。BoatLampのemissive更新・ランタンintensity(lampGlow*物理単位換算)も含む")
}
