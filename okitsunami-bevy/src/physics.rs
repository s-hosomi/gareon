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
/// 横帆のガレオンは風上に弱く、追い風で本領を発揮する
pub fn sail_efficiency(twa: f32) -> f32 {
    // twa: 真風角 0=真向かい風
    let a = twa.abs();
    if a < 38.0 * DEG {
        0.0 // 横帆のノーゴーゾーンは広い
    } else if a < 100.0 * DEG {
        (((a - 38.0 * DEG) / (62.0 * DEG)) * std::f32::consts::FRAC_PI_2).sin()
    } else if a < 165.0 * DEG {
        1.0 // クォーター〜追風が最速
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
    time: Res<Time>,
    mut ship: ResMut<PlayerShip>,
    wind: Res<Wind>,
    waves: Res<WaveState>,
    mut spray: EventWriter<EmitSpray>,
    mut smoke: EventWriter<EmitSmoke>,
    mut sank: EventWriter<PlayerSank>,
    mut boat: Query<&mut Transform, With<PlayerBoatRoot>>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let ship = &mut *ship;
    let def = ship.def.clone();

    // --- 風と船の関係 ---
    let wind_from = wind.dir + std::f32::consts::PI; // 風が「来る」方位
    let twa = wrap_pi(ship.heading - wind_from); // 真風角
    ship.twa = twa;

    let mut eff = 0.0;
    let thrust: f32;
    if def.sail {
        // 帆のトリム:最適は |twa|/2 を引き込み量に
        let optimal_trim = clamp(1.0 - twa.abs() / std::f32::consts::PI, 0.05, 0.98);
        if ship.auto_trim {
            ship.trim = approach(ship.trim, optimal_trim, 2.0, dt);
        }
        // トリム品質(最適から外れると推力低下)
        let trim_quality = clamp(1.0 - (ship.trim - optimal_trim).abs() * 2.2, 0.08, 1.0);
        eff = sail_efficiency(twa);
        thrust = eff * trim_quality * wind.speed * wind.speed * def.thrust_k;
    } else {
        // 機関駆動:レバーがスロットル。最高速で抵抗と釣り合う出力
        let v = def.max_spd;
        thrust = ship.trim * (v * v * 0.052 + v * 0.05) * (1.0 - ship.damage * 0.35);
    }
    let drag = ship.speed * ship.speed * (0.052 + ship.water * 0.05 + ship.damage * 0.03)
        + ship.speed * 0.05;
    ship.speed += (thrust - drag) * dt * def.mass_k; // 重い船は加減速が鈍い
    ship.speed = ship.speed.max(0.0);

    // --- 操舵(船種で舵の重さが違う。速度がないと舵は効かない) ---
    // ※この座標系では heading増加=画面左回りなので、舵入力は符号を反転して画面と一致させる
    let turn_rate = -ship.rudder * (0.1 + ship.speed * 0.07) * def.turn_k;
    ship.heading += turn_rate * dt;
    // 舵の抵抗
    ship.speed -= ship.rudder.abs() * ship.speed * 0.12 * dt;

    // --- 移動(+ 波による表面流) ---
    let drift_x = wind.dir.sin() * wind.speed * 0.012;
    let drift_z = wind.dir.cos() * wind.speed * 0.012;
    ship.x += (ship.heading.sin() * ship.speed + drift_x) * dt;
    ship.z += (ship.heading.cos() * ship.speed + drift_z) * dt;

    // --- 浮力:船体4点サンプリングで姿勢を波に合わせる ---
    let s = ship.heading.sin();
    let c = ship.heading.cos();
    let l = def.l;
    let w = def.w; // 船種ごとの全長・全幅
    let h_bow = sea_height(&waves, ship.x + s * l, ship.z + c * l, t);
    let h_stern = sea_height(&waves, ship.x - s * l, ship.z - c * l, t);
    let h_port = sea_height(&waves, ship.x - c * w, ship.z + s * w, t);
    let h_star = sea_height(&waves, ship.x + c * w, ship.z - s * w, t);
    let target_y = (h_bow + h_stern + h_port + h_star) / 4.0;
    let target_pitch = (h_bow - h_stern).atan2(2.0 * l); // 船首が波に沿って上下
    let wave_roll = (h_port - h_star).atan2(2.0 * w);

    // ヒール:帆船は風の横圧(風速2乗)、機関船は旋回時のバンク
    let target_heel = if def.sail {
        let lateral = twa.sin() * eff * ship.trim;
        let heel_mag = wind.speed * 1.1 + wind.speed * wind.speed * 0.07;
        clamp(lateral * heel_mag * def.heel_k, -30.0, 30.0) * DEG
    } else {
        clamp(ship.rudder * ship.speed * 0.45 * def.bank_k, -10.0, 10.0) * DEG
    };
    ship.heel = approach(ship.heel, target_heel, 0.8, dt);

    // --- 船首の波しぶき:船首が波に突っ込んだ量で発生 ---
    let bow_y = ship.y + ship.pitch.sin() * l + def.freeboard; // 船首乾舷の高さ
    let immersion = h_bow - bow_y;
    if immersion > 0.15 && ship.speed > 1.2 {
        let power = clamp(immersion * 1.5, 0.0, 1.8) * clamp(ship.speed * 0.25, 0.3, 1.5);
        spray.write(EmitSpray {
            pos: Vec3::new(
                ship.x + s * (l + 1.5),
                h_bow + 0.3,
                ship.z + c * (l + 1.5),
            ),
            n: (power * 26.0 * dt * 60.0 / 16.0).ceil() as u32,
            power,
            s,
            c,
        });
    }

    // --- 煙突の煙(機関船) ---
    if let Some(f) = def.funnel {
        if ship.trim > 0.12 {
            ship.funnel_t -= dt;
            if ship.funnel_t <= 0.0 {
                ship.funnel_t = 0.13 / (0.3 + ship.trim);
                smoke.write(EmitSmoke {
                    pos: Vec3::new(
                        ship.x - s * f.z + -c * f.x,
                        ship.y + f.y,
                        ship.z - c * f.z + s * f.x,
                    ),
                    n: 1,
                    vel: Vec3::new(
                        -s * ship.speed * 0.4,
                        2.6 + ship.trim * 1.5,
                        -c * ship.speed * 0.4,
                    ),
                    spread: 0.7,
                });
            }
        }
    }

    // --- 損傷と浸水 ---
    let over_heel = (ship.heel.abs() / DEG - 20.0).max(0.0); // 20°超は危険
    if over_heel > 0.0 {
        ship.damage = (ship.damage + over_heel * 0.004 * dt).min(1.0);
    }
    if immersion > 0.9 {
        // 青波を被ると浸水
        ship.water = (ship.water
            + (immersion - 0.9) * 0.05 * dt * (1.0 + ship.speed * 0.2) * def.ingress)
            .min(1.0);
    }
    if wind.speed > 13.0 {
        // 嵐のしぶきでもじわじわ
        ship.water = (ship.water + (wind.speed - 13.0) * 0.0007 * dt * def.ingress).min(1.0);
    }
    ship.water = (ship.water + ship.damage * 0.0025 * dt).min(1.0); // 損傷箇所から漏る
    if ship.pumping {
        ship.water = (ship.water - 0.05 * dt).max(0.0);
    }
    if wind.speed < 8.0 && ship.water < 0.2 {
        // 凪なら船員が修理
        ship.damage = (ship.damage - 0.005 * dt).max(0.0);
    }
    if ship.water >= 1.0 {
        sank.write(PlayerSank);
    }

    // 重量感:応答をゆっくりに(浸水すると船体が沈み込む)
    ship.y = approach(ship.y, target_y - ship.water * 1.0, 2.6, dt);
    ship.pitch = approach(ship.pitch, target_pitch, 1.7, dt);
    ship.roll = approach(ship.roll, wave_roll + ship.heel, 1.5, dt);

    // --- モデルへ反映 ---
    if let Ok(mut tf) = boat.single_mut() {
        tf.translation = Vec3::new(ship.x, ship.y, ship.z);
        // モデルは-Z向きに作ったので反転(rotateY→rotateX→rotateZの合成順)
        tf.rotation = Quat::from_rotation_y(ship.heading + std::f32::consts::PI)
            * Quat::from_rotation_x(ship.pitch)
            * Quat::from_rotation_z(ship.roll);
    }
}

/// 帆装アニメ(ガレオンのみ):ヤード回転・スパンカー・ジブ・帆の膨らみ・旗のなびき
/// TS版 updateShip の後半部分。
pub fn update_rig(
    time: Res<Time>,
    mut ship: ResMut<PlayerShip>,
    wind: Res<Wind>,
    mut rigs: Query<(&RigGroup, &mut Transform), (Without<SquareSail>, Without<BoatFlag>)>,
    mut sails: Query<&mut Transform, (With<SquareSail>, Without<BoatFlag>)>,
    mut flags: Query<&mut Transform, With<BoatFlag>>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let twa = ship.twa;
    let eff = sail_efficiency(twa);

    if ship.def.sail {
        // --- ヤード(帆桁)の向き:風に合わせてブレース ---
        let sail_side = if twa >= 0.0 { 1.0 } else { -1.0 };
        let max_yard = lerp(52.0 * DEG, 8.0 * DEG, ship.trim); // 横帆の回転限界
        let desired_yard = sail_side * (twa.abs() * 0.5).min(max_yard);
        ship.boom_angle = approach(ship.boom_angle, desired_yard, 1.6, dt);

        // 失速時は帆がはためく
        let luff = if eff < 0.05 {
            (t * 16.0).sin() * 0.05 + (t * 29.0).sin() * 0.03
        } else {
            0.0
        };
        for (rig, mut tf) in rigs.iter_mut() {
            let rot_y = match rig {
                RigGroup::YardFore => ship.boom_angle + luff,
                RigGroup::YardMain => ship.boom_angle * 0.92 + luff * 0.8,
                RigGroup::JibGroup => clamp(ship.boom_angle * 0.7, -0.45, 0.45) + luff * 1.6,
                RigGroup::Spanker => {
                    let spanker_max = lerp(72.0 * DEG, 6.0 * DEG, ship.trim);
                    sail_side * (twa.abs() * 0.8).min(spanker_max) + luff * 1.2
                }
            };
            tf.rotation = Quat::from_rotation_y(rot_y);
        }

        // 帆の膨らみ:推力がないとしぼみ、失速時は波打つ
        let fill = clamp(0.3 + eff * 0.85, 0.25, 1.15);
        for (i, mut tf) in sails.iter_mut().enumerate() {
            let flutter = if eff < 0.05 {
                (t * 21.0 + i as f32 * 2.4).sin() * 0.12
            } else {
                0.0
            };
            tf.scale.z = approach(tf.scale.z, fill + flutter, 3.0, dt);
        }
    }

    // 旗は風下へなびく
    for mut tf in flags.iter_mut() {
        tf.rotation = Quat::from_rotation_y(
            wind.dir - ship.heading + std::f32::consts::FRAC_PI_2 + (t * 9.0).sin() * 0.16,
        );
    }
}

/// 戦艦の主砲塔旋回(敵を自動追尾)。TS版 updateShip の砲塔部分。
pub fn update_turrets(
    time: Res<Time>,
    ship: Res<PlayerShip>,
    enemy: Res<Enemy>,
    mut turrets: Query<(&mut Turret, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    // 敵への方位(ワールド)→船体ローカル角へ
    let tb = (enemy.x - ship.x).atan2(enemy.z - ship.z);
    let local = wrap_pi(tb - ship.heading);
    for (mut turret, mut tf) in turrets.iter_mut() {
        let want = if enemy.dist < 320.0 && enemy.state == EnemyState::Fight {
            turret.base_rot + clamp(wrap_pi(local - turret.base_rot), -1.45, 1.45)
        } else {
            turret.base_rot
        };
        turret.rot = approach(turret.rot, want, 2.2, dt);
        tf.rotation = Quat::from_rotation_y(turret.rot);
    }
}
