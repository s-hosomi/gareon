//! 戦艦(弩級戦艦スタイル)— TS版 ships/battleship.ts の移植
//!
//! 実装エージェントへ:
//! - TS版の全ディテール(鋼板船体・喫水線赤帯・舷窓帯・木甲板・艦橋・三脚檣・レーダー・
//!   煙突・主砲塔2基・副砲・救命艇・手すり・錨鎖・航海灯・軍艦旗・探照灯)を忠実に再現
//! - 船体は common::extrude_hull(galleon.rs の冒頭コメントの座標変換注意を参照。
//!   こちらは depth=3.2, bevel(0.8,0.45), 上面y=2.4)
//! - 主砲塔は Turret { base_rot: 0/π, z: -7.2/8.2, rot: base_rot } マーカー付きの子エンティティ。
//!   砲塔ルートのTransformは position(0,3.1,z)・初期rotation_y=base_rot
//! - BoatLamp(窓列emissive・探照灯・航海灯)・LanternLight を付ける
//! - 戻り値: ルートエンティティ
#![allow(dead_code)]

use bevy::prelude::*;

pub fn build_battleship(
    _commands: &mut Commands,
    _meshes: &mut Assets<Mesh>,
    _materials: &mut Assets<StandardMaterial>,
    _images: &mut Assets<Image>,
) -> Entity {
    todo!("TS版 buildBattleship の移植")
}
