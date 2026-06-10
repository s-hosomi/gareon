//! 船の物理:帆走/機関・4点浮力・ヒール・損傷/浸水/沈没・帆装アニメ・砲塔旋回
//! TS版 physics/ship.ts の移植。
//!
//! ★座標系の地雷(必読):
//! - heading増加=画面左回り。舵入力は符号反転済み(turn_rate = -rudder * ...)
//! - 右舷ベクトル = (-cos h, sin h)、左舷 = (cos h, -sin h)
//! - 船モデルはローカル-Zが船首。姿勢は rotate_y(heading+π) → rotate_x(pitch) → rotate_z(roll)
//!   Bevyでは Transform.rotation = Quat::from_rotation_y(h+π) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll)
//!   (Three.jsのrotateY→rotateX→rotateZの逐次回転と同じ合成順)
#![allow(dead_code)]

use crate::core::*;
use crate::util::*;
use crate::waves::{sea_height, WaveState};
use crate::wind::Wind;
use bevy::prelude::*;

/// 帆走極性:風との角度→推進効率(0..1)。TS版 sailEfficiency と同一
pub fn sail_efficiency(twa: f32) -> f32 {
    let a = twa.abs();
    if a < 38.0 * DEG {
        0.0
    } else if a < 100.0 * DEG {
        (((a - 38.0 * DEG) / (62.0 * DEG)) * std::f32::consts::FRAC_PI_2).sin()
    } else if a < 165.0 * DEG {
        1.0
    } else {
        lerp(1.0, 0.85, (a - 165.0 * DEG) / (15.0 * DEG))
    }
}

/// 帆走状態名(HUD用)。戻り値: (名称, 失速中か)
pub fn point_of_sail_name(twa: f32) -> (&'static str, bool) {
    let a = twa.abs() / DEG;
    if a < 38.0 {
        ("風位 — 帆が失速!", true)
    } else if a < 70.0 {
        ("クローズホールド", false)
    } else if a < 110.0 {
        ("アビーム(横風)", false)
    } else if a < 155.0 {
        ("リーチング", false)
    } else {
        ("ランニング(追風)", false)
    }
}

/// メイン物理(毎フレーム・Playing中)。TS版 updateShip の移植。
/// - 推力/抗力/操舵/移動/4点浮力/ヒール/飛沫(EmitSpray)/煙突煙(EmitSmoke)/損傷・浸水/沈没(PlayerSank)
/// - ship.twa を更新(HUDが読む)
/// - PlayerBoatRoot の Transform に位置・姿勢を反映
#[allow(clippy::too_many_arguments)]
pub fn update_ship_physics(
    _time: Res<Time>,
    mut _ship: ResMut<PlayerShip>,
    _wind: Res<Wind>,
    _waves: Res<WaveState>,
    mut _spray: EventWriter<EmitSpray>,
    mut _smoke: EventWriter<EmitSmoke>,
    mut _sank: EventWriter<PlayerSank>,
    mut _boat: Query<&mut Transform, With<PlayerBoatRoot>>,
) {
    todo!("TS版 updateShip の前半(推力〜浸水〜姿勢反映)を移植")
}

/// 帆装アニメ(ガレオンのみ):ヤード回転・スパンカー・ジブ・帆の膨らみ・旗のなびき
/// TS版 updateShip の後半部分。
pub fn update_rig(
    _time: Res<Time>,
    mut _ship: ResMut<PlayerShip>,
    _wind: Res<Wind>,
    mut _rigs: Query<(&RigGroup, &mut Transform), (Without<SquareSail>, Without<BoatFlag>)>,
    mut _sails: Query<&mut Transform, (With<SquareSail>, Without<BoatFlag>)>,
    mut _flags: Query<&mut Transform, With<BoatFlag>>,
) {
    todo!("TS版 updateShip の帆装部分。失速時luffはham eff<0.05でsin揺れ。旗: rotation.y = wind.dir - heading + π/2 + sin(t*9)*0.16")
}

/// 戦艦の主砲塔旋回(敵を自動追尾)。TS版 updateShip の砲塔部分。
pub fn update_turrets(
    _time: Res<Time>,
    _ship: Res<PlayerShip>,
    _enemy: Res<Enemy>,
    mut _turrets: Query<(&mut Turret, &mut Transform)>,
) {
    todo!("local = wrap_pi(atan2(ex-sx, ez-sz) - heading)。want = base_rot + clamp(wrap_pi(local-base_rot), -1.45, 1.45)。Turret.rot を更新し Transform.rotation = Quat::from_rotation_y(rot)(後部はbase_rot=πを含む)")
}
