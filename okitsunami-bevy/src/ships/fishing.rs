//! 漁船(和船スタイル・ディテール版)— TS版 ships/fishing.ts の移植
//!
//! - FRP船体・青帯/赤喫水線・船名「第八沖津丸」・操舵室・大漁旗・集魚灯バー・
//!   網ドラム・浮き・魚箱・カゴ・クーラーボックス・タイヤフェンダー・船首砲・回転灯
//! - 船体は common::extrude_hull(depth=1.7, bevel(0.55,0.4), 上面y=1.5)。
//!   本体断面は輪郭+0.4外側に拡張され、リップ上端y=2.05で元輪郭に戻り天蓋が張られる。
//!   このため青帯/赤喫水線/船名はオフセット輪郭・湾曲帯メッシュで船体表面に合わせ、
//!   甲板装備は天蓋(y=2.05)より上(+0.45かさ上げ)に置く。
//! - ガンネル(Tube代替)は外形点列を common::line_transform の円柱で連ねる
//! - BoatLamp(操舵室窓・回転灯・集魚灯・航海灯)・LanternLight・BoatFlag(大漁旗)
#![allow(dead_code)]

use crate::core::{BoatFlag, BoatLamp, LanternLight};
use crate::ships::common::{extrude_hull, line_segments_mesh, line_transform, quad_curve};
use crate::ships::textures::{
    make_boat_name, make_frp_texture, make_net_texture, make_tairyo_bata, make_window_strip,
};
use bevy::math::Affine2;
use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use rand::Rng;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// 16進カラー → Bevy Color(sRGB)
fn hex(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// メッシュ部品を root の子としてスポーン(THREE: boat.add 相当)
fn part(
    commands: &mut Commands,
    root: Entity,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) -> Entity {
    commands
        .spawn((Mesh3d(mesh), MeshMaterial3d(mat), tf, ChildOf(root)))
        .id()
}

/// THREE.SphereGeometry(r, w, h, 0, 2π, 0, theta_len) 相当の部分球
/// (GPSドームの半球用。Bevyの Sphere は部分球非対応)
fn sphere_partial(r: f32, w: usize, h: usize, theta_len: f32) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for iy in 0..=h {
        let v = iy as f32 / h as f32;
        let theta = v * theta_len;
        for ix in 0..=w {
            let u = ix as f32 / w as f32;
            let phi = u * TAU;
            // THREE の球と同じパラメータ化
            let x = -r * theta.sin() * phi.cos();
            let y = r * theta.cos();
            let z = r * theta.sin() * phi.sin();
            positions.push([x, y, z]);
            let n = Vec3::new(x, y, z).normalize_or_zero();
            normals.push([n.x, n.y, n.z]);
            uvs.push([u, v]);
        }
    }
    let stride = (w + 1) as u32;
    for iy in 0..h as u32 {
        for ix in 0..w as u32 {
            let i0 = iy * stride + ix;
            indices.extend_from_slice(&[i0, i0 + stride, i0 + 1]);
            indices.extend_from_slice(&[i0 + 1, i0 + stride, i0 + stride + 1]);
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

/// 輪郭を外側へ d だけオフセット(common::extrude_hull と同じマイター計算)。
/// 拡張された船体本体断面(輪郭+bevel_size)にぴったり沿う帯を作るために使う。
fn offset_outline(outline: &[Vec2], d: f32) -> Vec<Vec2> {
    let n = outline.len();
    let centroid: Vec2 = outline.iter().copied().sum::<Vec2>() / n as f32;
    (0..n)
        .map(|i| {
            let prev = outline[(i + n - 1) % n];
            let cur = outline[i];
            let next = outline[(i + 1) % n];
            let e1 = (cur - prev).normalize_or_zero();
            let e2 = (next - cur).normalize_or_zero();
            let n1 = Vec2::new(e1.y, -e1.x);
            let n2 = Vec2::new(e2.y, -e2.x);
            let mut dir = (n1 + n2).normalize_or_zero();
            if dir.length_squared() < 1e-6 {
                dir = (cur - centroid).normalize_or_zero();
            }
            if dir.dot(cur - centroid) < 0.0 {
                dir = -dir;
            }
            let miter = (1.0 / n1.dot(dir).abs().max(0.5)).min(2.0);
            cur + dir * miter * d
        })
        .collect()
}

pub fn build_fishing(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Entity {
    let root = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    let mut rng = rand::thread_rng();

    /* --- マテリアル(TS版と同色) --- */
    let frp_tex = images.add(make_frp_texture());
    let white_mat = materials.add(StandardMaterial {
        base_color: hex(0xf4f2ea),
        base_color_texture: Some(frp_tex),
        // frpTex.repeat.set(2, 1)
        uv_transform: Affine2::from_scale(Vec2::new(2.0, 1.0)),
        perceptual_roughness: 0.5,
        ..default()
    });
    let cabin_mat = materials.add(StandardMaterial {
        base_color: hex(0xefede4),
        perceptual_roughness: 0.5,
        ..default()
    });
    let blue_mat = materials.add(StandardMaterial {
        base_color: hex(0x1f4f8a),
        perceptual_roughness: 0.6,
        ..default()
    });
    let red_mat = materials.add(StandardMaterial {
        base_color: hex(0xb8362a),
        perceptual_roughness: 0.65,
        ..default()
    });
    let wood_mat = materials.add(StandardMaterial {
        base_color: hex(0x9a7a52),
        perceptual_roughness: 0.9,
        ..default()
    });
    let dark_mat = materials.add(StandardMaterial {
        base_color: hex(0x2a2d31),
        perceptual_roughness: 0.6,
        ..default()
    });

    // CylinderGeometry(r1=上半径, r2=下半径, h, 8) 相当。
    // THREE版 cyl ヘルパー(rotation.x=rx, rotation.z=rz / Euler順XYZ)
    macro_rules! cyl {
        ($r1:expr, $r2:expr, $h:expr, $x:expr, $y:expr, $z:expr, $rx:expr, $rz:expr, $mat:expr) => {{
            let mesh = if ($r1 as f32 - $r2 as f32).abs() < 1e-6 {
                meshes.add(Cylinder::new($r1, $h).mesh().resolution(8))
            } else {
                meshes.add(
                    ConicalFrustum {
                        radius_top: $r1,
                        radius_bottom: $r2,
                        height: $h,
                    }
                    .mesh()
                    .resolution(8),
                )
            };
            part(
                commands,
                root,
                mesh,
                $mat.clone(),
                Transform {
                    translation: Vec3::new($x, $y, $z),
                    rotation: Quat::from_euler(EulerRot::XYZ, $rx, 0.0, $rz),
                    ..default()
                },
            )
        }};
    }

    /* --- 船体 --- */
    // THREE.Shape の輪郭を quad_curve でサンプリング(XY → XZ、z = shape の y)
    let v = Vec2::new;
    let mut outline: Vec<Vec2> = vec![v(0.0, -6.4)];
    outline.extend(quad_curve(v(0.0, -6.4), v(1.75, -3.6), v(1.8, 0.0), 8));
    outline.extend(quad_curve(v(1.8, 0.0), v(1.8, 3.2), v(1.5, 5.2), 6));
    outline.push(v(-1.5, 5.2));
    outline.extend(quad_curve(v(-1.5, 5.2), v(-1.8, 3.2), v(-1.8, 0.0), 6));
    outline.extend(quad_curve(v(-1.8, 0.0), v(-1.75, -3.6), v(0.0, -6.4), 8));
    outline.pop(); // 終端は始点と重複
    outline.reverse(); // 外向きの面になる巻き向きに

    // ExtrudeGeometry { depth:1.7, bevel(0.55, 0.4) } → rotateX(π/2) → y=1.5
    // extrude_hull は y=0..depth に作るので上面が y=1.5 になるよう -0.2 下げる
    let hull_mesh = meshes.add(extrude_hull(&outline, 1.7, 0.55, 0.4));
    part(
        commands,
        root,
        hull_mesh,
        white_mat.clone(),
        Transform::from_xyz(0.0, 1.5 - 1.7, 0.0),
    );

    // 青帯・赤い喫水線(depth 0.34・ベベル無し)
    // 船体本体はこの高さで輪郭+0.4拡張されているため、+0.4よりさらに外側へ
    // オフセットした輪郭で押し出して側面に見えるようにする
    let band_mesh = meshes.add(extrude_hull(&offset_outline(&outline, 0.415), 0.34, 0.0, 0.0));
    part(
        commands,
        root,
        band_mesh,
        blue_mat.clone(),
        Transform::from_xyz(0.0, 1.35 - 0.34, 0.0),
    );
    let wl_mesh = meshes.add(extrude_hull(&offset_outline(&outline, 0.43), 0.272, 0.0, 0.0));
    part(
        commands,
        root,
        wl_mesh,
        red_mat.clone(),
        Transform::from_xyz(0.0, 0.55 - 0.272, 0.0),
    );

    // 船名「第八沖津丸」(両舷の船首)
    // 平板だと湾曲・拡張された船体に埋まるため、船首カーブとベベル断面に沿う
    // 帯メッシュを生成して表面+0.03に貼り付ける
    let name_tex = images.add(make_boat_name("第八沖津丸"));
    let name_mat = materials.add(StandardMaterial {
        base_color_texture: Some(name_tex),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    // 船首カーブ(右舷)上の点と外向き法線を z から二分法で求める
    let bow_curve = |z: f32| -> (Vec2, Vec2) {
        let (p0, pc, p2) = (v(0.0, -6.4), v(1.75, -3.6), v(1.8, 0.0));
        let zt = |t: f32| (1.0 - t) * (1.0 - t) * p0.y + 2.0 * t * (1.0 - t) * pc.y + t * t * p2.y;
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..24 {
            let m = (lo + hi) * 0.5;
            if zt(m) < z {
                lo = m;
            } else {
                hi = m;
            }
        }
        let t = (lo + hi) * 0.5;
        let p = p0 * (1.0 - t) * (1.0 - t) + pc * 2.0 * t * (1.0 - t) + p2 * t * t;
        let d = (pc - p0) * 2.0 * (1.0 - t) + (p2 - pc) * 2.0 * t;
        (p, Vec2::new(d.y, -d.x).normalize_or_zero()) // 法線は右舷外向き
    };
    // 船体ベベル断面の外側張り出し量(ワールドy基準。リングはy=2.05/1.889/1.5)
    let hull_off = |y: f32| -> f32 {
        if y <= 1.5 {
            0.4
        } else if y <= 1.889 {
            0.283 + (0.4 - 0.283) * (1.889 - y) / (1.889 - 1.5)
        } else {
            (0.283 * (2.05 - y) / (2.05 - 1.889)).max(0.0)
        }
    };
    let (nz0, nz1) = (-4.8f32, -2.4); // 帯のz範囲(船首側)
    let name_rows = [2.05f32, 1.889, 1.5, 1.45]; // ベベルのリング高さに合わせた行
    let name_cols = 12usize;
    for side in [-1.0f32, 1.0] {
        let mut positions: Vec<[f32; 3]> = Vec::new();
        let mut normals: Vec<[f32; 3]> = Vec::new();
        let mut uvs: Vec<[f32; 2]> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        for &y in &name_rows {
            for k in 0..=name_cols {
                let z = nz0 + (nz1 - nz0) * k as f32 / name_cols as f32;
                let (p, nrm) = bow_curve(z);
                let q = p + nrm * (hull_off(y) + 0.03);
                positions.push([side * q.x, y, q.y]);
                normals.push([side * nrm.x, 0.0, nrm.y]);
                // 文字が両舷とも左→右に読める向きへ(uを舷で反転)
                let u = if side > 0.0 {
                    (nz1 - z) / (nz1 - nz0)
                } else {
                    (z - nz0) / (nz1 - nz0)
                };
                uvs.push([u, (2.05 - y) / 0.6]);
            }
        }
        let stride = (name_cols + 1) as u32;
        for j in 0..name_rows.len() as u32 - 1 {
            for k in 0..name_cols as u32 {
                let i0 = j * stride + k;
                indices.extend_from_slice(&[i0, i0 + stride, i0 + 1]);
                indices.extend_from_slice(&[i0 + 1, i0 + stride, i0 + stride + 1]);
            }
        }
        let mut nm = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        nm.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        nm.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        nm.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        nm.insert_indices(Indices::U32(indices));
        part(
            commands,
            root,
            meshes.add(nm),
            name_mat.clone(),
            Transform::default(),
        );
    }

    // 甲板(depth 0.1・ベベル無し)
    // 船体の天蓋(y=2.05)の上に重ねて木甲板に見せる(上面y=2.08)
    let deck_mesh = meshes.add(extrude_hull(&outline, 0.1, 0.0, 0.0));
    part(
        commands,
        root,
        deck_mesh,
        wood_mat.clone(),
        Transform {
            // ガンネル内側いっぱいまで広げ、白い縁(天蓋)を細い側甲板に見せる
            translation: Vec3::new(0.0, 2.08 - 0.1, 0.0),
            scale: Vec3::new(0.95, 1.0, 0.965),
            ..default()
        },
    );
    // 甲板装備のかさ上げ量(天蓋y=2.05の下に埋もれないように)
    const LIFT: f32 = 0.45;

    // 反り上がる船首・錨ローラー・小錨
    let bow_mesh = meshes.add(Cuboid::new(0.55, 1.0, 2.2));
    part(
        commands,
        root,
        bow_mesh,
        cabin_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 2.0, -6.0),
            rotation: Quat::from_rotation_x(0.42),
            ..default()
        },
    );
    cyl!(0.08, 0.08, 0.4, 0.0, 2.5, -6.7, 0.0, FRAC_PI_2, dark_mat); // ローラー
    let anc_mesh = meshes.add(Cuboid::new(0.3, 0.5, 0.08));
    part(
        commands,
        root,
        anc_mesh,
        dark_mat.clone(),
        Transform {
            translation: Vec3::new(0.35, 2.2, -6.5),
            rotation: Quat::from_rotation_z(0.3),
            ..default()
        },
    );

    // ブルワークのガンネル(チューブ一周の代替:外形点列を円柱で連ねる)
    // リップ上端(y=2.05)は元輪郭に戻っているので、わずかに外へオフセットして
    // 縁を覆う木の笠木として見えるようにする
    let unit_cyl = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(5));
    let gw: Vec<Vec3> = offset_outline(&outline, 0.02)
        .iter()
        .map(|p| Vec3::new(p.x, 2.05, p.y))
        .collect();
    for i in 0..gw.len() {
        let j = (i + 1) % gw.len();
        part(
            commands,
            root,
            unit_cyl.clone(),
            wood_mat.clone(),
            line_transform(gw[i], gw[j], 0.08),
        );
    }

    // 船首手すり(LineSegments)
    let mut bow_rail: Vec<Vec3> = Vec::new();
    for side in [-1.0f32, 1.0] {
        bow_rail.push(Vec3::new(side * 1.1, 2.75, -4.6));
        bow_rail.push(Vec3::new(side * 0.35, 2.95, -6.1));
        bow_rail.push(Vec3::new(side * 1.1, 2.05, -4.6));
        bow_rail.push(Vec3::new(side * 1.1, 2.75, -4.6));
        bow_rail.push(Vec3::new(side * 0.35, 2.3, -6.1));
        bow_rail.push(Vec3::new(side * 0.35, 2.95, -6.1));
    }
    bow_rail.push(Vec3::new(-0.35, 2.95, -6.1));
    bow_rail.push(Vec3::new(0.35, 2.95, -6.1));
    let rail_mat = materials.add(StandardMaterial {
        base_color: hex(0x55585c),
        unlit: true,
        ..default()
    });
    let br_mesh = meshes.add(line_segments_mesh(&bow_rail));
    commands.spawn((
        Mesh3d(br_mesh),
        MeshMaterial3d(rail_mat.clone()),
        Transform::default(),
        NotShadowCaster,
        ChildOf(root),
    ));

    /* --- 操舵室 --- */
    let cabin_mesh = meshes.add(Cuboid::new(2.4, 1.5, 2.4));
    part(
        commands,
        root,
        cabin_mesh,
        cabin_mat.clone(),
        Transform::from_xyz(0.0, 2.6, 2.6),
    );
    // 窓列(夜に灯る)
    let win_tex = images.add(make_window_strip(4, Some([0x2c, 0x32, 0x38])));
    let win_color = hex(0xffc56e);
    let win_mat = materials.add(StandardMaterial {
        base_color_texture: Some(win_tex.clone()),
        emissive: win_color.to_linear() * 0.25,
        emissive_texture: Some(win_tex),
        perceptual_roughness: 0.6,
        ..default()
    });
    let win_f_mesh = meshes.add(Rectangle::new(2.1, 0.55));
    let win_f = part(
        commands,
        root,
        win_f_mesh,
        win_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 2.95, 1.38),
            rotation: Quat::from_rotation_y(PI),
            ..default()
        },
    );
    // 夜間点灯(マテリアル1個につき1回登録 = TS版 boatLampMats.push 相当)
    commands.entity(win_f).insert(BoatLamp {
        mat: win_mat.clone(),
        color: win_color,
    });
    let win_s_mesh = meshes.add(Rectangle::new(1.8, 0.5));
    for sx in [-1.0f32, 1.0] {
        part(
            commands,
            root,
            win_s_mesh.clone(),
            win_mat.clone(),
            Transform {
                translation: Vec3::new(sx * 1.21, 2.95, 2.6),
                rotation: Quat::from_rotation_y(sx * PI / 2.0),
                ..default()
            },
        );
    }
    // 登録番号(キャビン側面)
    let reg_tex = images.add(make_boat_name("OK2-3358"));
    let reg_mat = materials.add(StandardMaterial {
        base_color_texture: Some(reg_tex),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let reg_mesh = meshes.add(Rectangle::new(1.3, 0.33));
    for sx in [-1.0f32, 1.0] {
        part(
            commands,
            root,
            reg_mesh.clone(),
            reg_mat.clone(),
            Transform {
                translation: Vec3::new(sx * 1.22, 2.3, 2.6),
                rotation: Quat::from_rotation_y(sx * PI / 2.0 + if sx < 0.0 { PI } else { 0.0 }),
                ..default()
            },
        );
    }
    // 引き戸・救命浮環
    let door_mat = materials.add(StandardMaterial {
        base_color: hex(0x9aa2a8),
        perceptual_roughness: 0.6,
        ..default()
    });
    let door_mesh = meshes.add(Rectangle::new(0.6, 1.1));
    part(
        commands,
        root,
        door_mesh,
        door_mat,
        Transform::from_xyz(0.4, 2.5, 3.81),
    );
    // THREE のトーラスはXY面・Bevy はXZ面 → Rx(π/2) を右から掛けて合わせる
    let torus_fix = Quat::from_rotation_x(FRAC_PI_2);
    let ring_mat = materials.add(StandardMaterial {
        base_color: hex(0xe8e4da),
        perceptual_roughness: 0.6,
        ..default()
    });
    let ring_mesh = meshes.add(
        Torus::new(0.26 - 0.07, 0.26 + 0.07).mesh()
            .minor_resolution(6)
            .major_resolution(14),
    );
    part(
        commands,
        root,
        ring_mesh,
        ring_mat,
        Transform {
            translation: Vec3::new(-1.22, 2.7, 2.0),
            rotation: Quat::from_rotation_y(FRAC_PI_2) * torus_fix,
            ..default()
        },
    );
    // 浮環の赤帯(1/4 円弧。Bevy→THREEの角度向きが逆なので -π/2..0)
    let ring_stripe_mesh = meshes.add(
        Torus::new(0.26 - 0.075, 0.26 + 0.075).mesh()
            .minor_resolution(6)
            .major_resolution(14)
            .angle_range(-FRAC_PI_2..=0.0),
    );
    part(
        commands,
        root,
        ring_stripe_mesh,
        red_mat.clone(),
        Transform {
            translation: Vec3::new(-1.22, 2.7, 2.0),
            rotation: Quat::from_rotation_y(FRAC_PI_2) * torus_fix,
            ..default()
        },
    );

    // 屋根:手すり・レーダー・GPSドーム・アンテナ・拡声器・回転灯
    let roof_mesh = meshes.add(Cuboid::new(2.6, 0.12, 2.6));
    part(
        commands,
        root,
        roof_mesh,
        blue_mat.clone(),
        Transform::from_xyz(0.0, 3.42, 2.6),
    );
    let mut roof_rail: Vec<Vec3> = Vec::new();
    for [x1, z1, x2, z2] in [
        [-1.2, 1.4, 1.2, 1.4],
        [1.2, 1.4, 1.2, 3.8],
        [1.2, 3.8, -1.2, 3.8],
        [-1.2, 3.8, -1.2, 1.4],
    ] {
        roof_rail.push(Vec3::new(x1, 3.75, z1));
        roof_rail.push(Vec3::new(x2, 3.75, z2));
        roof_rail.push(Vec3::new(x1, 3.48, z1));
        roof_rail.push(Vec3::new(x1, 3.75, z1));
    }
    let rr_mesh = meshes.add(line_segments_mesh(&roof_rail));
    commands.spawn((
        Mesh3d(rr_mesh),
        MeshMaterial3d(rail_mat.clone()),
        Transform::default(),
        NotShadowCaster,
        ChildOf(root),
    ));
    // レーダードーム(半球)・GPS
    let dome_mesh = meshes.add(sphere_partial(0.26, 10, 8, FRAC_PI_2));
    part(
        commands,
        root,
        dome_mesh,
        cabin_mat.clone(),
        Transform::from_xyz(-0.6, 3.5, 2.3),
    );
    let gps_mesh = meshes.add(Sphere::new(0.12).mesh().uv(8, 6));
    part(
        commands,
        root,
        gps_mesh,
        cabin_mat.clone(),
        Transform::from_xyz(0.1, 3.62, 2.1),
    );
    // アンテナ3本
    cyl!(0.018, 0.018, 1.7, 0.7, 4.3, 2.2, 0.0, 0.12, dark_mat);
    cyl!(0.018, 0.018, 1.4, 0.98, 4.1, 2.9, 0.0, -0.1, dark_mat);
    cyl!(0.018, 0.018, 1.2, -0.9, 4.0, 3.1, 0.0, 0.18, dark_mat);
    // 拡声器
    let horn_mesh = meshes.add(Cone::new(0.12, 0.4).mesh().resolution(8));
    part(
        commands,
        root,
        horn_mesh,
        dark_mat.clone(),
        Transform {
            translation: Vec3::new(-0.5, 3.6, 1.6),
            rotation: Quat::from_rotation_x(-FRAC_PI_2 + 0.3),
            ..default()
        },
    );
    // 回転灯(オレンジ)
    let beacon_color = hex(0xff6a1a);
    let beacon_mat = materials.add(StandardMaterial {
        base_color: hex(0xff8a2a),
        emissive: beacon_color.to_linear() * 0.3,
        ..default()
    });
    let beacon_mesh = meshes.add(
        ConicalFrustum {
            radius_top: 0.07,
            radius_bottom: 0.09,
            height: 0.16,
        }
        .mesh()
        .resolution(8),
    );
    let beacon = part(
        commands,
        root,
        beacon_mesh,
        beacon_mat.clone(),
        Transform::from_xyz(0.55, 3.56, 2.6),
    );
    commands.entity(beacon).insert(BoatLamp {
        mat: beacon_mat,
        color: beacon_color,
    });
    // 排気筒(黒+赤帯)
    cyl!(0.09, 0.11, 0.9, 0.85, 3.9, 3.4, 0.0, 0.0, dark_mat);
    cyl!(0.11, 0.11, 0.14, 0.85, 4.36, 3.4, 0.0, 0.0, red_mat);

    /* --- マスト・ブーム・ステー・大漁旗 --- */
    cyl!(0.06, 0.09, 4.2, 0.0, 3.6, 0.6, 0.0, 0.0, wood_mat);
    cyl!(0.04, 0.05, 2.6, 0.0, 4.6, -0.4, FRAC_PI_2 - 0.5, 0.0, wood_mat);
    let stays = [
        Vec3::new(0.0, 5.6, 0.6),
        Vec3::new(0.0, 2.2, -5.6), // 前ステー
        Vec3::new(0.0, 5.6, 0.6),
        Vec3::new(1.0, 2.1, 3.6), // 後ステー左右
        Vec3::new(0.0, 5.6, 0.6),
        Vec3::new(-1.0, 2.1, 3.6),
        Vec3::new(0.0, 5.0, -0.95),
        Vec3::new(0.0, 3.6, 0.6), // ブームのトッピングリフト
    ];
    let stay_mat = materials.add(StandardMaterial {
        base_color: hex(0x3a3026),
        unlit: true,
        ..default()
    });
    let stay_mesh = meshes.add(line_segments_mesh(&stays));
    commands.spawn((
        Mesh3d(stay_mesh),
        MeshMaterial3d(stay_mat),
        Transform::default(),
        NotShadowCaster,
        ChildOf(root),
    ));
    // 大漁旗(風になびく → BoatFlag)
    let flag_tex = images.add(make_tairyo_bata());
    let flag_mat = materials.add(StandardMaterial {
        base_color_texture: Some(flag_tex),
        unlit: true,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    let flag_mesh = meshes.add(Rectangle::new(2.0, 1.25));
    commands.spawn((
        Mesh3d(flag_mesh),
        MeshMaterial3d(flag_mat),
        Transform::from_xyz(1.0, 5.4, 0.6),
        BoatFlag,
        ChildOf(root),
    ));

    /* --- 集魚灯バー(マスト+キャビン屋根前) --- */
    let fish_lamp_color = hex(0xfff0b8);
    let fish_lamp_mat = materials.add(StandardMaterial {
        base_color: hex(0xfff6d8),
        emissive: fish_lamp_color.to_linear() * 0.3,
        ..default()
    });
    cyl!(0.04, 0.04, 3.2, 0.0, 3.3, 0.0, 0.0, FRAC_PI_2, dark_mat);
    let fish_lamp_mesh = meshes.add(Sphere::new(0.11).mesh().uv(8, 6));
    for i in 0..5 {
        let lamp = part(
            commands,
            root,
            fish_lamp_mesh.clone(),
            fish_lamp_mat.clone(),
            Transform::from_xyz(-1.3 + i as f32 * 0.65, 3.16, 0.0),
        );
        if i == 0 {
            commands.entity(lamp).insert(BoatLamp {
                mat: fish_lamp_mat.clone(),
                color: fish_lamp_color,
            });
        }
    }
    // 屋根前の作業灯
    let wlamp_mesh = meshes.add(Cuboid::new(0.18, 0.12, 0.12));
    for sx in [-0.8f32, 0.8] {
        part(
            commands,
            root,
            wlamp_mesh.clone(),
            fish_lamp_mat.clone(),
            Transform::from_xyz(sx, 3.55, 1.5),
        );
    }

    /* --- 甲板の漁具 --- */
    // 網ドラム(netTex.repeat.set(3, 1))
    let net_tex = images.add(make_net_texture());
    let net_mat = materials.add(StandardMaterial {
        base_color_texture: Some(net_tex),
        uv_transform: Affine2::from_scale(Vec2::new(3.0, 1.0)),
        perceptual_roughness: 0.95,
        ..default()
    });
    let drum_mesh = meshes.add(Cylinder::new(0.45, 1.6).mesh().resolution(10));
    part(
        commands,
        root,
        drum_mesh,
        net_mat,
        Transform {
            translation: Vec3::new(0.0, 2.2 + LIFT, 4.4),
            rotation: Quat::from_rotation_z(FRAC_PI_2),
            ..default()
        },
    );
    cyl!(0.05, 0.05, 0.7, -0.85, 1.95 + LIFT, 4.4, 0.0, 0.0, dark_mat);
    cyl!(0.05, 0.05, 0.7, 0.85, 1.95 + LIFT, 4.4, 0.0, 0.0, dark_mat);
    // 浮き(オレンジのブイ)
    let buoy_mat = materials.add(StandardMaterial {
        base_color: hex(0xe87a2a),
        perceptual_roughness: 0.6,
        ..default()
    });
    let buoy_mesh = meshes.add(Sphere::new(0.22).mesh().uv(8, 6));
    for [bx, bz] in [[-1.1, 1.2], [-0.9, 1.7], [-1.2, 0.6]] {
        part(
            commands,
            root,
            buoy_mesh.clone(),
            buoy_mat.clone(),
            Transform::from_xyz(bx, 1.9 + LIFT, bz),
        );
    }
    // 魚箱
    let fb_mat = materials.add(StandardMaterial {
        base_color: hex(0xdfe4e6),
        perceptual_roughness: 0.7,
        ..default()
    });
    let fb_mesh = meshes.add(Cuboid::new(0.6, 0.22, 0.4));
    for i in 0..5 {
        part(
            commands,
            root,
            fb_mesh.clone(),
            fb_mat.clone(),
            Transform {
                translation: Vec3::new(
                    1.05,
                    1.78 + LIFT + (i % 3) as f32 * 0.24,
                    0.6 + (i / 3) as f32 * 0.5,
                ),
                rotation: Quat::from_rotation_y((rng.gen::<f32>() - 0.5) * 0.2),
                ..default()
            },
        );
    }
    // 青いカゴの山・クーラーボックス
    let basket_mat = materials.add(StandardMaterial {
        base_color: hex(0x2a6fc2),
        perceptual_roughness: 0.8,
        ..default()
    });
    let basket_mesh = meshes.add(Cuboid::new(0.5, 0.18, 0.36));
    for i in 0..3 {
        part(
            commands,
            root,
            basket_mesh.clone(),
            basket_mat.clone(),
            Transform {
                translation: Vec3::new(-1.0, 1.78 + LIFT + i as f32 * 0.2, -1.4),
                rotation: Quat::from_rotation_y((rng.gen::<f32>() - 0.5) * 0.25),
                ..default()
            },
        );
    }
    let cooler_mat = materials.add(StandardMaterial {
        base_color: hex(0x3a8fd0),
        perceptual_roughness: 0.55,
        ..default()
    });
    let cooler_mesh = meshes.add(Cuboid::new(0.7, 0.45, 0.45));
    part(
        commands,
        root,
        cooler_mesh,
        cooler_mat,
        Transform::from_xyz(0.95, 1.95 + LIFT, -2.0),
    );
    let cooler_lid_mat = materials.add(StandardMaterial {
        base_color: hex(0xeceae0),
        perceptual_roughness: 0.55,
        ..default()
    });
    let cooler_lid_mesh = meshes.add(Cuboid::new(0.74, 0.08, 0.49));
    part(
        commands,
        root,
        cooler_lid_mesh,
        cooler_lid_mat,
        Transform::from_xyz(0.95, 2.2 + LIFT, -2.0),
    );
    // ロープコイル×2(THREE: rotation.x=π/2 で水平 = Bevyトーラスの素の向き)
    let coil_mat = materials.add(StandardMaterial {
        base_color: hex(0x8a7a58),
        perceptual_roughness: 1.0,
        ..default()
    });
    let coil_mesh = meshes.add(
        Torus::new(0.22 - 0.07, 0.22 + 0.07).mesh()
            .minor_resolution(6)
            .major_resolution(12),
    );
    for [rx, rz] in [[0.2, 5.0], [-0.5, -2.6]] {
        part(
            commands,
            root,
            coil_mesh.clone(),
            coil_mat.clone(),
            Transform::from_xyz(rx, 1.74 + LIFT, rz),
        );
    }
    // ハッチ縁材
    let hatch_mesh = meshes.add(Cuboid::new(1.1, 0.16, 1.3));
    part(
        commands,
        root,
        hatch_mesh,
        wood_mat.clone(),
        Transform::from_xyz(0.0, 1.74 + LIFT, -0.6),
    );
    // タイヤフェンダー(吊りロープ付き)
    // 船体本体は輪郭+0.4拡張されているため、その表面(±約2.1〜2.2)に接する位置へ。
    // ロープはガンネルからタイヤ上端へ斜めに吊る
    let tire_mesh = meshes.add(
        Torus::new(0.26 - 0.09, 0.26 + 0.09).mesh()
            .minor_resolution(6)
            .major_resolution(12),
    );
    for side in [-1.0f32, 1.0] {
        // (z位置, タイヤ中心x, ガンネル位置x)
        for (fz, tx, rim) in [(-1.2f32, 2.22, 1.74), (1.6, 2.27, 1.78)] {
            part(
                commands,
                root,
                tire_mesh.clone(),
                dark_mat.clone(),
                Transform {
                    translation: Vec3::new(side * tx, 1.55, fz),
                    rotation: Quat::from_rotation_y(FRAC_PI_2) * torus_fix,
                    ..default()
                },
            );
            part(
                commands,
                root,
                unit_cyl.clone(),
                dark_mat.clone(),
                line_transform(
                    Vec3::new(side * rim, 2.1, fz),
                    Vec3::new(side * tx, 1.86, fz),
                    0.016,
                ),
            );
        }
    }
    cyl!(0.16, 0.16, 0.5, 0.0, 1.95 + LIFT, -1.6, 0.0, FRAC_PI_2, dark_mat); // ウインチ

    /* --- 船首の小型砲(甲板装備と同じくかさ上げ) --- */
    cyl!(0.14, 0.18, 0.5, 0.0, 2.0 + LIFT, -4.6, 0.0, 0.0, dark_mat); // 砲座
    let gtube_mesh = meshes.add(
        ConicalFrustum {
            radius_top: 0.045,
            radius_bottom: 0.06,
            height: 1.3,
        }
        .mesh()
        .resolution(6),
    );
    part(
        commands,
        root,
        gtube_mesh,
        dark_mat.clone(),
        Transform {
            translation: Vec3::new(0.0, 2.35 + LIFT, -5.2),
            rotation: Quat::from_rotation_x(FRAC_PI_2 - 0.1),
            ..default()
        },
    );
    let shield_mesh = meshes.add(Cuboid::new(0.7, 0.45, 0.08));
    part(
        commands,
        root,
        shield_mesh,
        dark_mat.clone(),
        Transform::from_xyz(0.0, 2.4 + LIFT, -4.85),
    );

    /* --- 航海灯(左舷=赤・右舷=緑) --- */
    for (x, col) in [(-1.3f32, 0xff3b30u32), (1.3, 0x35d655)] {
        let nav_color = hex(col);
        let nav_mat = materials.add(StandardMaterial {
            base_color: nav_color,
            emissive: nav_color.to_linear() * 0.25,
            ..default()
        });
        let nav_mesh = meshes.add(Sphere::new(0.09).mesh().uv(6, 5));
        let nl = part(
            commands,
            root,
            nav_mesh,
            nav_mat.clone(),
            Transform::from_xyz(x, 2.5, 1.5),
        );
        commands.entity(nl).insert(BoatLamp {
            mat: nav_mat,
            color: nav_color,
        });
        // 支柱(甲板から灯まで。宙に浮かないように)
        cyl!(0.025, 0.025, 0.42, x, 2.27, 1.5, 0.0, 0.0, dark_mat);
    }

    // ランタン(夜に intensity が上がる)
    commands.spawn((
        PointLight {
            color: hex(0xfff0b8),
            intensity: 0.0,
            range: 20.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 3.4, 0.2),
        LanternLight,
        ChildOf(root),
    ));

    root
}
