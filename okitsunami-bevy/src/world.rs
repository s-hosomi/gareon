//! 世界システム:昼夜サイクル・天候・霧・光源・稲妻トリガ
//! TS版 okitsunami/src/game/world.ts の移植。
//!
//! - PC版仕様: 開始13:30・1日=1800秒・夜は night 値に応じ時間が最大2.5倍速
//! - 稲妻の発生は `strike_requested` を立てるだけ(lightning.rs 側のシステムが消費)。
//!   bolt_life の減衰・ボルトの表示制御も lightning.rs 側で行う
//! - sky/ocean uniforms への転送は sky.rs / ocean.rs 側(WorldState を読む)
#![allow(dead_code)]

use crate::core::{BoatLamp, LanternLight, PlayerShip, SoundEvent, SunLight};
use crate::util::*;
use crate::wind::Wind;
use bevy::pbr::{CascadeShadowConfigBuilder, DistanceFog, FogFalloff};
use bevy::prelude::*;
use std::f32::consts::PI;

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

/* ========== 時間帯パレット(太陽高度ごとの空・霧・光の色) ========== */

struct PalEntry {
    e: f32,
    horizon: u32,
    mid: u32,
    zenith: u32,
    sun: u32,
    glow: u32,
    fog: u32,
    sun_int: f32,
    amb_int: f32,
    amb: u32,
    night: f32,
    star: f32,
}

#[rustfmt::skip]
const PALETTE: [PalEntry; 6] = [
    PalEntry { e: -0.50, horizon: 0x0a1426, mid: 0x081020, zenith: 0x04070f, sun: 0xc7d4ee, glow: 0x8aa0c8, fog: 0x0a1320, sun_int: 0.30, amb_int: 0.30, amb: 0x36476a, night: 1.00, star: 1.00 },
    PalEntry { e: -0.18, horizon: 0x1c1c34, mid: 0x10142a, zenith: 0x070a16, sun: 0xc7d4ee, glow: 0x8aa0c8, fog: 0x121a2c, sun_int: 0.30, amb_int: 0.32, amb: 0x3c4a70, night: 0.92, star: 0.85 },
    PalEntry { e: -0.02, horizon: 0xe07a3e, mid: 0x6a5577, zenith: 0x232f55, sun: 0xffc78a, glow: 0xff9a55, fog: 0xb08a78, sun_int: 0.70, amb_int: 0.50, amb: 0x6a6a88, night: 0.35, star: 0.15 },
    PalEntry { e:  0.14, horizon: 0xeed4b0, mid: 0x99c2d4, zenith: 0x3e6b96, sun: 0xfff0d8, glow: 0xffd9a0, fog: 0x9fc4cf, sun_int: 1.25, amb_int: 0.75, amb: 0x6e8fa0, night: 0.00, star: 0.00 },
    PalEntry { e:  0.55, horizon: 0xcfe3ee, mid: 0x8fc0dd, zenith: 0x2f74b4, sun: 0xfff8ec, glow: 0xfff2cf, fog: 0xb9d6e0, sun_int: 1.35, amb_int: 0.80, amb: 0x86a8ba, night: 0.00, star: 0.00 },
    PalEntry { e:  0.95, horizon: 0xd8e8f0, mid: 0x8cc2e2, zenith: 0x2a6fb2, sun: 0xffffff, glow: 0xfff6da, fog: 0xc2dae4, sun_int: 1.40, amb_int: 0.85, amb: 0x8fb0c2, night: 0.00, star: 0.00 },
];

/* 嵐の灰色パレット */
const STORM_HORIZON: u32 = 0x5b636b;
const STORM_MID: u32 = 0x434b53;
const STORM_ZENITH: u32 = 0x2b3138;
const STORM_FOG: u32 = 0x596169;
const STORM_AMB: u32 = 0x55606a;
const STORM_CLOUD_LIT: u32 = 0x8a8f96;
const STORM_CLOUD_SHADOW: u32 = 0x2c3137;

/// 太陽高度 e からパレットを補間して colors / pal_* に書き込む
fn sample_palette(world: &mut WorldState, e: f32) {
    let mut a = &PALETTE[0];
    let mut b = &PALETTE[PALETTE.len() - 1];
    for i in 0..PALETTE.len() - 1 {
        if e >= PALETTE[i].e && e <= PALETTE[i + 1].e {
            a = &PALETTE[i];
            b = &PALETTE[i + 1];
            break;
        }
    }
    let t = clamp((e - a.e) / (b.e - a.e + 1e-6), 0.0, 1.0);
    let c = &mut world.colors;
    c.horizon = hex(a.horizon).lerp(hex(b.horizon), t);
    c.mid = hex(a.mid).lerp(hex(b.mid), t);
    c.zenith = hex(a.zenith).lerp(hex(b.zenith), t);
    c.sun = hex(a.sun).lerp(hex(b.sun), t);
    c.glow = hex(a.glow).lerp(hex(b.glow), t);
    c.fog = hex(a.fog).lerp(hex(b.fog), t);
    c.amb = hex(a.amb).lerp(hex(b.amb), t);
    world.pal_sun_int = lerp(a.sun_int, b.sun_int, t);
    world.pal_amb_int = lerp(a.amb_int, b.amb_int, t);
    world.night = lerp(a.night, b.night, t);
    world.pal_star = lerp(a.star, b.star, t);
}

