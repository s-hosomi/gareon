//! ガレオン船 — TS版 ships/galleon.ts の移植
//! (板張り・ラットライン・船尾ギャラリー等のディテール版)
//! ※全船共通の規約:ローカル -Z が船首。ワールド配置は rotate_y(heading + π)
//!
//! 座標変換の要点:
//! - THREE.ExtrudeGeometry(XY外形→rotateX(π/2)→y=2.2)は common::extrude_hull(XZ外形・Y押し出し)
//!   + Transform::from_xyz(0, 2.2-3.0, 0) で同位置になる(外形の Shape.y はそのまま z に渡す)
//! - THREE.TorusGeometry は XY 平面(Z軸まわり)、Bevy の Torus は XZ 平面(Y軸まわり)。
//!   TS の rotation.x=π/2 は Bevy では回転不要、TS の rotation.y=π/2 は Quat::from_rotation_z(π/2)、
//!   TS の回転なし(垂直トーラス)は Quat::from_rotation_x(π/2) に対応する
#![allow(dead_code)]

use crate::core::{BoatFlag, BoatLamp, LanternLight, RigGroup, SquareSail};
use crate::ships::common::{
    extrude_hull, line_segments_mesh, line_transform, poly_sail_mesh, quad_curve, square_sail_mesh,
};
use crate::ships::textures::{
    make_flag_texture, make_grating_texture, make_name_plate, make_plank_texture, make_sail_texture,
};
use bevy::math::Affine2;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::f32::consts::{FRAC_PI_2, PI};

