//! 漁船(和船スタイル)— TS版 ships/fishing.ts の移植
//!
//! 実装エージェントへ:
//! - TS版の全ディテール(FRP船体・青帯/赤喫水線・船名「第八沖津丸」・操舵室・大漁旗・
//!   集魚灯バー・網ドラム・浮き・魚箱・カゴ・クーラーボックス・タイヤフェンダー・船首砲・回転灯)
//! - 船体は common::extrude_hull(depth=1.7, bevel(0.55,0.4), 上面y=1.5。
//!   座標変換は galleon.rs 冒頭コメント参照)
//! - ガンネルは外形点列に沿って common::line_transform の円柱を連ねる(Tube代替)
//! - BoatLamp(操舵室窓・集魚灯・回転灯・航海灯)・LanternLight・BoatFlag(大漁旗)を付ける
//! - 戻り値: ルートエンティティ
#![allow(dead_code)]

use bevy::prelude::*;

pub fn build_fishing(
    _commands: &mut Commands,
    _meshes: &mut Assets<Mesh>,
    _materials: &mut Assets<StandardMaterial>,
    _images: &mut Assets<Image>,
) -> Entity {
    todo!("TS版 buildFishing の移植")
}
