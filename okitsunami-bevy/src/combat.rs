//! 戦闘:砲弾プール・斉射・敵船AI・命中判定 — TS版 combat/combat.ts の移植
//!
//! 座標系の地雷:
//! - 右舷の単位ベクトルは (-cos h, sin h)。side=+1で右舷、-1で左舷
//! - 砲塔のワールド照準方位 = ship.heading + turret.rot(後部砲塔は base_rot=π を含む)
//! - 船モデルは -Z が船首なので、ローカル z=+a の点のワールド位置は pos - forward*a
#![allow(dead_code)]

use crate::core::*;
use crate::physics::sail_efficiency;
use crate::ships::{GunDef, GunMode};
use crate::util::*;
use crate::waves::{sea_height, WaveState};
use crate::wind::Wind;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/* --- 砲弾プール + 敵船の生成 --- */

pub fn spawn_combat(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    common: Res<CommonAssets>,
    ship: Res<PlayerShip>,
    mut enemy: ResMut<Enemy>,
) {
    // 砲弾プール18(メッシュ・マテリアルは CommonAssets の共有ハンドル)
    for _ in 0..18 {
        commands.spawn((
            Mesh3d(common.ball_mesh.clone()),
            MeshMaterial3d(common.ball_mat.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            CannonBall {
                active: false,
                vel: Vec3::ZERO,
                from_player: true,
                dmg: 0.14,
                big: false,
            },
        ));
    }

    // 敵船(黒帆の海賊狩り)
    make_warship(&mut commands, &mut meshes, &mut materials);
    *enemy = Enemy::default();
    respawn_enemy(&mut enemy, &ship);
}

/// 敵船モデル(TS版 makeWarship の移植)。暗色船体+黒帆+赤旗
fn make_warship(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    let hull_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x2e, 0x26, 0x20),
        perceptual_roughness: 0.85,
        ..default()
    });
    let trim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x6e, 0x1f, 0x1a),
        perceptual_roughness: 0.8,
        ..default()
    });
    let sail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x2b, 0x2d, 0x31),
        perceptual_roughness: 0.9,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    // 赤い旗(MeshBasicMaterial相当 → unlit)
    let flag_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x9e, 0x1c, 0x1c),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    let root = commands
        .spawn((Transform::IDENTITY, Visibility::default(), EnemyRoot))
        .id();
    commands.entity(root).with_children(|p| {
        // 船体(中央+船首の楔+船尾楼)
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(4.6, 3.0, 15.0))),
            MeshMaterial3d(hull_mat.clone()),
            Transform::from_xyz(0.0, 1.2, 0.0),
        ));
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(4.7, 0.5, 15.0))),
            MeshMaterial3d(trim_mat.clone()),
            Transform::from_xyz(0.0, 2.45, 0.0),
        ));
        // 船首の楔(4角錐を横倒し・45°回し・潰して菱形断面に)
        p.spawn((
            Mesh3d(meshes.add(Cone::new(2.2, 4.5).mesh().resolution(4).build())),
            MeshMaterial3d(hull_mat.clone()),
            Transform {
                translation: Vec3::new(0.0, 1.3, -9.5),
                rotation: Quat::from_euler(EulerRot::XYZ, -FRAC_PI_2, FRAC_PI_4, 0.0),
                scale: Vec3::new(1.05, 1.0, 0.62),
            },
        ));
        // 船尾楼
        p.spawn((
            Mesh3d(meshes.add(Cuboid::new(4.0, 1.6, 4.2))),
            MeshMaterial3d(hull_mat.clone()),
            Transform::from_xyz(0.0, 3.4, 5.2),
        ));
        // マストと黒帆
        for (mz, h, w) in [(-4.8f32, 12.0f32, 5.2f32), (0.2, 14.5, 6.2), (5.0, 10.5, 4.4)] {
            p.spawn((
                Mesh3d(
                    meshes.add(
                        ConicalFrustum {
                            radius_top: 0.16,
                            radius_bottom: 0.22,
                            height: h,
                        }
                        .mesh()
                        .resolution(6)
                        .build(),
                    ),
                ),
                MeshMaterial3d(hull_mat.clone()),
                Transform::from_xyz(0.0, h / 2.0 + 2.2, mz),
            ));
            for (sy, sw) in [(h * 0.42, w), (h * 0.72, w * 0.74)] {
                p.spawn((
                    Mesh3d(meshes.add(Rectangle::new(sw, h * 0.26))),
                    MeshMaterial3d(sail_mat.clone()),
                    Transform::from_xyz(0.0, sy + 2.2, mz - 0.25),
                ));
            }
        }
        // 赤い旗(風になびく向きに毎フレーム回す)
        p.spawn((
            Mesh3d(meshes.add(Rectangle::new(1.6, 0.9))),
            MeshMaterial3d(flag_mat),
            Transform::from_xyz(0.8, 17.5, 0.2),
            EnemyFlag,
        ));
    });
    root
}

