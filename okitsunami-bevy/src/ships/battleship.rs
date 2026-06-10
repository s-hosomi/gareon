//! 戦艦(弩級戦艦スタイル・主砲塔は独立射撃)— TS版 ships/battleship.ts の移植
//! 砲塔のワールド照準方位 = ship.heading + turret.rot(後部砲塔は base_rot=π)
#![allow(dead_code)]

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::Affine2;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::Face;

use crate::core::{BoatFlag, BoatLamp, LanternLight, Turret};
use crate::ships::common::{extrude_hull, line_segments_mesh, quad_curve};
use crate::ships::textures::{
    make_ensign_texture, make_plank_texture, make_steel_texture, make_window_strip,
};

/* ---------- 補助 ---------- */

/// 船体平面形(THREE.Shape 相当)。x=ビーム方向、y(→ワールドz)=船首尾方向(船首=-13.0, 船尾=+12.6)。
/// curve_n はベジェ区間の分割数(船体押し出し=12、手すり=30:THREE の curveSegments / getPoints に対応)
fn hull_outline(curve_n: usize) -> Vec<Vec2> {
    let mut pts = vec![Vec2::new(0.0, -13.0)];
    pts.extend(quad_curve(
        Vec2::new(0.0, -13.0),
        Vec2::new(1.9, -9.5),
        Vec2::new(2.5, -3.5),
        curve_n,
    ));
    pts.push(Vec2::new(2.5, 8.5));
    pts.extend(quad_curve(
        Vec2::new(2.5, 8.5),
        Vec2::new(2.45, 11.6),
        Vec2::new(1.5, 12.6),
        curve_n,
    ));
    pts.push(Vec2::new(-1.5, 12.6));
    pts.extend(quad_curve(
        Vec2::new(-1.5, 12.6),
        Vec2::new(-2.45, 11.6),
        Vec2::new(-2.5, 8.5),
        curve_n,
    ));
    pts.push(Vec2::new(-2.5, -3.5));
    pts.extend(quad_curve(
        Vec2::new(-2.5, -3.5),
        Vec2::new(-1.9, -9.5),
        Vec2::new(0.0, -13.0),
        curve_n,
    ));
    pts.pop(); // 終点=始点の重複を除去
    pts.reverse(); // extrude_hull の上面キャップが +Y を向く巻き順へ
    pts
}

/// 上半球メッシュ(THREE.SphereGeometry(r, nx, ny, 0, 2π, 0, π/2) 相当。キノコ型通風筒の傘)
fn hemisphere_mesh(r: f32, nx: usize, ny: usize) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    for iy in 0..=ny {
        let theta = iy as f32 / ny as f32 * FRAC_PI_2;
        for ix in 0..=nx {
            let phi = ix as f32 / nx as f32 * (PI * 2.0);
            let p = Vec3::new(theta.sin() * phi.cos(), theta.cos(), theta.sin() * phi.sin());
            positions.push((p * r).to_array());
            normals.push(p.to_array());
            uvs.push([ix as f32 / nx as f32, iy as f32 / ny as f32]);
        }
    }
    let stride = (nx + 1) as u32;
    let mut indices: Vec<u32> = Vec::new();
    for iy in 0..ny as u32 {
        for ix in 0..nx as u32 {
            let a = iy * stride + ix;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// メッシュ+マテリアル+Transform の子エンティティを生やす汎用ヘルパー
fn add_mesh(
    commands: &mut Commands,
    parent: Entity,
    mesh: Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    tf: Transform,
) -> Entity {
    commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat.clone()), tf, ChildOf(parent)))
        .id()
}

/// TS版 box() ヘルパー相当(回転なし)
#[allow(clippy::too_many_arguments)]
fn add_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    parent: Entity,
    w: f32,
    h: f32,
    d: f32,
    x: f32,
    y: f32,
    z: f32,
    mat: &Handle<StandardMaterial>,
) -> Entity {
    add_mesh(
        commands,
        parent,
        meshes.add(Cuboid::new(w, h, d)),
        mat,
        Transform::from_xyz(x, y, z),
    )
}

