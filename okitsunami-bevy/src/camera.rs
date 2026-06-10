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
use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;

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

pub fn update_camera(
    _time: Res<Time>,
    _ship: Res<PlayerShip>,
    mut _orbit: ResMut<CamOrbit>,
    mut _cam: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    todo!("TS版 updateCamera の移植")
}

pub fn mouse_orbit(
    _buttons: Res<ButtonInput<MouseButton>>,
    mut _motion: EventReader<MouseMotion>,
    mut _wheel: EventReader<MouseWheel>,
    mut _orbit: ResMut<CamOrbit>,
) {
    todo!("TS版 attachCameraControls の移植")
}

#[allow(clippy::too_many_arguments)]
pub fn keyboard_input(
    _time: Res<Time>,
    _keys: Res<ButtonInput<KeyCode>>,
    mut _ship: ResMut<PlayerShip>,
    mut _fire: EventWriter<FireBroadside>,
    _audio: Option<Res<AudioCtl>>,
) {
    todo!("TS版 processKeys + Q/E/M の移植")
}