/// 敵をプレイヤーの周囲(やや遠方)に再配置(TS版 respawnEnemy)
fn respawn_enemy(enemy: &mut Enemy, ship: &PlayerShip) {
    let bearing = ship.heading
        + (if rand::random::<f32>() < 0.5 { 1.0 } else { -1.0 })
            * (0.7 + rand::random::<f32>() * 0.9);
    let dist = 260.0 + rand::random::<f32>() * 80.0;
    enemy.x = ship.x + bearing.sin() * dist;
    enemy.z = ship.z + bearing.cos() * dist;
    enemy.heading = (ship.x - enemy.x).atan2(ship.z - enemy.z);
    enemy.damage = 0.0;
    enemy.speed = 3.0;
    enemy.reload = 7.0;
    enemy.state = EnemyState::Fight;
    enemy.sink_t = 0.0;
}

/* --- 砲弾の発射(プールから割り当て) --- */

/// プールから空き弾を探して発射する。gun=None は敵弾(v=58, dmg=0.14)
fn fire_ball<'a>(
    balls: impl Iterator<Item = (Mut<'a, CannonBall>, Mut<'a, Transform>, Mut<'a, Visibility>)>,
    x: f32,
    y: f32,
    z: f32,
    dir_x: f32,
    dir_z: f32,
    from_player: bool,
    gun: Option<&GunDef>,
) {
    let mut balls = balls;
    let Some((mut b, mut tf, mut vis)) = balls.find(|(b, _, _)| !b.active) else {
        return;
    };
    let big = gun.is_some_and(|g| g.big);
    let elev = ((if big { 6.0 } else { 9.0 }) + rand::random::<f32>() * 3.0) * DEG; // 重砲は低伸弾道
    let yaw = (rand::random::<f32>() - 0.5) * 4.0 * DEG;
    let ca = yaw.cos();
    let sa = yaw.sin();
    let dx = dir_x * ca - dir_z * sa;
    let dz = dir_x * sa + dir_z * ca;
    let v = gun.map_or(58.0, |g| g.v);
    b.active = true;
    b.from_player = from_player;
    b.dmg = gun.map_or(0.14, |g| g.dmg);
    b.big = big;
    tf.translation = Vec3::new(x, y, z);
    b.vel = Vec3::new(dx * v * elev.cos(), v * elev.sin(), dz * v * elev.cos());
    tf.scale = Vec3::splat(if big { 2.2 } else { 1.0 });
    *vis = Visibility::Visible;
}

/* --- 斉射(船種の砲定義に従う) --- */

