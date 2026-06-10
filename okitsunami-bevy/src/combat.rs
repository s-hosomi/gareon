//! 戦闘:砲弾プール・斉射・敵船AI・命中判定 — TS版 combat/combat.ts の移植
//!
//! 座標系の地雷:
//! - 右舷の単位ベクトルは (-cos h, sin h)。side=+1で右舷、-1で左舷
//! - 砲塔のワールド照準方位 = ship.heading + turret.rot(後部砲塔は base_rot=π を含む)
//! - 船モデルは -Z が船首なので、ローカル z=+a の点のワールド位置は pos - forward*a
#![allow(dead_code)]

use crate::core::*;
use crate::physics::sail_efficiency;
use crate::ships::common::{
    extrude_hull, line_segments_mesh, line_transform, poly_sail_mesh, quad_curve, square_sail_mesh,
};
use crate::ships::textures::{make_plank_texture, make_sail_texture};
use crate::ships::{GunDef, GunMode};
use crate::util::*;
use crate::waves::{sea_height, WaveState};
use crate::wind::Wind;
use bevy::math::Affine2;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/* --- 砲弾プール + 敵船の生成 --- */

pub fn spawn_combat(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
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
    make_warship(&mut commands, &mut meshes, &mut materials, &mut images);
    *enemy = Enemy::default();
    respawn_enemy(&mut enemy, &ship);
}

/// 子パーツを1つスポーンする小ヘルパー(ガレオンの part と同形)
fn wpart(
    commands: &mut Commands,
    parent: Entity,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) -> Entity {
    commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat), tf, ChildOf(parent)))
        .id()
}

/// 2点間を結ぶ細い円柱(マスト・索具用)。共有単位円柱+line_transform
fn wline_cyl(
    commands: &mut Commands,
    parent: Entity,
    cyl: &Handle<Mesh>,
    a: Vec3,
    b: Vec3,
    r: f32,
    mat: &Handle<StandardMaterial>,
) -> Entity {
    wpart(commands, parent, cyl.clone(), mat.clone(), line_transform(a, b, r))
}

/// THREE.TorusGeometry 相当のメッシュ(BevyのTorusはXZ平面=Y軸まわり)
fn wtorus_mesh(major: f32, minor: f32, minor_res: usize, major_res: usize) -> Mesh {
    Torus { minor_radius: minor, major_radius: major }
        .mesh()
        .minor_resolution(minor_res)
        .major_resolution(major_res)
        .build()
}

/// 敵の私掠船(パイレーツハンター)のマスト定義(下檣+トップマストの二段継ぎ)
struct WarMast {
    z: f32,
    base: f32,
    lower: f32,
    r_low: f32,
    top: f32,
    top_at: f32,
    top_y: f32,
    chan_x: f32,
    chan_y: f32,
}

/// 敵の私掠船の横帆1枚分の定義
struct WarSail {
    w: f32,
    h: f32,
    y_top: f32,
    bulge: f32,
}

