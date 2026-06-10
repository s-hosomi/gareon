//! 雨(風に流されるラインの筋)— TS版 rain.ts の移植
//!
//! 実装エージェントへ:
//! - LineList メッシュ(520本×2頂点)を毎フレーム書き換える
//!   (Assets<Mesh> から取得して ATTRIBUTE_POSITION を更新)
//! - マテリアルは unlit の StandardMaterial(淡青 0xa8becc、alpha_mode: Blend で雨量に応じ不透明度)
//!   ※LineListにはNotShadowCaster/NotShadowReceiverを付けること
//! - drops 状態(各滴のカメラ相対位置)は RainState リソースに保持
//! - world.rain_amt が 0.02 未満なら Visibility::Hidden
#![allow(dead_code)]

use crate::core::RainLines;
use crate::wind::Wind;
use crate::world::WorldState;
use bevy::prelude::*;

pub const RAIN_N: usize = 520;

#[derive(Resource)]
pub struct RainState {
    /// 各滴のカメラ相対位置
    pub drops: Vec<Vec3>,
}

impl Default for RainState {
    fn default() -> Self {
        todo!("TS版 buildRain の初期分布(x,z: ±35, y: 0..40)")
    }
}

pub fn spawn_rain(
    mut _commands: Commands,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
) {
    todo!("LineListメッシュ(RAIN_N*2頂点)+ RainLinesマーカーをspawn")
}

pub fn update_rain(
    _time: Res<Time>,
    _wind: Res<Wind>,
    _world: Res<WorldState>,
    mut _state: ResMut<RainState>,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
    _cam: Query<&Transform, With<Camera3d>>,
    mut _query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &mut Visibility), With<RainLines>>,
) {
    todo!("TS版 updateRain の移植(落下・リスポーン・カメラ相対→ワールド頂点書き込み・opacity=amt*0.45)")
}
