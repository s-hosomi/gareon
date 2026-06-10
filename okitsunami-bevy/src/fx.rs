//! エフェクト:飛沫・煙(プール式ビルボード)— TS版 fx/spray.ts, fx/smoke.ts の移植
//!
//! 実装エージェントへ:
//! - spawn_fx_pools: CommonAssets に飛沫/煙の共有メッシュ(小クアッド)とマテリアル
//!   (手続き生成のソフト円グラデ画像、unlit、alpha_mode: Blend、depth_write無効相当)を登録し、
//!   SprayParticle×360・SmokeParticle×140 をHiddenでspawnする。
//!   ソフト円画像は ships::textures::soft_circle_image() を使う
//! - emit系イベント(EmitSpray/EmitWaterColumn/EmitSmoke)を消費してプールから割り当て(ラウンドロビン)
//! - update_spray / update_smoke: TS版の速度・寿命・重力・風流されを移植
//! - billboard_particles: 全Billboardの回転をカメラ向きに合わせる
#![allow(dead_code)]

use crate::core::*;
use crate::wind::Wind;
use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct FxPools {
    /// ラウンドロビン用カーソル
    pub spray_next: usize,
    pub smoke_next: usize,
    pub spray: Vec<Entity>,
    pub smoke: Vec<Entity>,
}

pub fn spawn_fx_pools(
    mut _commands: Commands,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
    mut _images: ResMut<Assets<Image>>,
    mut _common: ResMut<CommonAssets>,
) {
    todo!("プール生成 + CommonAssetsへの共有ハンドル登録(ball_mesh/ball_matもここで作る)")
}

#[allow(clippy::too_many_arguments)]
pub fn consume_fx_events(
    _ship: Res<PlayerShip>,
    mut _pools: ResMut<FxPools>,
    mut _ev_spray: EventReader<EmitSpray>,
    mut _ev_water: EventReader<EmitWaterColumn>,
    mut _ev_smoke: EventReader<EmitSmoke>,
    mut _sprays: Query<(&mut SprayParticle, &mut Transform, &mut Visibility), Without<SmokeParticle>>,
    mut _smokes: Query<(&mut SmokeParticle, &mut Transform, &mut Visibility), Without<SprayParticle>>,
) {
    todo!("TS版 emitSpray/emitWaterColumn/emitSmoke の移植(プール割り当て)")
}

pub fn update_spray(
    _time: Res<Time>,
    mut _query: Query<(&mut SprayParticle, &mut Transform, &mut Visibility)>,
) {
    todo!("TS版 updateSpray(重力7.5・寿命・海面下で消滅)")
}

pub fn update_smoke(
    _time: Res<Time>,
    _wind: Res<Wind>,
    mut _query: Query<(&mut SmokeParticle, &mut Transform, &mut Visibility)>,
) {
    todo!("TS版 updateSmoke(風に流され減速・浮上0.5・寿命で消滅。寿命に応じscale拡大すると見栄え向上)")
}

pub fn billboard_particles(
    _cam: Query<&Transform, (With<Camera3d>, Without<Billboard>)>,
    mut _query: Query<&mut Transform, With<Billboard>>,
) {
    todo!("各パーティクルの rotation をカメラの rotation と同じにする")
}
