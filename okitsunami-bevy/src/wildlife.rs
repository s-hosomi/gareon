//! 生き物:海鳥・イルカ・水平線の船影 — TS版 wildlife.ts の移植
#![allow(dead_code)]

use crate::core::*;
use crate::util::{lerp, sstep};
use crate::waves::{sea_height, WaveState};
use crate::wind::Wind;
use crate::world::WorldState;
use bevy::prelude::*;
use rand::Rng;
use std::f32::consts::{FRAC_PI_2, PI};

/// イルカの群れ状態(TS版 wl.dolphinActive / dolphinT / dolphinLife / dolphinSide)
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
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = rand::thread_rng();

    // --- 海鳥 ---
    // MeshBasicMaterial 相当(unlit の淡色)
    let bird_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xdf, 0xe6, 0xec),
        unlit: true,
        ..default()
    });
    // 翼は両面描画(THREE.DoubleSide)
    let wing_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xdf, 0xe6, 0xec),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let body_mesh = meshes.add(Cone::new(0.09, 0.55).mesh().resolution(5));
    // PlaneGeometry(1.05, 0.32) を rotateX(-π/2) して水平に寝かせ、
    // 翼の付け根(胴体中心)が回転軸になるよう ±0.55 ずらしておく
    let wing_base = Mesh::from(Rectangle::new(1.05, 0.32))
        .rotated_by(Quat::from_rotation_x(-FRAC_PI_2));
    let wing_l_mesh = meshes.add(wing_base.clone().translated_by(Vec3::new(-0.55, 0.0, 0.0)));
    let wing_r_mesh = meshes.add(wing_base.translated_by(Vec3::new(0.55, 0.0, 0.0)));
    for _ in 0..5 {
        commands
            .spawn((
                Bird {
                    ang: rng.gen::<f32>() * PI * 2.0,
                    spd: 0.45 + rng.gen::<f32>() * 0.35,
                    r: 11.0 + rng.gen::<f32>() * 13.0,
                    hgt: 13.0 + rng.gen::<f32>() * 11.0,
                    ph: rng.gen::<f32>() * 10.0,
                    ox: (rng.gen::<f32>() - 0.5) * 30.0,
                    oz: (rng.gen::<f32>() - 0.5) * 30.0,
                },
                Transform::default(),
                Visibility::default(),
            ))
            .with_children(|p| {
                // 胴体(先端を船首方向 -Z に向ける)
                p.spawn((
                    Mesh3d(body_mesh.clone()),
                    MeshMaterial3d(bird_mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                ));
                // 左右の翼(rotation.z で羽ばたく)
                p.spawn((
                    BirdWing { left: true },
                    Mesh3d(wing_l_mesh.clone()),
                    MeshMaterial3d(wing_mat.clone()),
                    Transform::default(),
                ));
                p.spawn((
                    BirdWing { left: false },
                    Mesh3d(wing_r_mesh.clone()),
                    MeshMaterial3d(wing_mat.clone()),
                    Transform::default(),
                ));
            });
    }

    // --- イルカの群れ(待機:呼ばれたら船と並走) ---
    let dol_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x5d, 0x68, 0x73),
        perceptual_roughness: 0.5,
        ..default()
    });
    // CylinderGeometry(0.07, 0.24, 1.3, 8) = 上0.07/下0.24 の円錐台
    let dol_body = meshes.add(ConicalFrustum { radius_top: 0.07, radius_bottom: 0.24, height: 1.3 }.mesh().resolution(8));
    let dol_nose = meshes.add(Cone::new(0.23, 0.55).mesh().resolution(8));
    let dol_fin = meshes.add(Cone::new(0.09, 0.34).mesh().resolution(5));
    let dol_fluke = meshes.add(Cuboid::new(0.5, 0.04, 0.2));
    for i in 0..4 {
        commands
            .spawn((
                Dolphin {
                    lateral: 4.5 + i as f32 * 1.15,
                    ahead: 3.0 - i as f32 * 2.3,
                    ph: i as f32 * 1.45,
                },
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|p| {
                // 胴体(細い方=尾を +Z、太い方を船首側 -Z へ)
                p.spawn((
                    Mesh3d(dol_body.clone()),
                    MeshMaterial3d(dol_mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                ));
                // 鼻先
                p.spawn((
                    Mesh3d(dol_nose.clone()),
                    MeshMaterial3d(dol_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, -0.9)
                        .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
                ));
                // 背びれ
                p.spawn((
                    Mesh3d(dol_fin.clone()),
                    MeshMaterial3d(dol_mat.clone()),
                    Transform::from_xyz(0.0, 0.27, -0.1)
                        .with_rotation(Quat::from_rotation_x(0.5)),
                ));
                // 尾びれ
                p.spawn((
                    Mesh3d(dol_fluke.clone()),
                    MeshMaterial3d(dol_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.72),
                ));
            });
    }

    // --- 水平線の船影 ---
    let sil_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x2a, 0x33, 0x40),
        unlit: true,
        ..default()
    });
    let sail_mat_d = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x49, 0x54, 0x5f),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let lamp_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xff, 0xb4, 0x5e),
        unlit: true,
        ..default()
    });
    let hull_mesh = meshes.add(Cuboid::new(2.2, 2.0, 14.0));
    let mast_mesh = meshes.add(Cuboid::new(0.2, 11.0, 0.2));
    let sail_mesh = meshes.add(Rectangle::new(4.4, 6.5));
    let lamp_mesh = meshes.add(Sphere::new(0.35).mesh().uv(6, 5));
    for _ in 0..2 {
        commands
            .spawn((
                DistantShip { heading: rng.gen::<f32>() * PI * 2.0 },
                Transform::from_xyz(
                    (rng.gen::<f32>() - 0.5) * 600.0,
                    0.0,
                    (rng.gen::<f32>() - 0.5) * 600.0,
                ),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(hull_mesh.clone()),
                    MeshMaterial3d(sil_mat.clone()),
                    Transform::from_xyz(0.0, 1.0, 0.0),
                ));
                for mz in [-4.0f32, 0.0, 4.0] {
                    p.spawn((
                        Mesh3d(mast_mesh.clone()),
                        MeshMaterial3d(sil_mat.clone()),
                        Transform::from_xyz(0.0, 7.0, mz),
                    ));
                    p.spawn((
                        Mesh3d(sail_mesh.clone()),
                        MeshMaterial3d(sail_mat_d.clone()),
                        Transform::from_xyz(0.0, 7.5, mz),
                    ));
                }
                // 夜の舷灯
                p.spawn((
                    DistantShipLamp,
                    Mesh3d(lamp_mesh.clone()),
                    MeshMaterial3d(lamp_mat.clone()),
                    Transform::from_xyz(0.0, 3.4, 6.8),
                    Visibility::Hidden,
                ));
            });
    }
}

