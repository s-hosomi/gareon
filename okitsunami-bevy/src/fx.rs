//! エフェクト:飛沫・煙(プール式ビルボード)— TS版 fx/spray.ts, fx/smoke.ts の移植
//!
//! TS版は THREE.Points(sizeAttenuation)だったが、Bevyではソフト円テクスチャを貼った
//! 小クアッド(Rectangle)+カメラ向きビルボードで同等の見た目を作る。
//! - 飛沫: 360個プール。船首の波しぶき・着弾の水柱を兼ねる
//! - 煙: 140個プール。砲煙・煙突の煙(ゆっくり膨らんで風に漂う白煙)
#![allow(dead_code)]

use crate::core::*;
use crate::ships::textures::soft_circle_image;
use crate::util::lerp;
use crate::wind::Wind;
use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use rand::Rng;

/// 飛沫プールの数(TS版: PC向け増量)
const SPRAY_N: usize = 360;
/// 煙プールの数(TS版: PC向け増量)
const SMOKE_N: usize = 140;

#[derive(Resource, Default)]
pub struct FxPools {
    /// ラウンドロビン用カーソル
    pub spray_next: usize,
    pub smoke_next: usize,
    pub spray: Vec<Entity>,
    pub smoke: Vec<Entity>,
}

/// プール生成 + CommonAssets への共有ハンドル登録(砲弾の球メッシュ/マテリアルもここで作る)
pub fn spawn_fx_pools(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut common: ResMut<CommonAssets>,
    mut pools: ResMut<FxPools>,
) {
    /* ---- 飛沫(TS版 buildSpray: 32px ラジアルグラデ・size 0.85・色 0xeefaff・opacity 0.9) ---- */
    // core=不透明半径の比率(中心の小さな芯から外周へ減衰。TS版のcreateRadialGradient相当)
    let spray_img = images.add(soft_circle_image(32, 0.06));
    common.spray_mesh = meshes.add(Rectangle::new(0.85, 0.85));
    common.spray_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xee, 0xfa, 0xff).with_alpha(0.9),
        base_color_texture: Some(spray_img),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });

    /* ---- 煙(TS版 buildSmoke: 48px ラジアルグラデ・size 2.6・色 0xe8e9e6・opacity 0.85) ---- */
    let smoke_img = images.add(soft_circle_image(48, 0.05));
    common.smoke_mesh = meshes.add(Rectangle::new(2.6, 2.6));
    common.smoke_mat = materials.add(StandardMaterial {
        // TS版グラデの中心α0.7 × PointsMaterial opacity0.85 ≒ 0.6
        base_color: Color::srgb_u8(0xe8, 0xe9, 0xe6).with_alpha(0.6),
        base_color_texture: Some(smoke_img),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });

    /* ---- 砲弾(TS版 buildBalls: SphereGeometry(0.17, 8, 6)・0x1d1f22) ---- */
    common.ball_mesh = meshes.add(Sphere::new(0.17).mesh().uv(8, 6));
    common.ball_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x1d, 0x1f, 0x22),
        perceptual_roughness: 0.5,
        metallic: 0.5,
        ..default()
    });

    /* ---- プールspawn(最初は海中 y=-100 に隠す) ---- */
    for _ in 0..SPRAY_N {
        let e = commands
            .spawn((
                Mesh3d(common.spray_mesh.clone()),
                MeshMaterial3d(common.spray_mat.clone()),
                Transform::from_xyz(0.0, -100.0, 0.0),
                Visibility::Hidden,
                SprayParticle {
                    vel: Vec3::ZERO,
                    life: 0.0,
                },
                Billboard,
                NotShadowCaster,
                NotShadowReceiver,
            ))
            .id();
        pools.spray.push(e);
    }
    for _ in 0..SMOKE_N {
        let e = commands
            .spawn((
                Mesh3d(common.smoke_mesh.clone()),
                MeshMaterial3d(common.smoke_mat.clone()),
                Transform::from_xyz(0.0, -100.0, 0.0),
                Visibility::Hidden,
                SmokeParticle {
                    vel: Vec3::ZERO,
                    life: 0.0,
                },
                Billboard,
                NotShadowCaster,
                NotShadowReceiver,
            ))
            .id();
        pools.smoke.push(e);
    }
}