/// FireBroadsideイベントを消費して砲弾を発射
#[allow(clippy::too_many_arguments)]
pub fn fire_broadside(
    mut events: EventReader<FireBroadside>,
    mut gunnery: ResMut<Gunnery>,
    ship: Res<PlayerShip>,
    turrets: Query<&Turret>,
    mut balls: Query<(&mut CannonBall, &mut Transform, &mut Visibility)>,
    mut smoke: EventWriter<EmitSmoke>,
    mut sounds: EventWriter<SoundEvent>,
    mut cam: ResMut<CamOrbit>,
) {
    for ev in events.read() {
        // side: -1=左舷 +1=右舷(船首砲は side 無視)
        let mut side = ev.0 as f32;
        let gun = &ship.def.guns;
        if gun.mode == GunMode::Bow {
            side = -1.0; // 船首砲はLスロットを使う
        }
        // リロード中なら撃てない
        {
            let rl = if side < 0.0 {
                &mut gunnery.reload_l
            } else {
                &mut gunnery.reload_r
            };
            if *rl > 0.0 {
                continue;
            }
            *rl = gun.reload;
        }
        let s = ship.heading.sin();
        let c = ship.heading.cos();
        if gun.mode == GunMode::Turret {
            // 砲塔が今向いている方向へ連装で射撃(左=前部砲塔、右=後部砲塔)
            let want_aft = side >= 0.0;
            let Some(tg) = turrets.iter().find(|t| (t.base_rot.abs() > 0.1) == want_aft) else {
                continue;
            };
            let aim = ship.heading + tg.rot; // 砲塔の世界方位
            let ax = aim.sin();
            let az = aim.cos();
            let rxp = -aim.cos();
            let rzp = aim.sin(); // 砲身の左右オフセット方向
            // 砲塔の世界位置(モデルは-Zが前なので local z は後方オフセット)
            let tz = tg.z;
            let bx0 = ship.x - s * tz;
            let bz0 = ship.z - c * tz;
            for off in [-0.62f32, 0.62] {
                let gx = bx0 + ax * 3.6 + rxp * off;
                let gz = bz0 + az * 3.6 + rzp * off;
                let gy = ship.y + gun.gy;
                fire_ball(balls.iter_mut(), gx, gy, gz, ax, az, true, Some(gun));
                smoke.write(EmitSmoke {
                    pos: Vec3::new(gx + ax * 1.6, gy, gz + az * 1.6),
                    n: 8,
                    vel: Vec3::new(ax * 11.0, 0.7, az * 11.0),
                    spread: 1.8,
                });
            }
            sounds.write(SoundEvent::Cannon { vol: 1.35 });
            cam.shake = cam.shake.max(0.6);
            continue;
        }
        if gun.mode == GunMode::Bow {
            // 船首から前方へ1発(舵で狙う)
            let gx = ship.x + s * (ship.def.l + 0.8);
            let gz = ship.z + c * (ship.def.l + 0.8);
            let gy = ship.y + gun.gy;
            fire_ball(balls.iter_mut(), gx, gy, gz, s, c, true, Some(gun));
            smoke.write(EmitSmoke {
                pos: Vec3::new(gx + s * 1.0, gy, gz + c * 1.0),
                n: 4,
                vel: Vec3::new(s * 7.0, 0.6, c * 7.0),
                spread: 0.9,
            });
        } else {
            // 右舷の単位ベクトルは (-cos h, sin h)。side=+1で右舷、-1で左舷
            let rx = -c * side;
            let rz = s * side;
            for &along in gun.alongs {
                let gx = ship.x + s * along + rx * (gun.gx + 0.4);
                let gz = ship.z + c * along + rz * (gun.gx + 0.4);
                let gy = ship.y + gun.gy;
                fire_ball(balls.iter_mut(), gx, gy, gz, rx, rz, true, Some(gun));
                smoke.write(EmitSmoke {
                    pos: Vec3::new(gx + rx * 1.4, gy, gz + rz * 1.4),
                    n: if gun.big { 8 } else { 5 },
                    vel: Vec3::new(
                        rx * if gun.big { 10.0 } else { 7.0 },
                        0.6,
                        rz * if gun.big { 10.0 } else { 7.0 },
                    ),
                    spread: if gun.big { 1.8 } else { 1.2 },
                });
            }
        }
        sounds.write(SoundEvent::Cannon {
            vol: if gun.big { 1.35 } else { 1.0 },
        });
        cam.shake = cam.shake.max(if gun.big { 0.6 } else { 0.35 });
    }
}

