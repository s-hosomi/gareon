//! 船の組み替え(RebuildRequest消費)— TS版 ships/index.ts rebuildBoat に対応
//!
//! ★BoatLamp/LanternLight は船の子エンティティに付くため、despawn で自動的に消える。
//!   各ビルダーが新しい部品に必ずマーカーを付け直すこと(夜間点灯システムが毎フレーム参照)。
#![allow(dead_code)]

use crate::core::{PlayerBoatRoot, PlayerShip, RebuildRequest};
use crate::ships::{battleship::build_battleship, fishing::build_fishing, galleon::build_galleon, ship_def, ShipType};
use bevy::prelude::*;

pub fn rebuild_boat(
    mut commands: Commands,
    mut request: ResMut<RebuildRequest>,
    mut ship: ResMut<PlayerShip>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    existing: Query<Entity, With<PlayerBoatRoot>>,
) {
    let Some(t) = request.0.take() else { return };
    for e in existing.iter() {
        commands.entity(e).despawn();
    }
    ship.ship_type = t;
    ship.def = ship_def(t);
    if !ship.def.sail {
        ship.auto_trim = false;
        ship.trim = 0.6;
    } else {
        ship.auto_trim = true;
        ship.trim = 0.5;
    }
    let root = match t {
        ShipType::Galleon => build_galleon(&mut commands, &mut meshes, &mut materials, &mut images),
        ShipType::Battleship => build_battleship(&mut commands, &mut meshes, &mut materials, &mut images),
        ShipType::Fishing => build_fishing(&mut commands, &mut meshes, &mut materials, &mut images),
    };
    commands.entity(root).insert(PlayerBoatRoot);
}
