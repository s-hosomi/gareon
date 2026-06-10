//! 船同士の衝突(プレイヤー⇔敵船)
//!
//! 各船を船軸に沿った3つの円(船首・中央・船尾)で近似し、
//! 最も深く食い込んだ円ペアの法線方向に質量比で押し出す。
//! 衝突の接近速度に応じてラム損傷(衝角攻撃)も入る。
#![allow(dead_code)]

use crate::core::{CamOrbit, EmitSpray, Enemy, EnemyState, PlayerShip, SoundEvent};
use crate::util::clamp;
use bevy::prelude::*;

/// 敵船の当たり半長・半幅(combat.rs の hitShip と同じ値)
const ENEMY_HALF_L: f32 = 8.5;
const ENEMY_HALF_W: f32 = 3.2;

/// 船軸に沿った3円の中心(±60%・中央)
const ALONGS: [f32; 3] = [-0.6, 0.0, 0.6];

fn circles(x: f32, z: f32, heading: f32, half_l: f32, half_w: f32) -> ([Vec2; 3], f32) {
    let fwd = Vec2::new(heading.sin(), heading.cos());
    let r = half_w * 1.05;
    let centers = ALONGS.map(|a| Vec2::new(x, z) + fwd * (a * (half_l - half_w).max(0.0)));
    (centers, r)
}