/// TS版 cyl() ヘルパー相当。CylinderGeometry(r1=上半径, r2=下半径, h, seg)、回転は Euler XYZ 順
#[allow(clippy::too_many_arguments)]
fn add_cyl(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    parent: Entity,
    r1: f32,
    r2: f32,
    h: f32,
    seg: u32,
    x: f32,
    y: f32,
    z: f32,
    rx: f32,
    rz: f32,
    mat: &Handle<StandardMaterial>,
) -> Entity {
    let mesh = meshes.add(
        ConicalFrustum {
            radius_top: r1,
            radius_bottom: r2,
            height: h,
        }
        .mesh()
        .resolution(seg)
        .build(),
    );
    add_mesh(
        commands,
        parent,
        mesh,
        mat,
        Transform {
            translation: Vec3::new(x, y, z),
            rotation: Quat::from_euler(EulerRot::XYZ, rx, 0.0, rz),
            ..default()
        },
    )
}

/// LineSegments 相当(unlit ライン・影なし)
fn add_lines(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    parent: Entity,
    pts: &[Vec3],
    color: Color,
) {
    let mat = materials.add(StandardMaterial {
        base_color: color,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(line_segments_mesh(pts))),
        MeshMaterial3d(mat),
        Transform::default(),
        NotShadowCaster,
        ChildOf(parent),
    ));
}

/* ---------- 本体 ---------- */