/// リニアVec3 → Bevy Color
fn vcol(v: Vec3) -> Color {
    Color::linear_rgb(v.x, v.y, v.z)
}

/// 起動時:主光源(太陽/月兼用 DirectionalLight + SunLight マーカー)と
/// AmbientLight リソースを設定する。TS版 game.ts buildLights() 相当。
pub fn spawn_world_lighting(mut commands: Commands) {
    // 太陽光(初期値は昼下がりのパレット。毎フレーム update_world が上書きする)
    let sun_col = hex(0xfff0d8);
    commands.spawn((
        DirectionalLight {
            color: vcol(sun_col),
            // 昼晴天で light_int(≈1.25)×32000 ≈ 40000lux 程度になる(毎フレーム更新)
            illuminance: 1.25 * 32000.0,
            shadows_enabled: true,
            ..default()
        },
        // TS版 shadow.camera は船の周囲±45 → 最遠約90mの1〜2カスケードで近似
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            minimum_distance: 0.5,
            first_cascade_far_bound: 28.0,
            maximum_distance: 90.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-180.0, 96.0, -105.0).looking_at(Vec3::ZERO, Vec3::Y),
        SunLight,
    ));
    // 環境光(TS版 AmbientLight 0x6e8fa0×1.2。毎フレーム update_world が上書きする)
    commands.insert_resource(AmbientLight {
        color: vcol(hex(0x6e8fa0) * 1.2),
        brightness: 32000.0 / (2.4 * PI),
        affects_lightmapped_meshes: true,
    });
}