pub fn ship_collision(
    time: Res<Time>,
    mut ship: ResMut<PlayerShip>,
    mut enemy: ResMut<Enemy>,
    mut cam: ResMut<CamOrbit>,
    mut sounds: EventWriter<SoundEvent>,
    mut spray: EventWriter<EmitSpray>,
    mut ram_cooldown: Local<f32>,
) {
    let dt = time.delta_secs().min(0.05);
    *ram_cooldown = (*ram_cooldown - dt).max(0.0);

    // 沈みかけの敵は半分沈むまで当たる(その後は素通り)
    if enemy.state == EnemyState::Sinking && enemy.sink_t > 3.0 {
        return;
    }
    // 大まかな距離で早期リターン
    let dx = ship.x - enemy.x;
    let dz = ship.z - enemy.z;
    if dx * dx + dz * dz > 40.0 * 40.0 {
        return;
    }

    let (pc, pr) = circles(ship.x, ship.z, ship.heading, ship.def.hit_along, ship.def.hit_lat);
    let (ec, er) = circles(enemy.x, enemy.z, enemy.heading, ENEMY_HALF_L, ENEMY_HALF_W);

    // 最も深い食い込みを探す(深さは円ペアから、押し出し方向は重心間で決める。
    // 船首同士が深くすれ違うと円ペアの法線が逆を向くため)
    let mut max_pen = 0.0_f32;
    let mut contact = Vec2::ZERO;
    for p in pc {
        for e in ec {
            let pen = (pr + er) - p.distance(e);
            if pen > max_pen {
                max_pen = pen;
                contact = (p + e) * 0.5;
            }
        }
    }
    if max_pen <= 0.0 {
        return;
    }
    // 敵→プレイヤー方向(プレイヤーを離す向き)
    let center_d = Vec2::new(dx, dz);
    let normal = if center_d.length() > 1e-4 {
        center_d.normalize()
    } else {
        Vec2::Y
    };

    // --- 押し出し(質量比で分配。mass_k が小さい船=重い船) ---
    let p_mass = 1.0 / ship.def.mass_k.max(0.05);
    let e_mass = 1.0; // 敵ガレオンはプレイヤーガレオン相当
    let total = p_mass + e_mass;
    // 1フレームで完全に解決すると弾かれすぎるので7割だけ戻す
    let resolve = max_pen * 0.7;
    ship.x += normal.x * resolve * (e_mass / total);
    ship.z += normal.y * resolve * (e_mass / total);
    enemy.x -= normal.x * resolve * (p_mass / total);
    enemy.z -= normal.y * resolve * (p_mass / total);

    // --- 接近速度(法線方向に近づく成分)---
    let pv = Vec2::new(ship.heading.sin(), ship.heading.cos()) * ship.speed;
    let ev = Vec2::new(enemy.heading.sin(), enemy.heading.cos()) * enemy.speed;
    let closing = (ev - pv).dot(normal); // >0 = 互いに食い込む向き

    // 擦れ合っている間は互いに減速(摩擦)
    ship.speed *= 1.0 - clamp(0.6 * dt, 0.0, 0.5);
    enemy.speed *= 1.0 - clamp(0.6 * dt, 0.0, 0.5);

    // --- ラム損傷(強くぶつかった瞬間のみ。連続ヒット防止のクールダウン付き) ---
    if closing > 1.2 && *ram_cooldown <= 0.0 {
        *ram_cooldown = 0.6;
        // 衝突の強さ→損傷。装甲(armor)はプレイヤー側のみ反映(TS版の被弾式と同じ係数系)
        let blow = clamp(closing * 0.014, 0.01, 0.10);
        ship.damage = (ship.damage + blow * ship.def.armor).min(1.0);
        ship.water = (ship.water + blow * 0.5 * ship.def.armor).min(1.0);
        if enemy.state == EnemyState::Fight {
            enemy.damage = (enemy.damage + blow * 1.4).min(1.0);
            if enemy.damage >= 1.0 {
                enemy.state = EnemyState::Sinking;
                enemy.sink_t = 0.0;
            }
        }
        // 衝撃の演出:音・シェイク・舷側の飛沫
        sounds.write(SoundEvent::Impact {
            vol: clamp(closing * 0.18, 0.4, 1.0),
        });
        cam.shake = cam.shake.max(clamp(closing * 0.18, 0.4, 1.1));
        spray.write(EmitSpray {
            pos: Vec3::new(contact.x, ship.y + 0.5, contact.y),
            n: 18,
            power: clamp(closing * 0.25, 0.6, 1.8),
            s: ship.heading.sin(),
            c: ship.heading.cos(),
        });
        // 衝突で互いに大きく減速
        ship.speed *= 0.6;
        enemy.speed *= 0.6;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{CamOrbit, EmitSpray, Enemy, PlayerShip, SoundEvent};

    /// 正面衝突:押し出されて離れ、双方に損傷が入る
    #[test]
    fn ram_pushes_apart_and_damages() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(PlayerShip {
            heading: 0.0,
            speed: 5.0,
            ..Default::default()
        });
        app.insert_resource(Enemy {
            z: 6.0,
            heading: std::f32::consts::PI,
            speed: 3.0,
            ..Default::default()
        });
        app.init_resource::<CamOrbit>();
        app.add_event::<SoundEvent>();
        app.add_event::<EmitSpray>();
        app.add_systems(Update, ship_collision);

        let gap_before =
            (app.world().resource::<Enemy>().z - app.world().resource::<PlayerShip>().z).abs();
        app.update();
        let ship = app.world().resource::<PlayerShip>();
        let enemy = app.world().resource::<Enemy>();
        let gap_after = (enemy.z - ship.z).abs();

        assert!(gap_after > gap_before, "押し出しで距離が広がる: {gap_before} -> {gap_after}");
        assert!(ship.damage > 0.0, "プレイヤーにラム損傷");
        assert!(enemy.damage > 0.0, "敵にラム損傷");
        assert!(ship.speed < 5.0, "衝突で減速");
    }

    /// 離れていれば何も起きない
    #[test]
    fn no_collision_when_apart() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(PlayerShip::default());
        app.insert_resource(Enemy {
            x: 100.0,
            ..Default::default()
        });
        app.init_resource::<CamOrbit>();
        app.add_event::<SoundEvent>();
        app.add_event::<EmitSpray>();
        app.add_systems(Update, ship_collision);
        app.update();
        assert_eq!(app.world().resource::<PlayerShip>().damage, 0.0);
        assert_eq!(app.world().resource::<Enemy>().x, 100.0);
    }
}