/* --- 船体との命中判定(船のローカル座標で箱判定) --- */

fn hit_ship(p: Vec3, sx: f32, sz: f32, sy: f32, heading: f32, half_l: f32, half_w: f32) -> bool {
    let dx = p.x - sx;
    let dz = p.z - sz;
    let s = heading.sin();
    let c = heading.cos();
    let along = dx * s + dz * c; // 前後方向
    let lat = dx * c - dz * s; // 左右方向
    along.abs() < half_l && lat.abs() < half_w && p.y > sy - 1.5 && p.y < sy + 7.0
}

/* --- リロード減算 + 弾道 + 命中判定 + 着水 --- */

#[allow(clippy::too_many_arguments)]
pub fn update_balls(
    time: Res<Time>,
    mut gunnery: ResMut<Gunnery>,
    mut ship: ResMut<PlayerShip>,
    mut enemy: ResMut<Enemy>,
    waves: Res<WaveState>,
    mut balls: Query<(&mut CannonBall, &mut Transform, &mut Visibility)>,
    mut smoke: EventWriter<EmitSmoke>,
    mut water: EventWriter<EmitWaterColumn>,
    mut sounds: EventWriter<SoundEvent>,
    mut cam: ResMut<CamOrbit>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();

    // --- リロード ---
    gunnery.reload_l = (gunnery.reload_l - dt).max(0.0);
    gunnery.reload_r = (gunnery.reload_r - dt).max(0.0);

    // --- 砲弾の弾道 ---
    for (mut b, mut tf, mut vis) in balls.iter_mut() {
        if !b.active {
            continue;
        }
        b.vel.y -= 9.81 * dt;
        let v = b.vel;
        tf.translation += v * dt;
        let p = tf.translation;
        // 命中判定
        if b.from_player
            && enemy.state == EnemyState::Fight
            && hit_ship(p, enemy.x, enemy.z, enemy.y, enemy.heading, 8.5, 3.2)
        {
            b.active = false;
            *vis = Visibility::Hidden;
            enemy.damage = (enemy.damage + b.dmg).min(1.0);
            smoke.write(EmitSmoke {
                pos: p,
                n: if b.big { 10 } else { 6 },
                vel: Vec3::new(0.0, 1.5, 0.0),
                spread: if b.big { 2.4 } else { 1.5 },
            });
            sounds.write(SoundEvent::Impact {
                vol: clamp(140.0 / enemy.dist, 0.2, 0.9),
            });
            if enemy.damage >= 1.0 {
                enemy.state = EnemyState::Sinking;
                enemy.sink_t = 0.0;
            }
            continue;
        }
        if !b.from_player
            && hit_ship(
                p,
                ship.x,
                ship.z,
                ship.y,
                ship.heading,
                ship.def.hit_along,
                ship.def.hit_lat,
            )
        {
            b.active = false;
            *vis = Visibility::Hidden;
            ship.damage = (ship.damage + 0.055 * ship.def.armor).min(1.0);
            ship.water = (ship.water + 0.03 * ship.def.armor).min(1.0);
            smoke.write(EmitSmoke {
                pos: p,
                n: 6,
                vel: Vec3::new(0.0, 1.5, 0.0),
                spread: 1.5,
            });
            sounds.write(SoundEvent::Impact { vol: 1.0 });
            cam.shake = cam.shake.max(0.7);
            continue;
        }
        // 着水
        let h = sea_height(&waves, p.x, p.z, t);
        if p.y <= h {
            b.active = false;
            *vis = Visibility::Hidden;
            water.write(EmitWaterColumn {
                pos: Vec3::new(p.x, h, p.z),
                power: if b.big { 1.8 } else { 1.0 },
            });
        }
        if p.y < -10.0 || (p.x - ship.x).abs() > 600.0 {
            b.active = false;
            *vis = Visibility::Hidden;
        }
    }
}