pub fn build_battleship(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Entity {
    let root = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();

    /* --- マテリアル --- */
    let steel_tex = images.add(make_steel_texture(false));
    let hull_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x9a, 0xa0, 0xa6),
        base_color_texture: Some(steel_tex),
        perceptual_roughness: 0.62,
        metallic: 0.3,
        uv_transform: Affine2::from_scale(Vec2::new(2.4, 1.0)), // steelTex.repeat.set(2.4, 1)
        ..default()
    });
    let grey_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x76, 0x7c, 0x82),
        perceptual_roughness: 0.65,
        metallic: 0.3,
        ..default()
    });
    let dark_grey = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x4a, 0x50, 0x56),
        perceptual_roughness: 0.6,
        metallic: 0.4,
        ..default()
    });
    let black_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x16, 0x18, 0x1c),
        perceptual_roughness: 0.5,
        metallic: 0.5,
        ..default()
    });
    let red_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x7e, 0x2a, 0x20),
        perceptual_roughness: 0.8,
        ..default()
    });
    // 木甲板(戦艦の甲板は木張り)
    let deck_tex = images.add(make_plank_texture(true));
    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xb8, 0xa9, 0x8c),
        base_color_texture: Some(deck_tex),
        perceptual_roughness: 0.92,
        uv_transform: Affine2::from_scale(Vec2::new(0.6, 0.6)), // deckTex.repeat.set(0.6, 0.6)
        ..default()
    });

    /* --- 船体 --- */
    // THREE版: XY平面のShape→ExtrudeGeometry(depth3.2, bevel0.8/0.45)→rotateX(π/2)→position.y=2.4。
    // extrude_hull は y=0..depth に作るので、上面が y=2.4 になるよう y = 2.4-3.2 だけ下げる。
    let outline = hull_outline(12);
    add_mesh(
        commands,
        root,
        meshes.add(extrude_hull(&outline, 3.2, 0.8, 0.45)),
        &hull_mat,
        Transform::from_xyz(0.0, 2.4 - 3.2, 0.0),
    );

    // 喫水線の赤帯(depth0.5・ベベル無し・scale(1.06,1,1.02)・上面y=0.35)
    add_mesh(
        commands,
        root,
        meshes.add(extrude_hull(&outline, 0.5, 0.0, 0.0)),
        &red_mat,
        Transform {
            translation: Vec3::new(0.0, 0.35 - 0.5, 0.0),
            scale: Vec3::new(1.06, 1.0, 1.02),
            ..default()
        },
    );

    // 舷窓列(両舷の細長い帯)
    let ph_tex = images.add(make_steel_texture(true));
    let ph_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0x9a, 0xa0, 0xa6),
        base_color_texture: Some(ph_tex),
        perceptual_roughness: 0.62,
        uv_transform: Affine2::from_scale(Vec2::new(1.6, 1.0)), // phTex.repeat.set(1.6, 1)
        ..default()
    });
    for side in [-1.0f32, 1.0] {
        add_mesh(
            commands,
            root,
            meshes.add(Rectangle::new(17.0, 1.5)),
            &ph_mat,
            Transform {
                translation: Vec3::new(side * 2.53, 1.9, 1.8),
                rotation: Quat::from_rotation_y(side * FRAC_PI_2),
                ..default()
            },
        );
    }

    // 木甲板(depth0.12・scale(0.93,1,0.96)・上面y=2.55)
    add_mesh(
        commands,
        root,
        meshes.add(extrude_hull(&outline, 0.12, 0.0, 0.0)),
        &deck_mat,
        Transform {
            translation: Vec3::new(0.0, 2.55 - 0.12, 0.0),
            scale: Vec3::new(0.93, 1.0, 0.96),
            ..default()
        },
    );

    // 艦首:波切り・防波板・錨
    add_mesh(
        commands,
        root,
        meshes.add(Cuboid::new(0.3, 2.8, 1.6)),
        &grey_mat,
        Transform {
            translation: Vec3::new(0.0, 1.7, -12.6),
            rotation: Quat::from_rotation_x(0.35),
            ..default()
        },
    );
    // 防波板(ハの字)
    add_mesh(
        commands,
        root,
        meshes.add(Cuboid::new(3.2, 0.45, 0.14)),
        &grey_mat,
        Transform {
            translation: Vec3::new(0.0, 2.9, -9.2),
            rotation: Quat::from_rotation_x(-0.4),
            ..default()
        },
    );
    for side in [-1.0f32, 1.0] {
        // 錨
        add_mesh(
            commands,
            root,
            meshes.add(Cuboid::new(0.45, 0.85, 0.14)),
            &black_mat,
            Transform {
                translation: Vec3::new(side * 1.45, 2.1, -11.2),
                rotation: Quat::from_rotation_z(side * 0.12),
                ..default()
            },
        );
        // 錨鎖(甲板の上を走る)
        let mut chain_pts: Vec<Vec3> = Vec::new();
        for i in 0..6 {
            let i = i as f32;
            chain_pts.push(Vec3::new(side * (1.0 - i * 0.12), 2.66, -10.6 + i * 0.55));
            chain_pts.push(Vec3::new(
                side * (1.0 - (i + 1.0) * 0.12),
                2.66,
                -10.6 + (i + 1.0) * 0.55,
            ));
        }
        add_lines(
            commands,
            meshes,
            materials,
            root,
            &chain_pts,
            Color::srgb_u8(0x20, 0x24, 0x28),
        );
    }

    /* --- 艦橋(段々の塔+ウイング+窓) --- */
    add_box(commands, meshes, root, 4.2, 1.5, 6.0, 0.0, 3.4, -1.0, &grey_mat);
    add_box(commands, meshes, root, 3.4, 1.3, 4.0, 0.0, 4.8, -1.4, &grey_mat);
    add_box(commands, meshes, root, 2.6, 1.2, 2.6, 0.0, 6.0, -1.8, &grey_mat);
    let win_tex = images.add(make_window_strip(8, None));
    let win_base = Color::srgb_u8(0xff, 0xb4, 0x5e);
    let win_mat = materials.add(StandardMaterial {
        base_color_texture: Some(win_tex.clone()),
        emissive: win_base.to_linear() * 0.25,
        emissive_texture: Some(win_tex),
        perceptual_roughness: 0.7,
        ..default()
    });
    let bridge = add_box(commands, meshes, root, 2.8, 0.9, 2.2, 0.0, 7.1, -2.0, &win_mat);
    commands.entity(bridge).insert(BoatLamp {
        mat: win_mat.clone(),
        color: win_base,
    });
    add_box(commands, meshes, root, 3.2, 0.12, 2.6, 0.0, 7.65, -2.0, &dark_grey);
    add_box(commands, meshes, root, 5.2, 0.5, 1.2, 0.0, 6.4, -2.4, &grey_mat); // ウイング
    for side in [-1.0f32, 1.0] {
        // ウイング支柱と信号灯
        add_cyl(commands, meshes, root, 0.04, 0.04, 1.1, 8, side * 2.3, 5.8, -2.4, 0.0, 0.0, &dark_grey);
        add_cyl(commands, meshes, root, 0.05, 0.05, 0.35, 8, side * 2.45, 6.85, -2.4, 0.0, 0.0, &black_mat);
    }
    // 羅針艦橋の探照灯
    let sl_base = Color::srgb_u8(0xff, 0xe9, 0xb0);
    let sl_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xff, 0xf4, 0xd8),
        emissive: sl_base.to_linear() * 0.25,
        perceptual_roughness: 1.0,
        ..default()
    });
    for side in [-1.0f32, 1.0] {
        let sl = add_mesh(
            commands,
            root,
            meshes.add(
                ConicalFrustum {
                    radius_top: 0.24,
                    radius_bottom: 0.24,
                    height: 0.36,
                }
                .mesh()
                .resolution(10)
                .build(),
            ),
            &sl_mat,
            Transform {
                translation: Vec3::new(side * 1.0, 8.0, -1.0),
                rotation: Quat::from_rotation_z(FRAC_PI_2),
                ..default()
            },
        );
        commands.entity(sl).insert(BoatLamp {
            mat: sl_mat.clone(),
            color: sl_base,
        });
    }

    /* --- 三脚檣・見張所・レーダー・無線檣 --- */
    add_cyl(commands, meshes, root, 0.1, 0.16, 6.5, 8, 0.0, 10.4, -1.6, 0.0, 0.0, &dark_grey);
    add_cyl(commands, meshes, root, 0.06, 0.09, 6.0, 8, 0.85, 9.9, -1.0, 0.0, 0.2, &dark_grey);
    add_cyl(commands, meshes, root, 0.06, 0.09, 6.0, 8, -0.85, 9.9, -1.0, 0.0, -0.2, &dark_grey);
    // 見張所
    add_cyl(commands, meshes, root, 0.55, 0.45, 0.7, 8, 0.0, 11.6, -1.6, 0.0, 0.0, &grey_mat);
    // 測距儀
    add_cyl(commands, meshes, root, 0.16, 0.16, 2.6, 8, 0.0, 8.2, -1.8, 0.0, FRAC_PI_2, &dark_grey);
    // 横桁と信号索
    add_cyl(commands, meshes, root, 0.04, 0.04, 3.6, 8, 0.0, 12.4, -1.6, 0.0, FRAC_PI_2, &dark_grey);
    let mut sig_pts: Vec<Vec3> = Vec::new();
    for sx in [-1.7f32, -0.9, 0.9, 1.7] {
        sig_pts.push(Vec3::new(sx, 12.4, -1.6));
        sig_pts.push(Vec3::new(sx * 0.4, 8.6, 0.6));
    }
    add_lines(commands, meshes, materials, root, &sig_pts, Color::srgb_u8(0x2a, 0x2e, 0x33));
    // レーダー格子
    let mut radar_pts: Vec<Vec3> = Vec::new();
    for i in 0..=4 {
        let i = i as f32;
        radar_pts.push(Vec3::new(-0.8 + i * 0.4, 13.0, -1.6));
        radar_pts.push(Vec3::new(-0.8 + i * 0.4, 13.6, -1.6));
        radar_pts.push(Vec3::new(-0.8, 13.0 + i * 0.15, -1.6));
        radar_pts.push(Vec3::new(0.8, 13.0 + i * 0.15, -1.6));
    }
    add_lines(commands, meshes, materials, root, &radar_pts, Color::srgb_u8(0x30, 0x34, 0x3a));
    // 後檣(無線アンテナ線が前檣へ渡る)
    add_cyl(commands, meshes, root, 0.07, 0.11, 5.5, 8, 0.0, 7.0, 6.8, 0.0, 0.0, &dark_grey);
    let wire_pts = [
        Vec3::new(0.0, 9.6, 6.8),
        Vec3::new(0.0, 12.8, -1.6),
        Vec3::new(0.3, 9.4, 6.8),
        Vec3::new(0.2, 12.6, -1.6),
    ];
    add_lines(commands, meshes, materials, root, &wire_pts, Color::srgb_u8(0x25, 0x29, 0x2e));

    /* --- 煙突(後傾・黒帯・蒸気管) --- */
    add_mesh(
        commands,
        root,
        meshes.add(
            ConicalFrustum {
                radius_top: 0.85,
                radius_bottom: 1.1,
                height: 3.4,
            }
            .mesh()
            .resolution(14)
            .build(),
        ),
        &grey_mat,
        Transform {
            translation: Vec3::new(0.0, 7.3, 1.4),
            rotation: Quat::from_rotation_x(-0.12),
            scale: Vec3::new(0.72, 1.0, 1.0), // funnel.scale.x = 0.72(楕円断面)
        },
    );
    add_mesh(
        commands,
        root,
        meshes.add(
            ConicalFrustum {
                radius_top: 0.88,
                radius_bottom: 0.88,
                height: 0.55,
            }
            .mesh()
            .resolution(14)
            .build(),
        ),
        &black_mat,
        Transform {
            translation: Vec3::new(0.0, 8.95, 1.62),
            rotation: Quat::from_rotation_x(-0.12),
            scale: Vec3::new(0.72, 1.0, 1.0),
        },
    );
    add_cyl(commands, meshes, root, 0.07, 0.07, 3.2, 8, 0.64, 7.2, 2.1, -0.12, 0.0, &black_mat);
    add_cyl(commands, meshes, root, 0.05, 0.05, 2.6, 8, -0.58, 7.0, 2.0, -0.12, 0.0, &black_mat);

    /* --- 主砲塔(連装×2:それぞれ独立射撃。Turretマーカー付き子エンティティ) --- */
    for (z, aft) in [(-7.2f32, false), (8.2f32, true)] {
        let base_rot = if aft { PI } else { 0.0 };
        let tg = commands
            .spawn((
                Transform {
                    translation: Vec3::new(0.0, 3.1, z),
                    rotation: Quat::from_rotation_y(base_rot),
                    ..default()
                },
                Visibility::default(),
                Turret {
                    base_rot,
                    z,
                    rot: base_rot,
                },
                ChildOf(root),
            ))
            .id();
        // バーベット
        add_mesh(
            commands,
            tg,
            meshes.add(
                ConicalFrustum {
                    radius_top: 1.7,
                    radius_bottom: 1.8,
                    height: 0.7,
                }
                .mesh()
                .resolution(14)
                .build(),
            ),
            &grey_mat,
            Transform::from_xyz(0.0, -0.1, 0.0),
        );
        // 砲室
        add_box(commands, meshes, tg, 2.5, 1.05, 3.0, 0.0, 0.85, 0.25, &grey_mat);
        // 前面装甲(傾斜)
        add_mesh(
            commands,
            tg,
            meshes.add(Cuboid::new(2.5, 1.05, 0.6)),
            &dark_grey,
            Transform {
                translation: Vec3::new(0.0, 0.85, -1.3),
                rotation: Quat::from_rotation_x(0.18),
                ..default()
            },
        );
        // 測距儀の耳
        add_mesh(
            commands,
            tg,
            meshes.add(
                ConicalFrustum {
                    radius_top: 0.09,
                    radius_bottom: 0.09,
                    height: 2.9,
                }
                .mesh()
                .resolution(6)
                .build(),
            ),
            &dark_grey,
            Transform {
                translation: Vec3::new(0.0, 1.48, 0.6),
                rotation: Quat::from_rotation_z(FRAC_PI_2),
                ..default()
            },
        );
        for bx in [-0.62f32, 0.62] {
            // 防水布
            add_box(commands, meshes, tg, 0.42, 0.42, 0.4, bx, 0.92, -1.45, &black_mat);
            // 砲身
            add_mesh(
                commands,
                tg,
                meshes.add(
                    ConicalFrustum {
                        radius_top: 0.1,
                        radius_bottom: 0.14,
                        height: 4.4,
                    }
                    .mesh()
                    .resolution(8)
                    .build(),
                ),
                &black_mat,
                Transform {
                    translation: Vec3::new(bx, 1.0, -3.4),
                    rotation: Quat::from_rotation_x(FRAC_PI_2 - 0.06),
                    ..default()
                },
            );
        }
    }

    /* --- 副砲・高角砲(バスタブ式) --- */
    for (x, z) in [(-2.0f32, 2.8f32), (2.0, 2.8), (-2.0, 5.4), (2.0, 5.4)] {
        add_cyl(commands, meshes, root, 0.45, 0.45, 0.4, 10, x, 3.0, z, 0.0, 0.0, &grey_mat);
        let g2 = commands
            .spawn((
                Transform::from_xyz(x, 3.25, z),
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        // 砲架
        add_cyl(commands, meshes, g2, 0.2, 0.26, 0.5, 8, 0.0, 0.0, 0.0, 0.0, 0.0, &dark_grey);
        // 砲身(外舷向きに振る)
        add_mesh(
            commands,
            g2,
            meshes.add(
                ConicalFrustum {
                    radius_top: 0.05,
                    radius_bottom: 0.06,
                    height: 1.7,
                }
                .mesh()
                .resolution(6)
                .build(),
            ),
            &black_mat,
            Transform {
                translation: Vec3::new(0.0, 0.45, 0.0),
                rotation: Quat::from_euler(
                    EulerRot::XYZ,
                    FRAC_PI_2 - 0.35,
                    if x < 0.0 { -1.2 } else { 1.2 },
                    0.0,
                ),
                ..default()
            },
        );
    }

    /* --- 救命艇×4とダビット --- */
    let lb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(0xb8, 0xb4, 0xa6),
        perceptual_roughness: 0.8,
        ..default()
    });
    for side in [-1.0f32, 1.0] {
        for lz in [3.4f32, 5.6] {
            add_mesh(
                commands,
                root,
                meshes.add(
                    ConicalFrustum {
                        radius_top: 0.3,
                        radius_bottom: 0.3,
                        height: 2.2,
                    }
                    .mesh()
                    .resolution(8)
                    .build(),
                ),
                &lb_mat,
                Transform {
                    translation: Vec3::new(side * 2.05, 4.5, lz),
                    rotation: Quat::from_rotation_x(FRAC_PI_2),
                    scale: Vec3::new(1.0, 0.6, 1.0), // lbBody.scale.y = 0.6
                },
            );
            add_mesh(
                commands,
                root,
                meshes.add(
                    ConicalFrustum {
                        radius_top: 0.26,
                        radius_bottom: 0.26,
                        height: 2.1,
                    }
                    .mesh()
                    .resolution(8)
                    .build(),
                ),
                &dark_grey,
                Transform {
                    translation: Vec3::new(side * 2.05, 4.68, lz),
                    rotation: Quat::from_rotation_x(FRAC_PI_2),
                    scale: Vec3::new(1.0, 0.3, 1.0), // cover.scale.y = 0.3
                },
            );
            for dz in [-0.85f32, 0.85] {
                add_cyl(commands, meshes, root, 0.05, 0.05, 1.5, 8, side * 2.4, 4.6, lz + dz, 0.0, side * 0.5, &dark_grey);
            }
        }
    }
    // 艦尾クレーン
    add_cyl(commands, meshes, root, 0.09, 0.12, 2.6, 8, 0.0, 4.6, 10.4, 0.0, 0.0, &dark_grey);
    add_cyl(commands, meshes, root, 0.05, 0.07, 2.6, 8, 0.8, 5.4, 10.0, 0.0, 0.9, &dark_grey);

    /* --- 甲板の手すり(一周・二段) --- */
    let rail_outline = hull_outline(30); // hs.getPoints(30) 相当
    let nlen = rail_outline.len();
    let mut rail_pts: Vec<Vec3> = Vec::new();
    for i in 0..nlen {
        let a = rail_outline[i];
        let b = rail_outline[(i + 1) % nlen];
        rail_pts.push(Vec3::new(a.x * 0.93, 3.55, a.y * 0.96));
        rail_pts.push(Vec3::new(b.x * 0.93, 3.55, b.y * 0.96));
        rail_pts.push(Vec3::new(a.x * 0.93, 3.15, a.y * 0.96));
        rail_pts.push(Vec3::new(b.x * 0.93, 3.15, b.y * 0.96));
        rail_pts.push(Vec3::new(a.x * 0.93, 2.7, a.y * 0.96));
        rail_pts.push(Vec3::new(a.x * 0.93, 3.55, a.y * 0.96));
    }
    add_lines(commands, meshes, materials, root, &rail_pts, Color::srgb_u8(0x3a, 0x40, 0x46));

    /* --- 甲板装備:キャプスタン・ボラード・通風筒 --- */
    add_cyl(commands, meshes, root, 0.3, 0.38, 0.5, 8, 0.0, 2.9, -9.8, 0.0, 0.0, &dark_grey);
    for (x, z) in [(-1.8f32, -8.0f32), (1.8, -8.0), (-1.3, 11.6), (1.3, 11.6)] {
        add_cyl(commands, meshes, root, 0.12, 0.12, 0.5, 8, x, 2.9, z, 0.0, 0.0, &black_mat);
    }
    for (x, z) in [(-1.2f32, 0.4f32), (1.2, 0.4)] {
        // キノコ型通風筒
        add_cyl(commands, meshes, root, 0.14, 0.14, 0.8, 8, x, 3.0, z, 0.0, 0.0, &dark_grey);
        add_mesh(
            commands,
            root,
            meshes.add(hemisphere_mesh(0.24, 8, 6)),
            &grey_mat,
            Transform::from_xyz(x, 3.42, z),
        );
    }

    /* --- 航海灯・艦首旗竿・軍艦旗 --- */
    for (x, col) in [
        (-2.3f32, Color::srgb_u8(0xff, 0x3b, 0x30)), // 左舷=赤
        (2.3f32, Color::srgb_u8(0x35, 0xd6, 0x55)),  // 右舷=緑
    ] {
        let nm = materials.add(StandardMaterial {
            base_color: col,
            emissive: col.to_linear() * 0.25,
            perceptual_roughness: 1.0,
            ..default()
        });
        let nl = add_mesh(
            commands,
            root,
            meshes.add(Sphere::new(0.12).mesh().uv(6, 5)),
            &nm,
            Transform::from_xyz(x, 4.2, -1.0),
        );
        commands.entity(nl).insert(BoatLamp {
            mat: nm.clone(),
            color: col,
        });
    }
    // 艦首旗竿
    add_cyl(commands, meshes, root, 0.03, 0.04, 1.6, 8, 0.0, 3.6, -12.5, 0.0, 0.0, &dark_grey);
    // 軍艦旗(白地+赤帯+紺丸)
    let flag_tex = images.add(make_ensign_texture());
    let flag_mat = materials.add(StandardMaterial {
        base_color_texture: Some(flag_tex),
        unlit: true,
        double_sided: true,
        cull_mode: None::<Face>,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(1.7, 1.0))),
        MeshMaterial3d(flag_mat),
        Transform::from_xyz(0.85, 6.2, 12.4),
        BoatFlag,
        ChildOf(root),
    ));
    // 艦尾旗竿
    add_cyl(commands, meshes, root, 0.04, 0.05, 3.4, 8, 0.0, 4.7, 12.4, 0.0, 0.0, &dark_grey);

    // ランタン(夜に world.rs が intensity を上げる)
    commands.spawn((
        PointLight {
            color: Color::srgb_u8(0xff, 0xd9, 0xa0),
            intensity: 0.0,
            range: 24.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 7.8, -1.8),
        LanternLight,
        ChildOf(root),
    ));

    root
}