/// emit系イベントを消費してプールへ割り当て(ラウンドロビン)
#[allow(clippy::too_many_arguments)]
pub fn consume_fx_events(
    ship: Res<PlayerShip>,
    mut pools: ResMut<FxPools>,
    mut ev_spray: EventReader<EmitSpray>,
    mut ev_water: EventReader<EmitWaterColumn>,
    mut ev_smoke: EventReader<EmitSmoke>,
    mut sprays: Query<(&mut SprayParticle, &mut Transform, &mut Visibility), Without<SmokeParticle>>,
    mut smokes: Query<(&mut SmokeParticle, &mut Transform, &mut Visibility), Without<SprayParticle>>,
) {
    if pools.spray.is_empty() || pools.smoke.is_empty() {
        return;
    }
    let mut rng = rand::thread_rng();

    /* ---- TS版 emitSpray(船首の波しぶき) ---- */
    for ev in ev_spray.read() {
        let (s, c) = (ev.s, ev.c);
        for _ in 0..ev.n {
            let i = pools.spray_next;
            pools.spray_next = (pools.spray_next + 1) % pools.spray.len();
            let Ok((mut p, mut tf, mut vis)) = sprays.get_mut(pools.spray[i]) else {
                continue;
            };
            let spread = rng.gen::<f32>() - 0.5;
            tf.translation = Vec3::new(
                ev.pos.x + -c * spread * 2.6 + (rng.gen::<f32>() - 0.5) * 0.6,
                ev.pos.y + rng.gen::<f32>() * 0.4,
                ev.pos.z + s * spread * 2.6 + (rng.gen::<f32>() - 0.5) * 0.6,
            );
            // 上+横+進行方向へ飛び散る
            p.vel = Vec3::new(
                s * ship.speed * 0.6 + -c * spread * (2.5 + ev.power * 2.0) + (rng.gen::<f32>() - 0.5),
                2.2 + rng.gen::<f32>() * 2.8 * ev.power,
                c * ship.speed * 0.6 + s * spread * (2.5 + ev.power * 2.0) + (rng.gen::<f32>() - 0.5),
            );
            p.life = 0.7 + rng.gen::<f32>() * 0.7;
            *vis = Visibility::Visible;
        }
    }

    /* ---- TS版 emitWaterColumn(着弾の水柱。スプレーのプールへ直接書き込む) ---- */
    for ev in ev_water.read() {
        let n = (10.0 + ev.power * 10.0).ceil() as u32;
        for _ in 0..n {
            let i = pools.spray_next;
            pools.spray_next = (pools.spray_next + 1) % pools.spray.len();
            let Ok((mut p, mut tf, mut vis)) = sprays.get_mut(pools.spray[i]) else {
                continue;
            };
            let a = rng.gen::<f32>() * std::f32::consts::TAU;
            let r = rng.gen::<f32>() * 0.7;
            tf.translation = Vec3::new(
                ev.pos.x + a.sin() * r,
                ev.pos.y + rng.gen::<f32>() * 0.3,
                ev.pos.z + a.cos() * r,
            );
            p.vel = Vec3::new(
                a.sin() * (0.8 + rng.gen::<f32>() * 1.6),
                5.5 + rng.gen::<f32>() * 4.5 * ev.power, // 高く吹き上がる
                a.cos() * (0.8 + rng.gen::<f32>() * 1.6),
            );
            p.life = 0.9 + rng.gen::<f32>() * 0.6;
            *vis = Visibility::Visible;
        }
    }

    /* ---- TS版 emitSmoke(砲煙・煙突の煙) ---- */
    for ev in ev_smoke.read() {
        for _ in 0..ev.n {
            let i = pools.smoke_next;
            pools.smoke_next = (pools.smoke_next + 1) % pools.smoke.len();
            let Ok((mut p, mut tf, mut vis)) = smokes.get_mut(pools.smoke[i]) else {
                continue;
            };
            tf.translation = Vec3::new(
                ev.pos.x + (rng.gen::<f32>() - 0.5) * ev.spread,
                ev.pos.y + (rng.gen::<f32>() - 0.5) * ev.spread * 0.5,
                ev.pos.z + (rng.gen::<f32>() - 0.5) * ev.spread,
            );
            p.vel = Vec3::new(
                ev.vel.x + (rng.gen::<f32>() - 0.5) * 1.6,
                ev.vel.y + rng.gen::<f32>() * 0.8,
                ev.vel.z + (rng.gen::<f32>() - 0.5) * 1.6,
            );
            p.life = 1.6 + rng.gen::<f32>() * 1.4;
            tf.scale = Vec3::ONE; // 膨らみアニメをリセット
            *vis = Visibility::Visible;
        }
    }
}

/// TS版 updateSpray(重力・寿命・海面下で消滅)
pub fn update_spray(
    time: Res<Time>,
    mut query: Query<(&mut SprayParticle, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut p, mut tf, mut vis) in &mut query {
        if p.life <= 0.0 {
            continue;
        }
        p.life -= dt;
        if p.life <= 0.0 {
            tf.translation.y = -100.0;
            *vis = Visibility::Hidden;
            continue;
        }
        p.vel.y -= 7.5 * dt; // 重力(空気抵抗ぶん軽め)
        let v = p.vel;
        tf.translation += v * dt;
        if tf.translation.y < -2.0 {
            p.life = 0.0;
            tf.translation.y = -100.0;
            *vis = Visibility::Hidden;
        }
    }
}

/// TS版 updateSmoke(風に流されつつ減速して漂う・浮上0.5・寿命で消滅)
pub fn update_smoke(
    time: Res<Time>,
    wind: Res<Wind>,
    mut query: Query<(&mut SmokeParticle, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs().min(0.05);
    let wv = wind.vec();
    let k = 1.0 - (-dt * 1.2).exp();
    for (mut p, mut tf, mut vis) in &mut query {
        if p.life <= 0.0 {
            continue;
        }
        p.life -= dt;
        // 風に流されつつ減速して漂う
        p.vel.x = lerp(p.vel.x, wv.x * 0.5, k);
        p.vel.z = lerp(p.vel.z, wv.y * 0.5, k);
        p.vel.y *= (-dt * 0.8).exp();
        tf.translation.x += p.vel.x * dt;
        tf.translation.y += (p.vel.y + 0.5) * dt;
        tf.translation.z += p.vel.z * dt;
        // ゆっくり膨らむ(Points非対応のかわりにスケールで表現)
        let s = (tf.scale.x + 0.45 * dt).min(2.2);
        tf.scale = Vec3::splat(s);
        if p.life <= 0.0 {
            tf.translation.y = -100.0;
            *vis = Visibility::Hidden;
        }
    }
}

/// 全Billboardの回転をカメラ向きに合わせる(Points相当の常時正対)
pub fn billboard_particles(
    cam: Query<&Transform, (With<Camera3d>, Without<Billboard>)>,
    mut query: Query<&mut Transform, With<Billboard>>,
) {
    let Ok(cam_tf) = cam.single() else {
        return;
    };
    let rot = cam_tf.rotation;
    for mut tf in &mut query {
        tf.rotation = rot;
    }
}