/* --- 敵の舷側斉射(4門) --- */

fn enemy_fire(
    rx: f32,
    rz: f32,
    enemy: &Enemy,
    balls: &mut Query<
        (&mut CannonBall, &mut Transform, &mut Visibility),
        (Without<EnemyRoot>, Without<EnemyFlag>),
    >,
    smoke: &mut EventWriter<EmitSmoke>,
    sounds: &mut EventWriter<SoundEvent>,
) {
    let s = enemy.heading.sin();
    let c = enemy.heading.cos();
    for k in 0..4 {
        let along = -4.5 + k as f32 * 3.0;
        let gx = enemy.x + s * along + rx * 2.5;
        let gz = enemy.z + c * along + rz * 2.5;
        let gy = enemy.y + 2.6;
        fire_ball(balls.iter_mut(), gx, gy, gz, rx, rz, false, None);
        smoke.write(EmitSmoke {
            pos: Vec3::new(gx + rx * 1.2, gy, gz + rz * 1.2),
            n: 4,
            vel: Vec3::new(rx * 7.0, 0.6, rz * 7.0),
            spread: 1.2,
        });
    }
    sounds.write(SoundEvent::Cannon {
        vol: clamp(120.0 / enemy.dist, 0.15, 0.8),
    });
}

/* --- 敵AI + 姿勢 + リスポーン + 大破の煙 --- */