/// 敵船モデル:黒い私掠船(パイレーツハンター)。
/// 押し出し船体(全長約17m・全幅約6.4m=当たり判定 halfL8.5/halfW3.2 と整合)
/// +黒い横帆3檣+赤帯ウェール+琥珀色に灯る船尾窓+片舷4門(along -4.5..+4.5, y2.6 と整合)
fn make_warship(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Entity {
    /* --- マテリアル群 --- */
    // 暗色の木肌(板張りテクスチャに黒っぽい base_color を乗せる)
    let plank_img = images.add(make_plank_texture(false));
    let hull_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x40, 0x34, 0x2a),
        base_color_texture: Some(plank_img),
        perceptual_roughness: 0.85,
        uv_transform: Affine2::from_scale(Vec2::new(0.16, 0.45)),
        ..default()
    });
    // 甲板(暗めの灰褐色の板張り)
    let deck_img = images.add(make_plank_texture(true));
    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x55, 0x49, 0x3c),
        base_color_texture: Some(deck_img),
        perceptual_roughness: 0.9,
        uv_transform: Affine2::from_scale(Vec2::new(0.5, 0.5)),
        ..default()
    });
    // 赤帯(ウェール・船尾飾り)
    let trim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x6e, 0x1f, 0x1a),
        perceptual_roughness: 0.8,
        ..default()
    });
    // ほぼ黒の部材(ブルワーク・ウェール・砲門枠)
    let black_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x14, 0x10, 0x0c),
        perceptual_roughness: 0.85,
        ..default()
    });
    // マスト・ヤード(濃い焦げ茶)
    let mast_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x33, 0x24, 0x16),
        perceptual_roughness: 0.8,
        ..default()
    });
    // 索具
    let rope_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x1a, 0x14, 0x0e),
        perceptual_roughness: 1.0,
        ..default()
    });
    // 鉄(砲身・錨)
    let iron_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x16, 0x16, 0x1a),
        perceptual_roughness: 0.5,
        metallic: 0.6,
        ..default()
    });
    // 黒帆(帆布テクスチャに暗灰を乗せて縫い目だけ残す)
    let sail_img = images.add(make_sail_texture());
    let sail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x3a, 0x3d, 0x44),
        base_color_texture: Some(sail_img),
        perceptual_roughness: 0.95,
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
    // 船尾窓(琥珀色。BoatLamp 経由で夜に emissive が上がる)
    let win_base_color = Color::srgb_u8(0xff, 0xc4, 0x6a);
    let win_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xff, 0xd2, 0x7a),
        emissive: win_base_color.to_linear() * 0.25,
        ..default()
    });

    // 共有メッシュ:索具・マスト用の単位円柱
    let unit_cyl = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(5));

    let root = commands
        .spawn((Transform::IDENTITY, Visibility::default(), EnemyRoot))
        .id();

    /* --- 船体:ガレオン型輪郭を全長17m・全幅6.4mへスケール --- */
    // (法線が外向きになるよう左舷側から周回。bow z=-8.6, transom z=+7.0)
    let mut outline: Vec<Vec2> = vec![Vec2::new(0.0, -8.6)];
    outline.extend(quad_curve(Vec2::new(0.0, -8.6), Vec2::new(-2.55, -4.8), Vec2::new(-2.5, 0.0), 6));
    outline.extend(quad_curve(Vec2::new(-2.5, 0.0), Vec2::new(-2.45, 4.2), Vec2::new(-1.9, 7.0), 6));
    outline.push(Vec2::new(1.9, 7.0));
    outline.extend(quad_curve(Vec2::new(1.9, 7.0), Vec2::new(2.45, 4.2), Vec2::new(2.5, 0.0), 6));
    outline.extend(quad_curve(Vec2::new(2.5, 0.0), Vec2::new(2.55, -4.8), Vec2::new(0.0, -8.6), 6));
    outline.pop(); // 終点=始点の重複を除く

    // 乾舷高め(主甲板 y≈3.2、砲列は y2.6 で舷側から突き出る)。喫水を深めに取る
    let hull_mesh = meshes.add(extrude_hull(&outline, 3.8, 0.9, 0.55));
    wpart(commands, root, hull_mesh, hull_mat.clone(), Transform::from_xyz(0.0, 3.2 - 3.8, 0.0));

    // 甲板(板張り)
    let deck_mesh = meshes.add(extrude_hull(&outline, 0.12, 0.0, 0.0));
    wpart(
        commands,
        root,
        deck_mesh,
        deck_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 3.26 - 0.12, 0.0),
            scale: Vec3::new(0.9, 1.0, 0.94),
            ..default()
        },
    );

    // ブルワーク(舷側の壁)とウェール(赤帯1本+黒帯3本)
    let bulwark_mesh = meshes.add(wtorus_mesh(1.0, 0.09, 6, 48));
    wpart(
        commands,
        root,
        bulwark_mesh,
        black_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 3.6, -0.8),
            scale: Vec3::new(2.4, 1.0, 7.85),
            ..default()
        },
    );
    let strakes: [(f32, f32, &Handle<StandardMaterial>); 4] = [
        (2.95, 0.07, &black_mat),
        (2.05, 0.09, &trim_mat), // 赤帯
        (1.2, 0.07, &black_mat),
        (0.5, 0.07, &black_mat),
    ];
    for (y, r, mt) in strakes {
        let stripe = meshes.add(wtorus_mesh(1.0, r, 5, 48));
        wpart(
            commands,
            root,
            stripe,
            mt.clone(),
            Transform {
                translation: Vec3::new(0.0, y, -0.8),
                scale: Vec3::new(3.05, 1.0, 8.05),
                ..default()
            },
        );
    }

    /* --- 船首楼と船尾楼 --- */
    let fc = meshes.add(Cuboid::new(3.2, 0.9, 2.6));
    wpart(commands, root, fc, hull_mat.clone(), Transform::from_xyz(0.0, 3.55, -6.6));
    let fc_deck = meshes.add(Cuboid::new(3.3, 0.12, 2.7));
    wpart(commands, root, fc_deck, deck_mat.clone(), Transform::from_xyz(0.0, 4.06, -6.6));

    let qd = meshes.add(Cuboid::new(4.4, 1.3, 4.2));
    wpart(commands, root, qd, hull_mat.clone(), Transform::from_xyz(0.0, 3.85, 5.3));
    let qd_deck = meshes.add(Cuboid::new(4.5, 0.12, 4.3));
    wpart(commands, root, qd_deck, deck_mat.clone(), Transform::from_xyz(0.0, 4.56, 5.3));

    // 手すり(船尾楼の前縁+船尾のタフレール)
    for (ry, rz, rw) in [(5.06_f32, 3.25_f32, 4.4_f32), (5.06, 7.35, 4.0)] {
        let rail = meshes.add(Cuboid::new(rw, 0.06, 0.09));
        wpart(commands, root, rail, mast_mat.clone(), Transform::from_xyz(0.0, ry, rz));
        for i in 0..5 {
            let px = -rw / 2.0 + 0.2 + (i as f32 * (rw - 0.4)) / 4.0;
            wline_cyl(
                commands,
                root,
                &unit_cyl,
                Vec3::new(px, ry - 0.5, rz),
                Vec3::new(px, ry, rz),
                0.025,
                &mast_mat,
            );
        }
    }

    /* --- 船尾ギャラリー(赤帯+琥珀色に灯る窓列) --- */
    let gallery = meshes.add(Cuboid::new(4.0, 2.0, 0.5));
    wpart(commands, root, gallery, black_mat.clone(), Transform::from_xyz(0.0, 3.5, 7.45));
    for gy in [4.5_f32, 2.55] {
        let gt = meshes.add(Cuboid::new(4.2, 0.13, 0.6));
        wpart(commands, root, gt, trim_mat.clone(), Transform::from_xyz(0.0, gy, 7.45));
    }
    // 窓列5枚(BoatLamp 付き → 夜間点灯システムが emissive を駆動)
    let win_mesh = meshes.add(Rectangle::new(0.5, 0.62));
    for wx in [-1.4_f32, -0.7, 0.0, 0.7, 1.4] {
        commands.spawn((
            Mesh3d(win_mesh.clone()),
            MeshMaterial3d(win_mat.clone()),
            Transform::from_xyz(wx, 3.5, 7.73),
            BoatLamp {
                mat: win_mat.clone(),
                color: win_base_color,
            },
            ChildOf(root),
        ));
    }
    // 船尾灯2基(同じく夜に灯る)
    let lamp_sphere = meshes.add(Sphere::new(0.18).mesh().uv(8, 6));
    let lamp_base_color = Color::srgb_u8(0xff, 0x9a, 0x33);
    let lamp_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xff, 0xd2, 0x7a),
        emissive: lamp_base_color.to_linear() * 0.25,
        ..default()
    });
    for lx in [-1.5_f32, 1.5] {
        wline_cyl(
            commands,
            root,
            &unit_cyl,
            Vec3::new(lx, 4.6, 7.2),
            Vec3::new(lx, 5.2, 7.2),
            0.04,
            &iron_mat,
        );
        commands.spawn((
            Mesh3d(lamp_sphere.clone()),
            MeshMaterial3d(lamp_mat.clone()),
            Transform::from_xyz(lx, 5.35, 7.2),
            BoatLamp {
                mat: lamp_mat.clone(),
                color: lamp_base_color,
            },
            ChildOf(root),
        ));
    }
    // ランタン(夜間点灯システムが intensity を駆動)
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(0xff, 0xa5, 0x4a),
            intensity: 0.0,
            range: 24.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 5.4, 6.8),
        LanternLight,
        ChildOf(root),
    ));

    /* --- 船首:バウスプリット+ボブステー --- */
    wline_cyl(commands, root, &unit_cyl, Vec3::new(0.0, 3.6, -7.8), Vec3::new(0.0, 5.2, -13.2), 0.1, &mast_mat);
    wline_cyl(commands, root, &unit_cyl, Vec3::new(0.0, 5.2, -13.2), Vec3::new(0.0, 0.8, -8.4), 0.03, &rope_mat);
    // ガモニング(縛り)
    let wrap_mesh = meshes.add(wtorus_mesh(0.16, 0.035, 5, 10));
    wpart(
        commands,
        root,
        wrap_mesh,
        rope_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 3.75, -8.3),
            rotation: Quat::from_rotation_z(FRAC_PI_2),
            ..default()
        },
    );

    /* --- マスト3本(下檣+トップマストの二段継ぎ) --- */
    let mut masts = [
        WarMast { z: -4.8, base: 3.2, lower: 8.2, r_low: 0.18, top: 6.0, top_at: 7.2, top_y: 0.0, chan_x: 2.7, chan_y: 3.3 }, // フォア
        WarMast { z: 0.2, base: 3.2, lower: 9.2, r_low: 0.2, top: 6.0, top_at: 8.2, top_y: 0.0, chan_x: 2.7, chan_y: 3.3 }, // メイン
        WarMast { z: 5.2, base: 4.5, lower: 6.2, r_low: 0.15, top: 4.2, top_at: 5.4, top_y: 0.0, chan_x: 2.25, chan_y: 4.55 }, // ミズン
    ];
    for m in masts.iter_mut() {
        let lower_mesh = meshes.add(ConicalFrustum {
            radius_top: m.r_low * 0.8,
            radius_bottom: m.r_low,
            height: m.lower,
        }.mesh().resolution(8));
        wpart(commands, root, lower_mesh, mast_mat.clone(), Transform::from_xyz(0.0, m.base + m.lower / 2.0, m.z));
        let top_mesh = meshes.add(ConicalFrustum {
            radius_top: 0.07,
            radius_bottom: 0.1,
            height: m.top,
        }.mesh().resolution(7));
        // 継ぎ目を少しずらす
        wpart(commands, root, top_mesh, mast_mat.clone(), Transform::from_xyz(0.09, m.base + m.top_at + m.top / 2.0, m.z));
        m.top_y = m.base + m.top_at + m.top;
        let cap = meshes.add(Cuboid::new(0.34, 0.22, 0.26));
        wpart(commands, root, cap, black_mat.clone(), Transform::from_xyz(0.05, m.base + m.top_at + 0.4, m.z));
        // トップ(見張り用の踊り場)
        let platform = meshes.add(ConicalFrustum {
            radius_top: 0.52,
            radius_bottom: 0.4,
            height: 0.12,
        }.mesh().resolution(9));
        wpart(commands, root, platform, black_mat.clone(), Transform::from_xyz(0.0, m.base + m.top_at - 0.2, m.z));
    }

    /* --- 黒い横帆(ヤード+リフトのロープ付き、3檣×2段) --- */
    let rigs: [(f32, [WarSail; 2]); 3] = [
        (-4.8, [
            WarSail { w: 5.6, h: 3.4, y_top: 9.4, bulge: 0.8 },
            WarSail { w: 4.2, h: 2.6, y_top: 13.2, bulge: 0.55 },
        ]),
        (0.2, [
            WarSail { w: 6.4, h: 3.8, y_top: 10.2, bulge: 0.95 },
            WarSail { w: 4.8, h: 2.8, y_top: 14.4, bulge: 0.6 },
        ]),
        (5.2, [
            WarSail { w: 4.2, h: 2.4, y_top: 8.8, bulge: 0.6 },
            WarSail { w: 3.2, h: 1.8, y_top: 11.6, bulge: 0.45 },
        ]),
    ];
    for (mz, defs) in &rigs {
        for d in defs {
            // ヤード(帆桁)
            let yard = meshes.add(Cylinder::new(0.06, d.w + 0.5).mesh().resolution(6));
            wpart(
                commands,
                root,
                yard,
                mast_mat.clone(),
                Transform {
                    translation: Vec3::new(0.0, d.y_top, *mz),
                    rotation: Quat::from_rotation_z(FRAC_PI_2),
                    ..default()
                },
            );
            // 黒帆(膨らみあり)
            let sail = meshes.add(square_sail_mesh(d.w, d.h, d.bulge));
            wpart(commands, root, sail, sail_mat.clone(), Transform::from_xyz(0.0, d.y_top - d.h / 2.0 - 0.1, mz - 0.14));
            // リフト(ヤード端からマスト上方へ)
            wline_cyl(commands, root, &unit_cyl, Vec3::new(-d.w / 2.0, d.y_top, *mz), Vec3::new(0.0, d.y_top + 1.8, *mz), 0.016, &rope_mat);
            wline_cyl(commands, root, &unit_cyl, Vec3::new(d.w / 2.0, d.y_top, *mz), Vec3::new(0.0, d.y_top + 1.8, *mz), 0.016, &rope_mat);
        }
    }

    /* --- ジブ(船首の黒い三角帆×2) --- */
    let jib_defs = [
        [Vec3::new(0.0, 13.4, -5.4), Vec3::new(0.0, 5.2, -12.8), Vec3::new(0.0, 3.6, -7.6)],
        [Vec3::new(0.0, 11.0, -5.2), Vec3::new(0.0, 4.8, -10.4), Vec3::new(0.0, 3.4, -7.2)],
    ];
    for v in jib_defs {
        let jg = meshes.add(poly_sail_mesh(&v, &[[0, 1, 2]]));
        wpart(commands, root, jg, sail_mat.clone(), Transform::default());
    }

    /* --- 索具:チャネル+シュラウド+ラットライン --- */
    let mut line_pts: Vec<Vec3> = Vec::new();
    let channel_mesh = meshes.add(Cuboid::new(0.5, 0.07, 1.4));
    for m in &masts {
        for side in [-1.0_f32, 1.0] {
            wpart(commands, root, channel_mesh.clone(), black_mat.clone(), Transform::from_xyz(side * m.chan_x, m.chan_y, m.z));
        }
        let top_y = m.base + m.top_at - 0.3;
        for side in [-1.0_f32, 1.0] {
            let mut anchors: Vec<Vec3> = Vec::new();
            let mut tops: Vec<Vec3> = Vec::new();
            for dz in [-0.5_f32, 0.5] {
                anchors.push(Vec3::new(side * (m.chan_x + 0.1), m.chan_y + 0.04, m.z + dz));
                tops.push(Vec3::new(side * 0.14, top_y, m.z + dz * 0.12));
            }
            // シュラウド本体(細い円柱で立体感)
            for i in 0..2 {
                wline_cyl(commands, root, &unit_cyl, anchors[i], tops[i], 0.022, &rope_mat);
            }
            // ラットライン(横桟)はラインで
            let mut fr = 0.07_f32;
            while fr < 0.7 {
                let a = anchors[0].lerp(tops[0], fr);
                let b = anchors[1].lerp(tops[1], fr);
                line_pts.push(a);
                line_pts.push(b);
                fr += 0.08;
            }
        }
    }
    let rat_mesh = meshes.add(line_segments_mesh(&line_pts));
    let rat_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x12, 0x0d, 0x0a),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(rat_mesh),
        MeshMaterial3d(rat_mat),
        Transform::default(),
        NotShadowCaster,
        ChildOf(root),
    ));

    // ステー(マスト間・船首)
    wline_cyl(commands, root, &unit_cyl, Vec3::new(0.0, masts[0].top_y, -4.8), Vec3::new(0.0, 5.2, -13.1), 0.028, &rope_mat);
    wline_cyl(commands, root, &unit_cyl, Vec3::new(0.0, masts[1].top_y, 0.2), Vec3::new(0.0, masts[0].top_y - 0.8, -4.8), 0.028, &rope_mat);
    wline_cyl(commands, root, &unit_cyl, Vec3::new(0.0, masts[2].top_y, 5.2), Vec3::new(0.0, masts[1].top_y - 2.2, 0.2), 0.028, &rope_mat);

    /* --- 砲列(片舷4門。敵の砲撃位置 along -4.5..+4.5 / y2.6 と整合) --- */
    let port_mesh = meshes.add(Cuboid::new(0.06, 0.6, 0.6));
    let barrel_mesh = meshes.add(ConicalFrustum {
        radius_top: 0.13,
        radius_bottom: 0.17,
        height: 1.7,
    }.mesh().resolution(7));
    let muzzle_mesh = meshes.add(wtorus_mesh(0.14, 0.03, 5, 8));
    for side in [-1.0_f32, 1.0] {
        for cz in [-4.5_f32, -1.5, 1.5, 4.5] {
            let hx = 2.85 - 0.008 * cz * cz;
            // 砲門の枠板
            wpart(commands, root, port_mesh.clone(), black_mat.clone(), Transform::from_xyz(side * (hx + 0.1), 2.6, cz));
            // 黒い砲身(細い方が舷外へ向く)
            wpart(
                commands,
                root,
                barrel_mesh.clone(),
                iron_mat.clone(),
                Transform {
                    translation: Vec3::new(side * hx, 2.6, cz),
                    rotation: Quat::from_rotation_z(-side * FRAC_PI_2),
                    ..default()
                },
            );
            wpart(
                commands,
                root,
                muzzle_mesh.clone(),
                iron_mat.clone(),
                Transform {
                    translation: Vec3::new(side * (hx + 0.8), 2.6, cz),
                    rotation: Quat::from_rotation_z(FRAC_PI_2),
                    ..default()
                },
            );
        }
    }

    /* --- 甲板の小物:操舵輪・ハッチ・樽・錨・舵 --- */
    // 操舵輪(船尾楼)
    let wheel = commands
        .spawn((Transform::from_xyz(0.0, 5.0, 4.1), Visibility::default(), ChildOf(root)))
        .id();
    let rim_mesh = meshes.add(wtorus_mesh(0.45, 0.04, 6, 14));
    wpart(commands, wheel, rim_mesh, mast_mat.clone(), Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)));
    let spoke_mesh = meshes.add(Cylinder::new(0.025, 1.2).mesh().resolution(5));
    for a in [0.0_f32, PI / 3.0, 2.0 * PI / 3.0] {
        wpart(commands, wheel, spoke_mesh.clone(), mast_mat.clone(), Transform::from_rotation(Quat::from_rotation_z(a)));
    }
    let pedestal = meshes.add(Cuboid::new(0.18, 0.6, 0.3));
    wpart(commands, root, pedestal, black_mat.clone(), Transform::from_xyz(0.0, 4.7, 4.25));

    // ハッチ(主甲板)
    let hatch = meshes.add(Cuboid::new(1.5, 0.16, 2.0));
    wpart(commands, root, hatch, black_mat.clone(), Transform::from_xyz(0.0, 3.32, -1.6));

    // 樽2つ
    let barrel_body = meshes.add(ConicalFrustum {
        radius_top: 0.28,
        radius_bottom: 0.24,
        height: 0.58,
    }.mesh().resolution(9));
    for (bx, bz) in [(1.35_f32, 0.7_f32), (-1.4, -3.2)] {
        wpart(commands, root, barrel_body.clone(), mast_mat.clone(), Transform::from_xyz(bx, 3.6, bz));
    }

    // 錨(両舷の船首)
    let stock_mesh = meshes.add(Cuboid::new(0.7, 0.07, 0.07));
    for side in [-1.0_f32, 1.0] {
        let anc = commands
            .spawn((
                Transform {
                    translation: Vec3::new(side * 2.8, 3.0, -6.0),
                    rotation: Quat::from_rotation_z(side * 0.15),
                    ..default()
                },
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        wline_cyl(commands, anc, &unit_cyl, Vec3::ZERO, Vec3::new(0.0, -1.2, 0.0), 0.05, &iron_mat); // シャンク
        wpart(commands, anc, stock_mesh.clone(), iron_mat.clone(), Transform::from_xyz(0.0, -0.12, 0.0));
        wline_cyl(commands, anc, &unit_cyl, Vec3::new(0.0, -1.2, 0.0), Vec3::new(0.4, -0.75, 0.0), 0.045, &iron_mat); // 腕
        wline_cyl(commands, anc, &unit_cyl, Vec3::new(0.0, -1.2, 0.0), Vec3::new(-0.4, -0.75, 0.0), 0.045, &iron_mat);
    }

    // 舵
    let rudder = meshes.add(Cuboid::new(0.14, 1.8, 0.8));
    wpart(commands, root, rudder, black_mat.clone(), Transform::from_xyz(0.0, 0.5, 7.7));

    /* --- 赤い大旗(メインマスト頂。update_enemy が rotation.y を毎フレーム書く) --- */
    wline_cyl(commands, root, &unit_cyl, Vec3::new(0.09, masts[1].top_y, 0.2), Vec3::new(0.09, masts[1].top_y + 1.5, 0.2), 0.035, &mast_mat);
    // ポール側を原点にして +X に伸ばす(回転はワールド向きで上書きされるため translation のみで構成)
    let flag_mesh = meshes.add(Mesh::from(Rectangle::new(2.2, 1.3)).translated_by(Vec3::new(1.1, 0.0, 0.0)));
    commands.spawn((
        Mesh3d(flag_mesh),
        MeshMaterial3d(flag_mat),
        Transform::from_xyz(0.0, masts[1].top_y + 0.9, 0.2),
        EnemyFlag,
        ChildOf(root),
    ));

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
