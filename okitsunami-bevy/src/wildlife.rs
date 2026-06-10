//! 生き物:海鳥・イルカ・水平線の船影 — TS版 wildlife.ts の移植
//!
//! 実装エージェントへ:
//! - spawn_wildlife: 海鳥5(Cone体+Plane翼、unlit淡色)、イルカ4(Cylinder+Cone等、Hidden初期)、
//!   船影2(暗色Box群+帆Plane+舷灯Sphere)。core.rs の Bird/BirdWing/Dolphin/DistantShip/DistantShipLamp を使用
//! - update_wildlife: TS版ロジックを忠実に。sea_height は waves::sea_height(&WaveState,...)
//! - イルカの群れ状態は DolphinState リソース
#![allow(dead_code)]

use crate::core::*;
use crate::waves::WaveState;
use crate::wind::Wind;
use crate::world::WorldState;
use bevy::prelude::*;

#[derive(Resource)]
pub struct DolphinState {
    pub active: bool,
    pub timer: f32,
    pub life: f32,
    pub side: f32,
}

impl Default for DolphinState {
    fn default() -> Self {
        Self { active: false, timer: 40.0, life: 0.0, side: 1.0 }
    }
}

pub fn spawn_wildlife(
    mut _commands: Commands,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
) {
    todo!("TS版 buildWildlife の移植")
}

#[allow(clippy::too_many_arguments)]
pub fn update_wildlife(
    _time: Res<Time>,
    _ship: Res<PlayerShip>,
    _waves: Res<WaveState>,
    _world: Res<WorldState>,
    _wind: Res<Wind>,
    mut _dolphin_state: ResMut<DolphinState>,
    mut _birds: Query<(&mut Bird, &mut Transform, &mut Visibility, &Children), Without<Dolphin>>,
    mut _wings: Query<(&BirdWing, &mut Transform), (Without<Bird>, Without<Dolphin>, Without<DistantShip>)>,
    mut _dolphins: Query<(&Dolphin, &mut Transform, &mut Visibility), (Without<Bird>, Without<DistantShip>)>,
    mut _ships: Query<(&mut DistantShip, &mut Transform, &Children), (Without<Bird>, Without<Dolphin>)>,
    mut _lamps: Query<&mut Visibility, (With<DistantShipLamp>, Without<Bird>, Without<Dolphin>, Without<DistantShip>)>,
) {
    todo!("TS版 updateWildlife の移植(鳥の旋回と羽ばたき・イルカ並走ジャンプ・船影の航行とリスポーン・夜の舷灯)")
}