#[allow(clippy::too_many_arguments)]
pub fn update_enemy(
    time: Res<Time>,
    mut enemy: ResMut<Enemy>,
    ship: Res<PlayerShip>,
    wind: Res<Wind>,
    waves: Res<WaveState>,
    mut root: Query<&mut Transform, (With<EnemyRoot>, Without<EnemyFlag>)>,
    mut flag: Query<&mut Transform, With<EnemyFlag>>,
    mut balls: Query<
        (&mut CannonBall, &mut Transform, &mut Visibility),
        (Without<EnemyRoot>, Without<EnemyFlag>),
    >,
    mut smoke: EventWriter<EmitSmoke>,
    mut sounds: EventWriter<SoundEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();

    // --- 敵AI ---
    let dxp = ship.x - enemy.x;
    let dzp = ship.z - enemy.z;
    enemy.dist = dxp.hypot(dzp);
    let bearing = dxp.atan2(dzp);

    if enemy.state == EnemyState::Fight {
        // 目標方位:遠ければ追跡、近ければ並走して舷側を向ける
        let mut desired = if enemy.dist > 90.0 {
            bearing // 追跡
        } else {
            let a1 = bearing + FRAC_PI_2;
            let a2 = bearing - FRAC_PI_2;
            if wrap_pi(a1 - enemy.heading).abs() < wrap_pi(a2 - enemy.heading).abs() {
                a1
            } else {
                a2
            }
        };
        // ノーゴーゾーン回避(横帆船は風上38°に立てない)
        let wind_from = wind.dir + PI;
        let off_wind = wrap_pi(desired - wind_from);
        if off_wind.abs() < 40.0 * DEG {
            let sg = if off_wind == 0.0 { 1.0 } else { off_wind.signum() };
            desired = wind_from + sg * 42.0 * DEG;
        }
        // 回頭と帆走(常に最適トリムで走る熟練の敵クルー)
        let turn = clamp(wrap_pi(desired - enemy.heading), -1.0, 1.0);
        enemy.heading += turn * 0.22 * dt * clamp(enemy.speed * 0.4, 0.3, 1.0);
        let twa_e = wrap_pi(enemy.heading - wind_from);
        let eff_e = sail_efficiency(twa_e);
        let target_spd = eff_e * clamp(wind.speed * 0.5, 1.5, 6.2) * (1.0 - enemy.damage * 0.4);
        enemy.speed = lerp(enemy.speed, target_spd, 1.0 - (-dt * 0.25).exp());
        enemy.x += enemy.heading.sin() * enemy.speed * dt;
        enemy.z += enemy.heading.cos() * enemy.speed * dt;

        // 砲撃:射程内でプレイヤーがほぼ真横にいるとき
        enemy.reload -= dt;
        if enemy.reload <= 0.0 && enemy.dist < 110.0 {
            let s = enemy.heading.sin();
            let c = enemy.heading.cos();
            let lat = dxp * c - dzp * s; // プレイヤーの左右位置
            let along = dxp * s + dzp * c;
            if along.abs().atan2(lat.abs()).abs() < 32.0 * DEG {
                let side = if lat == 0.0 { 1.0 } else { lat.signum() };
                enemy_fire(c * side, -s * side, &enemy, &mut balls, &mut smoke, &mut sounds);
                enemy.reload = 9.0 + rand::random::<f32>() * 3.0;
            }
        }
        // 大破した敵は煙を引く
        if enemy.damage > 0.45 && rand::random::<f32>() < dt * 6.0 {
            smoke.write(EmitSmoke {
                pos: Vec3::new(enemy.x, enemy.y + 4.0, enemy.z),
                n: 1,
                vel: Vec3::new(0.0, 2.2, 0.0),
                spread: 2.0,
            });
        }
    } else if enemy.state == EnemyState::Sinking {
        enemy.sink_t += dt;
        enemy.speed *= (-dt * 0.5).exp();
        enemy.x += enemy.heading.sin() * enemy.speed * dt;
        enemy.z += enemy.heading.cos() * enemy.speed * dt;
        if rand::random::<f32>() < dt * 10.0 {
            smoke.write(EmitSmoke {
                pos: Vec3::new(enemy.x, enemy.y + 3.0, enemy.z),
                n: 1,
                vel: Vec3::new(0.0, 2.5, 0.0),
                spread: 2.4,
            });
        }
        if enemy.sink_t > 8.0 {
            enemy.kills += 1;
            respawn_enemy(&mut enemy, &ship);
        }
    }

    // --- 敵の姿勢(波に乗せる) ---
    let s_e = enemy.heading.sin();
    let c_e = enemy.heading.cos();
    let h_b = sea_height(&waves, enemy.x + s_e * 7.0, enemy.z + c_e * 7.0, t);
    let h_s = sea_height(&waves, enemy.x - s_e * 7.0, enemy.z - c_e * 7.0, t);
    let sinking = enemy.state == EnemyState::Sinking;
    let sink_y = if sinking { -enemy.sink_t * 0.85 } else { 0.0 };
    enemy.y = lerp(enemy.y, (h_b + h_s) / 2.0 + sink_y, 1.0 - (-dt * 2.2).exp());
    enemy.pitch = lerp(
        enemy.pitch,
        (h_b - h_s).atan2(14.0) + if sinking { enemy.sink_t * 0.06 } else { 0.0 },
        1.0 - (-dt * 2.0).exp(),
    );
    enemy.roll = lerp(
        enemy.roll,
        (t * 0.6 + 2.0).sin() * 0.04 + if sinking { enemy.sink_t * 0.05 } else { 0.0 },
        1.0 - (-dt * 2.0).exp(),
    );
    if let Ok(mut tf) = root.single_mut() {
        tf.translation = Vec3::new(enemy.x, enemy.y, enemy.z);
        tf.rotation = Quat::from_rotation_y(enemy.heading + PI)
            * Quat::from_rotation_x(enemy.pitch)
            * Quat::from_rotation_z(enemy.roll);
    }
    // 旗は風になびく向き
    let wv2 = wind.vec();
    if let Ok(mut ftf) = flag.single_mut() {
        ftf.rotation =
            Quat::from_rotation_y(wv2.x.atan2(wv2.y) - enemy.heading - PI + FRAC_PI_2);
    }
}