/// 子パーツを1つスポーンする小ヘルパー
fn part(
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

/// 2点間を結ぶ細い円柱(TS版 lineCyl 相当)。共有単位円柱メッシュ+line_transform
fn line_cyl(
    commands: &mut Commands,
    parent: Entity,
    cyl: &Handle<Mesh>,
    a: Vec3,
    b: Vec3,
    r: f32,
    mat: &Handle<StandardMaterial>,
) -> Entity {
    part(commands, parent, cyl.clone(), mat.clone(), line_transform(a, b, r))
}

/// THREE.TorusGeometry(radius, tube, radialSeg, tubularSeg) 相当のメッシュ
fn torus_mesh(major: f32, minor: f32, minor_res: usize, major_res: usize) -> Mesh {
    Torus {
        minor_radius: minor,
        major_radius: major,
    }
    .mesh()
    .minor_resolution(minor_res)
    .major_resolution(major_res)
    .build()
}

/// 開放型の円錐台側面(見張り台用。THREE CylinderGeometry openEnded:true 相当)
fn open_frustum_mesh(r_top: f32, r_bottom: f32, h: f32, n: usize) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = t * 2.0 * PI;
        let (s, c) = a.sin_cos();
        positions.push([r_top * c, h * 0.5, r_top * s]);
        uvs.push([t, 0.0]);
        positions.push([r_bottom * c, -h * 0.5, r_bottom * s]);
        uvs.push([t, 1.0]);
    }
    for i in 0..n as u32 {
        let i0 = i * 2;
        indices.extend_from_slice(&[i0, i0 + 1, i0 + 2, i0 + 2, i0 + 1, i0 + 3]);
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// 横帆1枚分の定義(addSquareRig の defs)
struct RigSailDef {
    w: f32,
    h: f32,
    y_top: f32,
    bulge: f32,
    brace: bool,
}

/// マスト定義(下檣+トップマストの二段継ぎ)
struct MastDef {
    z: f32,
    base: f32,
    lower: f32,
    r_low: f32,
    top: f32,
    top_at: f32,
    top_y: f32,
}

pub fn build_galleon(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Entity {
    let boat = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();

    /* --- マテリアル群(TS版と同値) --- */
    let plank_img = images.add(make_plank_texture(false));
    let hull_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x8a, 0x6a, 0x4a),
        base_color_texture: Some(plank_img),
        perceptual_roughness: 0.82,
        // plankTex.repeat.set(0.16, 0.45)
        uv_transform: Affine2::from_scale(Vec2::new(0.16, 0.45)),
        ..default()
    });
    let dark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x23, 0x14, 0x08),
        perceptual_roughness: 0.85,
        ..default()
    });
    let deck_img = images.add(make_plank_texture(true));
    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xb5, 0x94, 0x70),
        base_color_texture: Some(deck_img),
        perceptual_roughness: 0.9,
        // deckTex.repeat.set(0.5, 0.5)
        uv_transform: Affine2::from_scale(Vec2::new(0.5, 0.5)),
        ..default()
    });
    let gold_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xc9, 0xa1, 0x4e),
        perceptual_roughness: 0.35,
        metallic: 0.55,
        ..default()
    });
    let mast_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x4f, 0x33, 0x19),
        perceptual_roughness: 0.8,
        ..default()
    });
    let rope_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x2a, 0x1d, 0x10),
        perceptual_roughness: 1.0,
        ..default()
    });
    let iron_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x1d, 0x1d, 0x22),
        perceptual_roughness: 0.5,
        metallic: 0.6,
        ..default()
    });
    let sail_img = images.add(make_sail_texture());
    let sail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xf2, 0xe8, 0xd0),
        base_color_texture: Some(sail_img),
        perceptual_roughness: 0.95,
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    // 共有メッシュ:lineCyl 用の単位円柱(半径1・高さ1・5角)
    let unit_cyl = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(5));

    /* --- 船体:ガレオン型 --- */
    // THREE.Shape の外形を約24点でサンプリング(法線が外向きになるよう逆順=左舷側から周回)
    let mut outline: Vec<Vec2> = vec![Vec2::new(0.0, -8.2)];
    outline.extend(quad_curve(Vec2::new(0.0, -8.2), Vec2::new(-2.4, -4.5), Vec2::new(-2.35, 0.0), 6));
    outline.extend(quad_curve(Vec2::new(-2.35, 0.0), Vec2::new(-2.3, 4.0), Vec2::new(-1.7, 6.6), 6));
    outline.push(Vec2::new(1.7, 6.6));
    outline.extend(quad_curve(Vec2::new(1.7, 6.6), Vec2::new(2.3, 4.0), Vec2::new(2.35, 0.0), 6));
    outline.extend(quad_curve(Vec2::new(2.35, 0.0), Vec2::new(2.4, -4.5), Vec2::new(0.0, -8.2), 6));
    outline.pop(); // 終点=始点の重複を除く

    // depth 3.0 + bevel(0.9, 0.55)。上面が y=2.2 に来るよう y=2.2-3.0 へ
    let hull_mesh = meshes.add(extrude_hull(&outline, 3.0, 0.9, 0.55));
    part(commands, boat, hull_mesh, hull_mat.clone(), Transform::from_xyz(0.0, 2.2 - 3.0, 0.0));

    // 甲板(板張り)
    let deck_mesh = meshes.add(extrude_hull(&outline, 0.12, 0.0, 0.0));
    part(
        commands,
        boat,
        deck_mesh,
        deck_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 2.26 - 0.12, 0.0),
            scale: Vec3::new(0.9, 1.0, 0.94),
            ..default()
        },
    );

    // ブルワーク(舷側の壁)とウェール(横通し板)・金帯
    let bulwark_mesh = meshes.add(torus_mesh(1.0, 0.09, 6, 48));
    part(
        commands,
        boat,
        bulwark_mesh,
        dark_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 2.6, -0.8),
            scale: Vec3::new(2.25, 1.0, 7.5),
            ..default()
        },
    );
    let strakes: [(f32, f32, &Handle<StandardMaterial>); 4] = [
        (1.95, 0.07, &dark_mat),
        (1.55, 0.05, &gold_mat),
        (1.05, 0.07, &dark_mat),
        (0.45, 0.07, &dark_mat),
    ];
    for (y, r, mt) in strakes {
        let stripe = meshes.add(torus_mesh(1.0, r, 5, 48));
        part(
            commands,
            boat,
            stripe,
            mt.clone(),
            Transform {
                translation: Vec3::new(0.0, y, -0.8),
                scale: Vec3::new(2.92, 1.0, 7.7),
                ..default()
            },
        );
    }

    /* --- 船首楼と船尾楼 --- */
    let fc = meshes.add(Cuboid::new(3.4, 1.0, 3.0));
    part(commands, boat, fc, hull_mat.clone(), Transform::from_xyz(0.0, 2.7, -6.0));
    let fc_deck = meshes.add(Cuboid::new(3.5, 0.12, 3.1));
    part(commands, boat, fc_deck, deck_mat.clone(), Transform::from_xyz(0.0, 3.26, -6.0));

    let qd = meshes.add(Cuboid::new(4.2, 1.3, 4.2));
    part(commands, boat, qd, hull_mat.clone(), Transform::from_xyz(0.0, 2.85, 4.8));
    let qd_deck = meshes.add(Cuboid::new(4.3, 0.12, 4.3));
    part(commands, boat, qd_deck, deck_mat.clone(), Transform::from_xyz(0.0, 3.56, 4.8));
    let poop = meshes.add(Cuboid::new(3.6, 1.0, 2.4));
    part(commands, boat, poop, hull_mat.clone(), Transform::from_xyz(0.0, 4.0, 5.9));
    let poop_deck = meshes.add(Cuboid::new(3.7, 0.1, 2.5));
    part(commands, boat, poop_deck, deck_mat.clone(), Transform::from_xyz(0.0, 4.55, 5.9));

    // 手すり(船首楼の後縁・船尾楼の前縁)
    for (ry, rz, rw) in [(3.85_f32, -4.55_f32, 3.4_f32), (4.15, 2.72, 4.2)] {
        let rail = meshes.add(Cuboid::new(rw, 0.06, 0.09));
        part(commands, boat, rail, mast_mat.clone(), Transform::from_xyz(0.0, ry, rz));
        for i in 0..5 {
            let px = -rw / 2.0 + 0.2 + (i as f32 * (rw - 0.4)) / 4.0;
            line_cyl(
                commands,
                boat,
                &unit_cyl,
                Vec3::new(px, ry - 0.55, rz),
                Vec3::new(px, ry, rz),
                0.025,
                &mast_mat,
            );
        }
    }

    /* --- 船尾ギャラリー(二段の窓・金装飾・船名板) --- */
    let gallery = meshes.add(Cuboid::new(3.5, 2.6, 0.5));
    part(commands, boat, gallery, dark_mat.clone(), Transform::from_xyz(0.0, 3.1, 6.95));
    for gy in [4.45_f32, 3.05, 1.85] {
        let trim = meshes.add(Cuboid::new(3.7, 0.13, 0.6));
        part(commands, boat, trim, gold_mat.clone(), Transform::from_xyz(0.0, gy, 6.95));
    }
    let win_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xff, 0xc4, 0x6a),
        unlit: true,
        ..default()
    });
    let win_upper = meshes.add(Rectangle::new(0.42, 0.55));
    for wx in [-1.3_f32, -0.65, 0.0, 0.65, 1.3] {
        // 上段5窓
        part(commands, boat, win_upper.clone(), win_mat.clone(), Transform::from_xyz(wx, 3.75, 7.22));
    }
    let win_lower = meshes.add(Rectangle::new(0.55, 0.62));
    for wx in [-0.95_f32, 0.0, 0.95] {
        // 下段3窓
        part(commands, boat, win_lower.clone(), win_mat.clone(), Transform::from_xyz(wx, 2.45, 7.22));
    }
    // 金の彫刻飾り
    let orn_mesh = meshes.add(Sphere::new(0.075).mesh().uv(6, 5));
    for wx in [-1.6_f32, -0.8, 0.0, 0.8, 1.6] {
        part(commands, boat, orn_mesh.clone(), gold_mat.clone(), Transform::from_xyz(wx, 4.45, 7.24));
    }
    // 船名板
    let plate_img = images.add(make_name_plate());
    let plate_mat = materials.add(StandardMaterial {
        base_color_texture: Some(plate_img),
        unlit: true,
        ..default()
    });
    let plate_mesh = meshes.add(Rectangle::new(2.1, 0.42));
    part(commands, boat, plate_mesh, plate_mat, Transform::from_xyz(0.0, 1.5, 7.28));
    // 船尾灯(夜に灯る)
    let lamp_sphere = meshes.add(Sphere::new(0.2).mesh().uv(8, 6)); // 船首像の頭とも共有
    let lamp_base_color = Color::srgb_u8(0xff, 0x9a, 0x33);
    for lx in [-1.25_f32, 1.25] {
        line_cyl(
            commands,
            boat,
            &unit_cyl,
            Vec3::new(lx, 4.6, 6.9),
            Vec3::new(lx, 5.2, 6.9),
            0.04,
            &iron_mat,
        );
        let lamp_mat = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xff, 0xd2, 0x7a),
            emissive: lamp_base_color.to_linear() * 0.25,
            ..default()
        });
        commands.spawn((
            Mesh3d(lamp_sphere.clone()),
            MeshMaterial3d(lamp_mat.clone()),
            Transform::from_xyz(lx, 5.35, 6.9),
            BoatLamp {
                mat: lamp_mat,
                color: lamp_base_color,
            },
            ChildOf(boat),
        ));
    }
    // ランタン(夜間点灯システムが intensity を駆動)
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(0xff, 0xa5, 0x4a),
            intensity: 0.0,
            range: 26.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 5.4, 6.4),
        LanternLight,
        ChildOf(boat),
    ));

    /* --- 船首:バウスプリット・船首飾り・ヘッドレール --- */
    line_cyl(commands, boat, &unit_cyl, Vec3::new(0.0, 2.9, -7.3), Vec3::new(0.0, 4.5, -12.6), 0.1, &mast_mat);
    line_cyl(commands, boat, &unit_cyl, Vec3::new(0.0, 4.5, -12.6), Vec3::new(0.0, 0.6, -8.0), 0.03, &rope_mat); // ボブステー
    let wrap_mesh = meshes.add(torus_mesh(0.16, 0.035, 5, 10));
    for gz in [-7.8_f32, -8.6] {
        // ガモニング(縛り)
        part(
            commands,
            boat,
            wrap_mesh.clone(),
            rope_mat.clone(),
            Transform {
                translation: Vec3::new(0.0, 2.9 + (gz + 7.3) * -0.3, gz),
                rotation: Quat::from_rotation_z(FRAC_PI_2),
                ..default()
            },
        );
    }
    // 金の船首像(前へ突き出す)
    let fig_mesh = meshes.add(Cone { radius: 0.22, height: 1.1 }.mesh().resolution(7));
    part(
        commands,
        boat,
        fig_mesh,
        gold_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 2.55, -8.6),
            rotation: Quat::from_rotation_x(-FRAC_PI_2),
            ..default()
        },
    );
    part(commands, boat, lamp_sphere.clone(), gold_mat.clone(), Transform::from_xyz(0.0, 2.75, -9.1));
    // ヘッドレール
    for side in [-1.0_f32, 1.0] {
        line_cyl(
            commands,
            boat,
            &unit_cyl,
            Vec3::new(side * 0.25, 2.6, -8.9),
            Vec3::new(side * 1.4, 3.2, -6.6),
            0.04,
            &mast_mat,
        );
    }

    /* --- マスト3本(下檣+トップマストの二段継ぎ) --- */
    let mut masts = [
        MastDef { z: -4.6, base: 2.2, lower: 7.5, r_low: 0.17, top: 5.6, top_at: 6.6, top_y: 0.0 }, // フォア
        MastDef { z: -0.2, base: 2.2, lower: 9.0, r_low: 0.19, top: 6.4, top_at: 8.0, top_y: 0.0 }, // メイン
        MastDef { z: 3.8, base: 3.62, lower: 6.2, r_low: 0.14, top: 4.4, top_at: 5.3, top_y: 0.0 }, // ミズン
    ];
    let ball_mesh = meshes.add(Sphere::new(0.13).mesh().uv(7, 5));
    for m in masts.iter_mut() {
        let lower_mesh = meshes.add(ConicalFrustum {
            radius_top: m.r_low * 0.8,
            radius_bottom: m.r_low,
            height: m.lower,
        }.mesh().resolution(8));
        part(commands, boat, lower_mesh, mast_mat.clone(), Transform::from_xyz(0.0, m.base + m.lower / 2.0, m.z));
        let top_mesh = meshes.add(ConicalFrustum {
            radius_top: 0.07,
            radius_bottom: 0.1,
            height: m.top,
        }.mesh().resolution(7));
        // 継ぎ目を少しずらす
        part(commands, boat, top_mesh, mast_mat.clone(), Transform::from_xyz(0.09, m.base + m.top_at + m.top / 2.0, m.z));
        m.top_y = m.base + m.top_at + m.top; // マスト頂
        let cap = meshes.add(Cuboid::new(0.34, 0.22, 0.26));
        part(commands, boat, cap, dark_mat.clone(), Transform::from_xyz(0.05, m.base + m.top_at + 0.4, m.z));
        part(commands, boat, ball_mesh.clone(), gold_mat.clone(), Transform::from_xyz(0.09, m.top_y, m.z));
        // トップ(見張り用の踊り場)
        let platform = meshes.add(ConicalFrustum {
            radius_top: 0.56,
            radius_bottom: 0.42,
            height: 0.12,
        }.mesh().resolution(9));
        part(commands, boat, platform, dark_mat.clone(), Transform::from_xyz(0.0, m.base + m.top_at - 0.2, m.z));
    }
    // 見張り台(メイントップマスト上部)— 開放円錐台+両面マテリアル
    let nest_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x4f, 0x33, 0x19),
        perceptual_roughness: 0.85,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    let nest_mesh = meshes.add(open_frustum_mesh(0.55, 0.4, 0.55, 10));
    part(commands, boat, nest_mesh, nest_mat, Transform::from_xyz(0.09, 13.4, -0.2));
    let nest_floor = meshes.add(Cylinder::new(0.4, 0.06).mesh().resolution(10));
    part(commands, boat, nest_floor, deck_mat.clone(), Transform::from_xyz(0.09, 13.15, -0.2));

    /* --- 横帆(ヤードごと回転+リフト・ブレースのロープ) --- */
    let add_square_rig = |commands: &mut Commands,
                              meshes: &mut Assets<Mesh>,
                              z_mast: f32,
                              defs: &[RigSailDef],
                              rig: RigGroup| {
        let g = commands
            .spawn((Transform::from_xyz(0.0, 0.0, z_mast), Visibility::default(), rig, ChildOf(boat)))
            .id();
        for d in defs {
            let yard = meshes.add(Cylinder::new(0.06, d.w + 0.5).mesh().resolution(6));
            part(
                commands,
                g,
                yard,
                mast_mat.clone(),
                Transform {
                    translation: Vec3::new(0.0, d.y_top, 0.0),
                    rotation: Quat::from_rotation_z(FRAC_PI_2),
                    ..default()
                },
            );
            let sail = meshes.add(square_sail_mesh(d.w, d.h, d.bulge));
            commands.spawn((
                Mesh3d(sail),
                MeshMaterial3d(sail_mat.clone()),
                Transform::from_xyz(0.0, d.y_top - d.h / 2.0 - 0.1, -0.14),
                SquareSail,
                ChildOf(g),
            ));
            // リフト(ヤード端からマスト上方へ)
            line_cyl(commands, g, &unit_cyl, Vec3::new(-d.w / 2.0, d.y_top, 0.0), Vec3::new(0.0, d.y_top + 2.0, 0.0), 0.016, &rope_mat);
            line_cyl(commands, g, &unit_cyl, Vec3::new(d.w / 2.0, d.y_top, 0.0), Vec3::new(0.0, d.y_top + 2.0, 0.0), 0.016, &rope_mat);
            // ブレース(ヤード端から後下方へ)
            if d.brace {
                line_cyl(commands, g, &unit_cyl, Vec3::new(-d.w / 2.0, d.y_top, 0.0), Vec3::new(-1.4, 3.0, 3.2), 0.016, &rope_mat);
                line_cyl(commands, g, &unit_cyl, Vec3::new(d.w / 2.0, d.y_top, 0.0), Vec3::new(1.4, 3.0, 3.2), 0.016, &rope_mat);
            }
        }
        g
    };
    add_square_rig(
        commands,
        meshes,
        -4.6,
        &[
            RigSailDef { w: 5.4, h: 3.4, y_top: 8.3, bulge: 0.85, brace: true },
            RigSailDef { w: 4.0, h: 2.6, y_top: 12.1, bulge: 0.6, brace: false },
        ],
        RigGroup::YardFore,
    );
    add_square_rig(
        commands,
        meshes,
        -0.2,
        &[
            RigSailDef { w: 6.4, h: 4.0, y_top: 9.3, bulge: 1.0, brace: true },
            RigSailDef { w: 4.6, h: 2.8, y_top: 14.1, bulge: 0.65, brace: false },
        ],
        RigGroup::YardMain,
    );

    /* --- スパンカー(ミズンの縦帆) --- */
    let spanker = commands
        .spawn((Transform::from_xyz(0.0, 0.0, 3.8), Visibility::default(), RigGroup::Spanker, ChildOf(boat)))
        .id();
    let sp_mesh = meshes.add(poly_sail_mesh(
        &[
            Vec3::new(0.0, 10.6, 0.25),
            Vec3::new(0.0, 4.3, 0.25),
            Vec3::new(0.0, 4.3, 4.5),
            Vec3::new(0.0, 9.4, 3.3),
        ],
        &[[0, 1, 2], [0, 2, 3]],
    ));
    part(commands, spanker, sp_mesh, sail_mat.clone(), Transform::default());
    line_cyl(commands, spanker, &unit_cyl, Vec3::new(0.0, 10.7, 0.2), Vec3::new(0.0, 9.5, 3.4), 0.05, &mast_mat); // ガフ
    line_cyl(commands, spanker, &unit_cyl, Vec3::new(0.0, 4.2, 0.2), Vec3::new(0.0, 4.2, 4.7), 0.06, &mast_mat); // ブーム

    /* --- ジブ(船首の三角帆×2) --- */
    let jib_group = commands
        .spawn((Transform::from_xyz(0.0, 0.0, -7.5), Visibility::default(), RigGroup::JibGroup, ChildOf(boat)))
        .id();
    let jib_defs = [
        [Vec3::new(0.0, 13.0, 2.9), Vec3::new(0.0, 4.3, -4.9), Vec3::new(0.0, 3.0, 0.3)],
        [Vec3::new(0.0, 11.0, 2.9), Vec3::new(0.0, 3.8, -2.6), Vec3::new(0.0, 2.9, 0.5)],
    ];
    for v in jib_defs {
        let jg = meshes.add(poly_sail_mesh(&v, &[[0, 1, 2]]));
        part(commands, jib_group, jg, sail_mat.clone(), Transform::default());
    }

    /* --- 索具:チャネル(支持棚)+シュラウド+ラットライン(縄ばしご) --- */
    let mut line_pts: Vec<Vec3> = Vec::new(); // 細いロープは1つのLineSegmentsにまとめて軽量化
    let channel_mesh = meshes.add(Cuboid::new(0.5, 0.07, 1.6));
    for m in &masts {
        // チャネル(シュラウドを留める舷側の棚)
        for side in [-1.0_f32, 1.0] {
            part(commands, boat, channel_mesh.clone(), dark_mat.clone(), Transform::from_xyz(side * 2.5, 2.3, m.z));
        }
        let top_y = m.base + m.top_at - 0.3;
        for side in [-1.0_f32, 1.0] {
            let mut anchors: Vec<Vec3> = Vec::new();
            let mut tops: Vec<Vec3> = Vec::new();
            for dz in [-0.65_f32, 0.0, 0.65] {
                anchors.push(Vec3::new(side * 2.6, 2.34, m.z + dz));
                tops.push(Vec3::new(side * 0.14, top_y, m.z + dz * 0.12));
            }
            // シュラウド本体(細い円柱で立体感)
            for i in 0..3 {
                line_cyl(commands, boat, &unit_cyl, anchors[i], tops[i], 0.022, &rope_mat);
            }
            // ラットライン(横桟)はラインで
            let mut fr = 0.07_f32;
            while fr < 0.72 {
                for i in 0..2 {
                    let a = anchors[i].lerp(tops[i], fr);
                    let b = anchors[i + 1].lerp(tops[i + 1], fr);
                    line_pts.push(a);
                    line_pts.push(b);
                }
                fr += 0.075;
            }
        }
    }
    let rat_mesh = meshes.add(line_segments_mesh(&line_pts));
    let rat_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x1d, 0x14, 0x10),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(rat_mesh),
        MeshMaterial3d(rat_mat),
        Transform::default(),
        NotShadowCaster,
        ChildOf(boat),
    ));

    // ステー(マスト間・船首)
    line_cyl(commands, boat, &unit_cyl, Vec3::new(0.0, masts[0].top_y, -4.6), Vec3::new(0.0, 4.5, -12.5), 0.03, &rope_mat);
    line_cyl(commands, boat, &unit_cyl, Vec3::new(0.0, masts[1].top_y, -0.2), Vec3::new(0.0, masts[0].top_y - 0.6, -4.6), 0.03, &rope_mat);
    line_cyl(commands, boat, &unit_cyl, Vec3::new(0.0, masts[2].top_y, 3.8), Vec3::new(0.0, masts[1].top_y - 2.0, -0.2), 0.03, &rope_mat);

    /* --- 大砲(砲門の蓋板付き・片舷5門) --- */
    let port_mesh = meshes.add(Cuboid::new(0.06, 0.62, 0.62));
    let barrel_mesh = meshes.add(ConicalFrustum {
        radius_top: 0.12,
        radius_bottom: 0.16,
        height: 1.5,
    }.mesh().resolution(7));
    let muzzle_mesh = meshes.add(torus_mesh(0.13, 0.03, 5, 8));
    for side in [-1.0_f32, 1.0] {
        for cz in [-3.4_f32, -1.7, 0.0, 1.7, 3.4] {
            let hx = 2.55 - 0.012 * cz * cz;
            part(commands, boat, port_mesh.clone(), dark_mat.clone(), Transform::from_xyz(side * (hx + 0.16), 1.45, cz));
            part(
                commands,
                boat,
                barrel_mesh.clone(),
                iron_mat.clone(),
                Transform {
                    translation: Vec3::new(side * hx, 1.45, cz),
                    rotation: Quat::from_rotation_z(FRAC_PI_2),
                    ..default()
                },
            );
            part(
                commands,
                boat,
                muzzle_mesh.clone(),
                iron_mat.clone(),
                Transform {
                    translation: Vec3::new(side * (hx + 0.72), 1.45, cz),
                    rotation: Quat::from_rotation_z(FRAC_PI_2),
                    ..default()
                },
            );
        }
    }

    /* --- 甲板の小物:操舵輪・キャプスタン・ハッチ・樽・錨 --- */
    // 操舵輪(クォーターデッキ)
    let wheel = commands
        .spawn((Transform::from_xyz(0.0, 4.3, 2.4), Visibility::default(), ChildOf(boat)))
        .id();
    let rim_mesh = meshes.add(torus_mesh(0.48, 0.045, 6, 14));
    part(
        commands,
        wheel,
        rim_mesh,
        mast_mat.clone(),
        Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
    );
    let spoke_mesh = meshes.add(Cylinder::new(0.028, 1.3).mesh().resolution(5));
    for a in [0.0_f32, PI / 3.0, 2.0 * PI / 3.0] {
        part(commands, wheel, spoke_mesh.clone(), mast_mat.clone(), Transform::from_rotation(Quat::from_rotation_z(a)));
    }
    let hub_mesh = meshes.add(Sphere::new(0.09).mesh().uv(7, 5));
    part(commands, wheel, hub_mesh, gold_mat.clone(), Transform::default());
    let pedestal = meshes.add(Cuboid::new(0.2, 0.7, 0.34));
    part(commands, boat, pedestal, dark_mat.clone(), Transform::from_xyz(0.0, 3.95, 2.55));

    // キャプスタン(主甲板の巻き上げ機)
    let capstan = meshes.add(ConicalFrustum {
        radius_top: 0.26,
        radius_bottom: 0.4,
        height: 0.6,
    }.mesh().resolution(9));
    part(commands, boat, capstan, mast_mat.clone(), Transform::from_xyz(0.0, 2.62, 1.6));
    let bar_mesh = meshes.add(Cylinder::new(0.03, 1.5).mesh().resolution(5));
    for a in [0.0_f32, FRAC_PI_2] {
        // THREE Euler XYZ順: rotation.z=π/2, rotation.y=a
        part(
            commands,
            boat,
            bar_mesh.clone(),
            mast_mat.clone(),
            Transform {
                translation: Vec3::new(0.0, 2.88, 1.6),
                rotation: Quat::from_euler(EulerRot::XYZ, 0.0, a, FRAC_PI_2),
                ..default()
            },
        );
    }

    // ハッチ(格子蓋)
    let hatch_base = meshes.add(Cuboid::new(1.5, 0.18, 2.0));
    part(commands, boat, hatch_base, dark_mat.clone(), Transform::from_xyz(0.0, 2.4, -2.4));
    let grate_img = images.add(make_grating_texture());
    let grate_mat = materials.add(StandardMaterial {
        base_color_texture: Some(grate_img),
        perceptual_roughness: 0.9,
        ..default()
    });
    let grate_mesh = meshes.add(Rectangle::new(1.4, 1.9));
    part(
        commands,
        boat,
        grate_mesh,
        grate_mat,
        Transform {
            translation: Vec3::new(0.0, 2.5, -2.4),
            rotation: Quat::from_rotation_x(-FRAC_PI_2),
            ..default()
        },
    );

    // 樽
    let barrel_body = meshes.add(ConicalFrustum {
        radius_top: 0.3,
        radius_bottom: 0.25,
        height: 0.62,
    }.mesh().resolution(9));
    let ring_mesh = meshes.add(torus_mesh(0.295, 0.018, 4, 10));
    for (bx, bz) in [(1.25_f32, 0.5_f32), (1.55, 1.25), (-1.35, -3.1)] {
        part(commands, boat, barrel_body.clone(), mast_mat.clone(), Transform::from_xyz(bx, 2.63, bz));
        for ry in [0.18_f32, -0.16] {
            part(commands, boat, ring_mesh.clone(), iron_mat.clone(), Transform::from_xyz(bx, 2.63 + ry, bz));
        }
    }

    // 錨(両舷の船首)
    let stock_mesh = meshes.add(Cuboid::new(0.75, 0.07, 0.07));
    let fluke_mesh = meshes.add(Cone { radius: 0.12, height: 0.3 }.mesh().resolution(4));
    for side in [-1.0_f32, 1.0] {
        let anc = commands
            .spawn((
                Transform {
                    translation: Vec3::new(side * 2.5, 2.1, -5.4),
                    rotation: Quat::from_rotation_z(side * 0.16),
                    ..default()
                },
                Visibility::default(),
                ChildOf(boat),
            ))
            .id();
        line_cyl(commands, anc, &unit_cyl, Vec3::ZERO, Vec3::new(0.0, -1.3, 0.0), 0.05, &iron_mat); // シャンク
        part(commands, anc, stock_mesh.clone(), iron_mat.clone(), Transform::from_xyz(0.0, -0.1, 0.0));
        line_cyl(commands, anc, &unit_cyl, Vec3::new(0.0, -1.3, 0.0), Vec3::new(0.42, -0.85, 0.0), 0.045, &iron_mat); // 腕
        line_cyl(commands, anc, &unit_cyl, Vec3::new(0.0, -1.3, 0.0), Vec3::new(-0.42, -0.85, 0.0), 0.045, &iron_mat);
        part(commands, anc, fluke_mesh.clone(), iron_mat.clone(), Transform::from_xyz(0.42, -0.78, 0.0));
        part(commands, anc, fluke_mesh.clone(), iron_mat.clone(), Transform::from_xyz(-0.42, -0.78, 0.0));
    }

    /* --- 舵 --- */
    let rudder = meshes.add(Cuboid::new(0.14, 1.8, 0.8));
    part(commands, boat, rudder, dark_mat.clone(), Transform::from_xyz(0.0, 0.2, 7.0));

    /* --- 骸骨旗(メインマスト頂) --- */
    line_cyl(commands, boat, &unit_cyl, Vec3::new(0.09, 16.6, -0.2), Vec3::new(0.09, 17.8, -0.2), 0.035, &mast_mat);
    // 旗はポール側を原点にして +X に伸ばす(なびきアニメの回転軸)
    let flag_mesh = meshes.add(Mesh::from(Rectangle::new(1.8, 1.1)).translated_by(Vec3::new(0.9, 0.0, 0.0)));
    let flag_img = images.add(make_flag_texture());
    let flag_mat = materials.add(StandardMaterial {
        base_color_texture: Some(flag_img),
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(flag_mesh),
        MeshMaterial3d(flag_mat),
        Transform::from_xyz(0.09, 17.3, -0.2),
        BoatFlag,
        ChildOf(boat),
    ));

    boat
}
