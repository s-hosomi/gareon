//! ガレオン船 — TS版 ships/galleon.ts の移植
//!
//! 実装エージェントへ:
//! - TS版の全ディテール(船体・甲板・ブルワーク・船首楼/船尾楼・ギャラリー・マスト3本・
//!   横帆4枚・スパンカー・ジブ・シュラウド/ラットライン・砲10門・操舵輪・樽・錨・骸骨旗・船尾灯)
//!   を忠実に再現する。座標値はTS版から変えない(ローカル-Zが船首)
//! - 船体は common::extrude_hull + quad_curve(THREE.Shape の輪郭を約24点でサンプリング)。
//!   ExtrudeGeometryは「外形XY平面→rotateX(π/2)→y+2.2」だった。extrude_hullはXZ平面・Y押し出しなので
//!   外形の Y座標(船首尾方向)を Z にそのまま渡し、depth=3.0, bevel(0.9, 0.55)、
//!   root.y = 2.2 - 3.0 = -0.8 補正…ではなく Transform::from_xyz(0,2.2-3.0,0) ではない。
//!   ★THREE版: 形状をXY平面で定義→rotateX(90°)でXZへ(yが-zに)→position.y=2.2 →
//!   押し出しは元+Z方向だったのでrotate後は-Y方向に伸びる。つまり上面がy=2.2、下面がy=2.2-3.0-bevel。
//!   extrude_hull は y=0..depth に作るので Transform::from_xyz(0, 2.2 - 3.0, 0) を掛ければ同じ位置になる。
//!   (rotateX で y→-z になるため、外形の y は z = +y のまま渡してよい:船尾+6.6/船首-8.2の符号はTS版の
//!    Shape座標がそのまま z になっている)
//! - マテリアルはStandardMaterial(map=textures.rsの板張り/帆布等、roughness等はTS版値)
//! - トーラス系(ブルワーク・ウェール)は Torus プリミティブ+非等方scale
//! - ロープ/マストは common::line_transform + 共有単位円柱メッシュ
//! - ラットラインは common::line_segments_mesh(unlit暗色・NotShadowCaster)
//! - RigGroup::{YardFore,YardMain,Spanker,JibGroup}・SquareSail・BoatFlag・BoatLamp・LanternLight
//!   のマーカーを正しく付ける(physics.rs と world.rs が参照)
//! - 全Meshに castShadow相当(デフォルトで影は落ちる。LineはNotShadowCaster)
//! - 戻り値: ルートエンティティ(PlayerBoatRootは rebuild.rs が付ける)
#![allow(dead_code)]

use bevy::prelude::*;

pub fn build_galleon(
    _commands: &mut Commands,
    _meshes: &mut Assets<Mesh>,
    _materials: &mut Assets<StandardMaterial>,
    _images: &mut Assets<Image>,
) -> Entity {
    todo!("TS版 buildGalleon の移植")
}