/// 毎フレーム:時刻・天候・パレット・光源・霧・稲妻トリガ・雷鳴キュー
/// TS版 updateWorld(dt,t) を忠実に移植する。
#[allow(clippy::too_many_arguments)]
pub fn update_world(
    time: Res<Time>,
    mut world: ResMut<WorldState>,
    mut wind: ResMut<Wind>,
    ship: Res<PlayerShip>,
    mut sun: Query<(&mut Transform, &mut DirectionalLight), With<SunLight>>,
    mut ambient: ResMut<AmbientLight>,
    mut fog: Query<&mut DistanceFog>,
    lamps: Query<&BoatLamp>,
    new_lamps: Query<(), Added<BoatLamp>>,
    mut prev_emissive: Local<Option<f32>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lantern: Query<&mut PointLight, With<LanternLight>>,
    mut sounds: EventWriter<SoundEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();

    // --- 時間(夜は速く流れて朝が早く来る) ---
    let time_scale = 1.0 + world.night * 1.5;
    world.time_h = (world.time_h + dt * 24.0 * time_scale / world.day_sec) % 24.0;
    let day_frac = (world.time_h - 6.0) / 12.0;
    let sy = (day_frac * PI).sin() * 0.92; // 太陽高度
    let az = world.time_h / 24.0 * PI * 2.0 - PI * 0.5;
    let h_c = (1.0 - sy * sy).max(0.001).sqrt();
    world.sun_dir = Vec3::new(az.cos() * h_c, sy, az.sin() * h_c);
    let my = clamp(0.28 + 0.4 * -sy, 0.18, 0.75); // 月は太陽の反対側
    let mh_c = (1.0 - my * my).sqrt();
    world.moon_dir = Vec3::new(
        (az + PI * 0.92).cos() * mh_c,
        my,
        (az + PI * 0.92).sin() * mh_c,
    );

    // --- 天候の推移 ---
    world.storm_timer -= dt;
    if world.storm_timer <= 0.0 {
        world.storm_timer = 100.0 + rand::random::<f32>() * 130.0;
        let r = rand::random::<f32>();
        world.target_storm = if r < 0.45 {
            rand::random::<f32>() * 0.25
        } else if r < 0.75 {
            0.3 + rand::random::<f32>() * 0.3
        } else {
            0.72 + rand::random::<f32>() * 0.28
        };
    }
    world.storminess = lerp(
        world.storminess,
        world.target_storm,
        1.0 - (-dt * 0.018).exp(),
    );
    let storm = world.storminess;
    wind.base_speed = 4.5 + storm.powf(1.25) * 14.5; // 嵐は18m/s超
    world.rain_amt = sstep(0.52, 0.85, storm);

    // --- パレット(時間帯)+嵐の灰色を混ぜる ---
    sample_palette(&mut world, sy);
    let night = world.night;
    let s_blend = storm * (0.85 - night * 0.45);
    let c = &mut world.colors;
    c.horizon = c.horizon.lerp(hex(STORM_HORIZON), s_blend);
    c.mid = c.mid.lerp(hex(STORM_MID), s_blend);
    c.zenith = c.zenith.lerp(hex(STORM_ZENITH), s_blend);
    c.fog = c.fog.lerp(hex(STORM_FOG), s_blend);
    c.amb = c.amb.lerp(hex(STORM_AMB), s_blend);
    c.cloud_lit = hex(0xfff0dc)
        .lerp(hex(STORM_CLOUD_LIT), storm * 0.9)
        .lerp(hex(0x3a4660), night * 0.85);
    c.cloud_shadow = hex(0x8b9098)
        .lerp(hex(STORM_CLOUD_SHADOW), storm * 0.9)
        .lerp(hex(0x10141f), night * 0.85);
    // 雲量(sky.rs の sync_sky_uniforms が読む)
    world.cloud_cover = clamp(0.28 + storm * 0.72, 0.0, 1.0);

    // --- 昼夜で光源を切り替え(太陽⇄月) ---
    let wt = sstep(-0.1, 0.0, sy);
    world.active_dir = world.moon_dir.lerp(world.sun_dir, wt).normalize();
    world.active_col = hex(0xb9c8ea).lerp(world.colors.sun, wt);
    world.ocean_sun_col = world.active_col * lerp(0.5, 1.0, wt);
    let light_int = lerp(0.34, world.pal_sun_int, wt) * (1.0 - storm * 0.55);

    if let Ok((mut tf, mut dl)) = sun.single_mut() {
        let boat = Vec3::new(ship.x, ship.y, ship.z);
        tf.translation = boat + world.active_dir * 300.0;
        tf.look_at(boat, Vec3::Y);
        dl.color = vcol(world.active_col);
        // Bevyはlux指定。昼晴天(light_int≈1.25)で約40000lux、夜・嵐で下がる
        dl.illuminance = light_int * 32000.0;
    }
    // 環境光 = TS版 AmbientLight + HemisphereLight(垂直面平均)の統合。
    //   AmbientLight: C.amb × (palAmbInt*(1-storm*0.3)+flash*1.1)*1.6
    //   HemisphereLight: 空C.mid/地面C.fog×0.35 の平均 × 0.5*(1-night*0.5)
    // スケールは太陽の lux 換算に合わせる:TS強度1 = 32000/2.4 lux。
    // Bevyの拡散は illuminance×NdotL/π、AmbientLightは brightness がそのまま
    // 輝度になるため、TS強度1 ↔ brightness 32000/(2.4*π) ≈ 4244 cd/m^2。
    let amb_int = (world.pal_amb_int * (1.0 - storm * 0.3) + world.flash * 1.1) * 1.6;
    let hemi_int = 0.5 * (1.0 - world.night * 0.5);
    let hemi_avg = (world.colors.mid + world.colors.fog * 0.35) * 0.5;
    ambient.color = vcol(world.colors.amb * amb_int + hemi_avg * hemi_int);
    ambient.brightness = 32000.0 / (2.4 * PI);

    // --- 霧(嵐と雨で視界が落ちる) ---
    let fog_far = (lerp(460.0, 195.0, storm) - world.rain_amt * 55.0) * (1.0 - night * 0.22);
    world.fog_near = fog_far * 0.18;
    world.fog_far = fog_far;
    for mut f in fog.iter_mut() {
        f.color = vcol(world.colors.fog);
        f.falloff = FogFalloff::Linear {
            start: world.fog_near,
            end: world.fog_far,
        };
    }

    // --- 船のランタン(夜に灯る) ---
    let lamp_glow = night * (0.9 + 0.1 * (t * 7.3).sin());
    for mut pl in lantern.iter_mut() {
        pl.intensity = lamp_glow * 200_000.0; // Bevy PointLightはlumen指定なので物理換算で強め
    }
    // emissive書き込みは値が動いたとき+船を組み替えた直後のみ
    // (毎フレームget_mutするとランプ材質が常時GPU再準備されるため)
    let emissive_int = 0.25 + lamp_glow * 1.3;
    let lamps_changed = !new_lamps.is_empty();
    let prev = prev_emissive.unwrap_or(f32::NAN);
    if (emissive_int - prev).abs() > 1e-3 || prev.is_nan() || lamps_changed {
        *prev_emissive = Some(emissive_int);
        for lamp in lamps.iter() {
            if let Some(mat) = materials.get_mut(&lamp.mat) {
                mat.emissive = lamp.color.to_linear() * emissive_int;
            }
        }
    }

    // --- 稲妻 ---
    // (bolt_lifeの減衰・ボルト表示・フラッシュ再点灯は lightning.rs 側で行う)
    world.flash = (world.flash - dt * 4.5).max(0.0);
    if storm > 0.72 && rand::random::<f32>() < dt * (storm - 0.68) * 1.5 {
        world.strike_requested = true;
    }

    // --- 雷鳴(距離分だけ遅れて届く) ---
    for i in (0..world.thunder_queue.len()).rev() {
        world.thunder_queue[i].0 -= dt;
        if world.thunder_queue[i].0 <= 0.0 {
            let (_, vol) = world.thunder_queue.remove(i);
            sounds.write(SoundEvent::Thunder { vol });
        }
    }
}
