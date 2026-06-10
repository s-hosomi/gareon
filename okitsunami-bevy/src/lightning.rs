//! 稲妻のボルト(ジグザグ+枝分かれ)— TS版 lightning.ts の移植
//!
//! 実装エージェントへ:
//! - LineList メッシュ(24セグメント×2頂点)。マテリアルは unlit・加算風(emissive強め or alpha Blend)
//! - world.strike_requested を消費して strike を実行(TS版 strikeLightning)
//! - world.bolt_life に応じて不透明度を毎フレーム更新(TS版 updateWorld 内の処理もここで行う)
//! - 雷鳴キューへの push(dist/340, clamp(85/dist,0.18,1))は world.thunder_queue へ
#![allow(dead_code)]

use crate::core::{LightningBolt, PlayerShip};
use crate::world::WorldState;
use bevy::prelude::*;

pub fn spawn_lightning(
    mut _commands: Commands,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
) {
    todo!("LineListメッシュ(24*2頂点)+ LightningBoltマーカーをspawn(初期Hidden)")
}

pub fn update_lightning(
    _time: Res<Time>,
    mut _world: ResMut<WorldState>,
    _ship: Res<PlayerShip>,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
    mut _query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &mut Visibility), With<LightningBolt>>,
) {
    todo!("strike_requested消費→ジグザグ生成(TS版 strikeLightning)、bolt_life減衰と表示制御")
}
