//! 追従カメラ + マウスオービット/ズーム + キーボード入力
//! TS版 camera.ts / game.ts setupKeyboard・processKeys の移植
//!
//! 実装エージェントへ:
//! - update_camera: TS版 updateCamera の移植(CamOrbit.pos の平滑追従・シェイク・
//!   look_at(ship + look_up)・ヒール連動の傾き(roll*0.25を視線軸回転)・速度でFOV60→72)
//!   Projection::Perspective の fov はラジアンであることに注意
//! - mouse_orbit: 左ドラッグで yaw/pitch、ホイールで zoom(0.55..2.2)、離すと0へ復帰
//!   (bevy::input::mouse::{MouseMotion, MouseWheel} イベント)
//! - keyboard_input: A/D=舵(±0.08/tick, 33ms間隔は蓄積式でよい)、W/S=トリム(auto解除)、
//!   Q/E=FireBroadside、P=pumping、M=ミュートトグル(AudioCtl.params.muted)
//!   UIドラッグ優先のため、舵の自動減衰はキー・UI両方が無操作のときのみ
#![allow(dead_code)]

use crate::audio::AudioCtl;
use crate::core::*;
use crate::util::{clamp, lerp, DEG};
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use std::sync::atomic::Ordering;

/// 起動時:HDRカメラ(ACESトーンマップ・ブルーム・DistanceFog)をスポーン
/// ※これは基盤側で実装済み。変更しないこと。
pub fn spawn_camera(mut commands: Commands) {
    use bevy::core_pipeline::bloom::Bloom;
    use bevy::core_pipeline::tonemapping::Tonemapping;
    use bevy::pbr::{DistanceFog, FogFalloff};
    commands.spawn((
        Camera3d::default(),
        Camera {
            hdr: true,
            ..default()
        },
        Tonemapping::AcesFitted,
        Bloom::NATURAL,
        DistanceFog {
            color: Color::srgb(0.62, 0.77, 0.81),
            falloff: FogFalloff::Linear {
                start: 90.0,
                end: 460.0,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 12.0, -28.0).looking_at(Vec3::new(0.0, 5.5, 0.0), Vec3::Y),
        Projection::Perspective(PerspectiveProjection {
            fov: 62.0_f32.to_radians(),
            near: 0.1,
            far: 1200.0,
            ..default()
        }),
    ));
}

/// 毎フレーム:追従カメラの更新(TS版 updateCamera の移植)
pub fn update_camera(
    time: Res<Time>,
    ship: Res<PlayerShip>,
    mut orbit: ResMut<CamOrbit>,
    mut cam: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let dt = time.delta_secs();
    let Ok((mut transform, mut projection)) = cam.single_mut() else {
        return;
    };

    // ドラッグしていない間はゆっくり正面へ戻る
    if !orbit.dragging {
        let k = 1.0 - (-dt * 1.2).exp();
        orbit.yaw = lerp(orbit.yaw, 0.0, k);
        orbit.pitch = lerp(orbit.pitch, 0.0, k);
    }
    let back = ship.def.cam_back * orbit.zoom;
    let up = ship.def.cam_up * orbit.zoom * (1.0 + orbit.pitch * 1.6);
    let ang = ship.heading + orbit.yaw;
    let tx = ship.x - ang.sin() * back;
    let tz = ship.z - ang.cos() * back;
    let ty = ship.y + up;
    let k = 1.0 - (-dt * 2.2).exp();
    orbit.pos.x = lerp(orbit.pos.x, tx, k);
    orbit.pos.y = lerp(orbit.pos.y, ty, k * 1.4);
    orbit.pos.z = lerp(orbit.pos.z, tz, k);
    let mut p = orbit.pos;
    // 砲撃・被弾のシェイク
    if orbit.shake > 0.001 {
        p.x += (rand::random::<f32>() - 0.5) * orbit.shake;
        p.y += (rand::random::<f32>() - 0.5) * orbit.shake * 0.7;
        p.z += (rand::random::<f32>() - 0.5) * orbit.shake;
        orbit.shake *= (-dt * 5.0).exp();
    }
    transform.translation = p;
    transform.look_at(Vec3::new(ship.x, ship.y + ship.def.look_up, ship.z), Vec3::Y);
    // 船のヒールにつられてカメラもわずかに傾く(乗っている感覚)
    transform.rotate_local_z(-ship.roll * 0.25);
    // 速度が乗ると画角が広がり疾走感が出る
    let target_fov = clamp(60.0 + ship.speed * 1.4, 60.0, 72.0);
    orbit.fov = lerp(orbit.fov, target_fov, 1.0 - (-dt * 1.5).exp());
    if let Projection::Perspective(persp) = &mut *projection {
        persp.fov = orbit.fov * DEG; // TS版は度、Bevyはラジアン
    }
}

/// マウスでの見回し・ズーム(TS版 attachCameraControls の移植)
/// 左ドラッグで船の周りを見回し(離すとゆっくり正面へ復帰)、ホイールでズーム
pub fn mouse_orbit(
    buttons: Res<ButtonInput<MouseButton>>,
    mut motion: EventReader<MouseMotion>,
    mut wheel: EventReader<MouseWheel>,
    mut orbit: ResMut<CamOrbit>,
) {
    if buttons.just_pressed(MouseButton::Left) {
        orbit.dragging = true;
    }
    if buttons.just_released(MouseButton::Left) {
        orbit.dragging = false;
    }
    if orbit.dragging {
        for ev in motion.read() {
            orbit.yaw -= ev.delta.x * 0.006;
            orbit.pitch = clamp(orbit.pitch + ev.delta.y * 0.004, -0.5, 1.2);
        }
    } else {
        motion.clear();
    }
    for ev in wheel.read() {
        // ブラウザの deltaY とは符号が逆(Bevyは上スクロールが+)
        if ev.y != 0.0 {
            orbit.zoom = clamp(orbit.zoom * (1.0 - ev.y.signum() * 0.08), 0.55, 2.2);
        }
    }
}

/// キーボード(PC操作)— TS版 setupKeyboard + processKeys の移植
/// A/D(←/→)=舵、W/S(↑/↓)=トリム、Q/E=斉射、P=排水、M=ミュート
#[allow(clippy::too_many_arguments)]
pub fn keyboard_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut ship: ResMut<PlayerShip>,
    mut fire: EventWriter<FireBroadside>,
    audio: Option<Res<AudioCtl>>,
    mut key_accum: Local<f32>,
    mut prev_pump_key: Local<bool>,
) {
    // keydownイベント相当(連打防止のため just_pressed)
    if keys.just_pressed(KeyCode::KeyQ) {
        fire.write(FireBroadside(-1));
    }
    if keys.just_pressed(KeyCode::KeyE) {
        fire.write(FireBroadside(1));
    }
    if keys.just_pressed(KeyCode::KeyM) {
        // ミュートトグル(TS版 toggleMute 相当)
        if let Some(audio) = &audio {
            audio.params.muted.fetch_xor(true, Ordering::Relaxed);
        }
    }

    // processKeys:33ms間隔の蓄積式(TS版と同じレート)
    *key_accum += time.delta_secs();
    if *key_accum < 0.033 {
        return;
    }
    *key_accum = 0.0;

    let left = keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA);
    let right = keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD);
    if left {
        ship.rudder = clamp(ship.rudder - 0.08, -1.0, 1.0);
    } else if right {
        ship.rudder = clamp(ship.rudder + 0.08, -1.0, 1.0);
    } else {
        // キー無操作時の自動減衰(UIドラッグ中はHUD側がこの後に上書きするため実害なし)
        ship.rudder *= 0.9;
        if ship.rudder.abs() < 0.02 {
            ship.rudder = 0.0;
        }
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        ship.trim = clamp(ship.trim + 0.02, 0.0, 1.0);
        ship.auto_trim = false;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        ship.trim = clamp(ship.trim - 0.02, 0.0, 1.0);
        ship.auto_trim = false;
    }
    // 排水:毎フレーム「Pキーの押下状態」を書く(TS版 pumping = uiPumpHeld || keys.P)。
    // UIの排水ボタンは後段の hud_interaction が押下中のみ true で上書きするので、
    // ボタンを離した次のフレームでここが false に戻す。
    let pump_key = keys.pressed(KeyCode::KeyP);
    ship.pumping = pump_key;
    *prev_pump_key = pump_key;
}