/// 遠ざかった/近づきすぎた船影を別の方角に出し直す
fn respawn_distant_ship(ship: &PlayerShip, ds: &mut DistantShip, tr: &mut Transform, rng: &mut impl Rng) {
    let bearing = ship.heading + (rng.gen::<f32>() - 0.5) * 2.4;
    let dist = 340.0 + rng.gen::<f32>() * 80.0;
    tr.translation.x = ship.x + bearing.sin() * dist;
    tr.translation.z = ship.z + bearing.cos() * dist;
    ds.heading = rng.gen::<f32>() * PI * 2.0;
}

#[allow(clippy::too_many_arguments)]
pub fn update_wildlife(
    time: Res<Time>,
    ship: Res<PlayerShip>,
    waves: Res<WaveState>,
    world: Res<WorldState>,
    _wind: Res<Wind>,
    mut dolphin_state: ResMut<DolphinState>,
    mut birds: Query<(&mut Bird, &mut Transform, &mut Visibility, &Children), Without<Dolphin>>,
    mut wings: Query<(&BirdWing, &mut Transform), (Without<Bird>, Without<Dolphin>, Without<DistantShip>)>,
    mut dolphins: Query<(&Dolphin, &mut Transform, &mut Visibility), (Without<Bird>, Without<DistantShip>)>,
    mut ships: Query<(&mut DistantShip, &mut Transform, &Children), (Without<Bird>, Without<Dolphin>)>,
    mut lamps: Query<&mut Visibility, (With<DistantShipLamp>, Without<Bird>, Without<Dolphin>, Without<DistantShip>)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    let mut rng = rand::thread_rng();
    let storm = world.storminess;

    // --- 海鳥:晴れた日は船の周りを旋回、嵐が来ると去る ---
    let birds_out = storm < 0.55 && world.night < 0.6;
    for (mut bird, mut tr, mut vis, children) in birds.iter_mut() {
        bird.ang += bird.spd * dt;
        let cx = ship.x + bird.ox;
        let cz = ship.z + bird.oz;
        let tx = cx + bird.ang.cos() * bird.r;
        let tz = cz + bird.ang.sin() * bird.r;
        let target_h = if birds_out {
            bird.hgt + (t * 0.7 + bird.ph).sin() * 2.0
        } else {
            90.0 // 嵐は空高く去る
        };
        // TS版 `b.position.y || targetH`(初期値0のときは目標高度から開始)
        let cur_y = if tr.translation.y == 0.0 { target_h } else { tr.translation.y };
        tr.translation = Vec3::new(tx, lerp(cur_y, target_h, 1.0 - (-dt * 0.6).exp()), tz);
        tr.rotation = Quat::from_rotation_y(-bird.ang + PI);
        *vis = if tr.translation.y < 70.0 { Visibility::Inherited } else { Visibility::Hidden };
        // 羽ばたき(滑空を挟む)
        let glide = sstep(0.25, 0.75, (t * 0.45 + bird.ph).sin() * 0.5 + 0.5);
        let flap = (t * 7.5 + bird.ph).sin() * (0.18 + 0.42 * glide);
        for child in children.iter() {
            if let Ok((wing, mut wtr)) = wings.get_mut(child) {
                wtr.rotation = Quat::from_rotation_z(if wing.left { flap } else { -flap });
            }
        }
    }

    // --- イルカ:穏やかな昼に時々現れて並走ジャンプ ---
    if !dolphin_state.active {
        dolphin_state.timer -= dt;
        if dolphin_state.timer <= 0.0 && storm < 0.35 && world.night < 0.5 && ship.speed > 1.5 {
            dolphin_state.active = true;
            dolphin_state.life = 26.0;
            dolphin_state.side = if rng.gen::<f32>() < 0.5 { 1.0 } else { -1.0 };
            for (_, _, mut vis) in dolphins.iter_mut() {
                *vis = Visibility::Inherited;
            }
        }
    } else {
        dolphin_state.life -= dt;
        let fade_out = (dolphin_state.life / 2.5).clamp(0.0, 1.0); // 最後は潜って去る
        let s = ship.heading.sin();
        let c = ship.heading.cos();
        for (dol, mut tr, _) in dolphins.iter_mut() {
            let lat = dol.lateral * dolphin_state.side;
            let px = ship.x + s * dol.ahead + -c * lat;
            let pz = ship.z + c * dol.ahead + s * lat;
            let arc = (t * 2.3 + dol.ph).sin();
            let py = sea_height(&waves, px, pz, t) * 0.4 + arc * 1.15 - 0.5 - (1.0 - fade_out) * 2.5;
            tr.translation = Vec3::new(px, py, pz);
            // 弧に沿って体を傾ける(rotateY → rotateX の合成)
            tr.rotation = Quat::from_rotation_y(ship.heading + PI)
                * Quat::from_rotation_x((t * 2.3 + dol.ph).cos() * 0.55);
        }
        if dolphin_state.life <= 0.0 {
            dolphin_state.active = false;
            dolphin_state.timer = 55.0 + rng.gen::<f32>() * 70.0;
            for (_, _, mut vis) in dolphins.iter_mut() {
                *vis = Visibility::Hidden;
            }
        }
    }

    // --- 水平線の船影:ゆっくり航行し、遠ざかったら別の方角に現れる ---
    for (mut ds, mut tr, children) in ships.iter_mut() {
        tr.translation.x += ds.heading.sin() * 1.8 * dt;
        tr.translation.z += ds.heading.cos() * 1.8 * dt;
        tr.translation.y = sea_height(&waves, tr.translation.x, tr.translation.z, t) * 0.5;
        tr.rotation = Quat::from_rotation_y(ds.heading + PI);
        let d = (tr.translation.x - ship.x).hypot(tr.translation.z - ship.z);
        if d > 500.0 || d < 130.0 {
            respawn_distant_ship(&ship, &mut ds, &mut tr, &mut rng);
        }
        // 夜は舷灯
        for child in children.iter() {
            if let Ok(mut lvis) = lamps.get_mut(child) {
                *lvis = if world.night > 0.4 { Visibility::Inherited } else { Visibility::Hidden };
            }
        }
    }
}
