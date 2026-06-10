//! 船モデル共通のメッシュ生成ヘルパー
//! THREE.ExtrudeGeometry / lineCyl / makeSquareSail の代替
#![allow(dead_code)]

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;

/// 2次ベジェ(THREE.Shape.quadraticCurveTo相当)を n 分割サンプリング
/// 戻り値は from を含まず to を含む
pub fn quad_curve(from: Vec2, ctrl: Vec2, to: Vec2, n: usize) -> Vec<Vec2> {
    (1..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = from.lerp(ctrl, t);
            let b = ctrl.lerp(to, t);
            a.lerp(b, t)
        })
        .collect()
}

/// 2D外形(XZ平面、Zが奥行き)をY方向に押し出した船体メッシュ。
/// THREE.ExtrudeGeometry { depth, bevel } の簡易版:
/// 上面(y=depth)、側面、下側ベベル(輪郭をbevel_size内側に縮めてbevel_thickness下げる)、底面。
/// outline は時計回り/反時計回りどちらでも可(法線は自動推定しない簡易実装なので
/// 見た目がおかしい場合は outline の向きを反転して使うこと)。
/// 凸に近い外形(船の平面形)を想定し、キャップは重心からの扇形分割。
pub fn extrude_hull(outline: &[Vec2], depth: f32, bevel_thickness: f32, bevel_size: f32) -> Mesh {
    let n = outline.len();
    let centroid: Vec2 = outline.iter().copied().sum::<Vec2>() / n as f32;

    // THREE.ExtrudeGeometry のベベル意味論:
    //   本体断面(y=0..depth)は輪郭を bevelSize だけ「外側」に拡張し、
    //   両端(y=-bevelThickness と y=depth+bevelThickness)で元の輪郭へテーパーする。
    // 各頂点の外向きオフセット方向(隣接2辺の左法線のマイター。THREE getBevelVec相当)
    let outward: Vec<Vec2> = (0..n)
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
            // 巻き向きに依らず常に外向きへ(重心から離れる側)
            if dir.dot(cur - centroid) < 0.0 {
                dir = -dir;
            }
            // マイター長(鋭角の食い込み・暴れ防止に上限)
            let miter = (1.0 / n1.dot(dir).abs().max(0.5)).min(2.0);
            dir * miter
        })
        .collect();

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // (オフセット量, y) のプロファイルを上から下へ並べる
    let beveled = bevel_thickness > 1e-6 || bevel_size > 1e-6;
    let bsegs = 2usize;
    let mut profile: Vec<(f32, f32)> = Vec::new();
    if beveled {
        profile.push((0.0, depth + bevel_thickness)); // 上端(元輪郭)
        for s in 1..=bsegs {
            let u = s as f32 / bsegs as f32 * std::f32::consts::FRAC_PI_2;
            profile.push((bevel_size * u.sin(), depth + bevel_thickness * u.cos()));
        }
        profile.push((bevel_size, 0.0)); // 本体下端(拡張輪郭)
        for s in 1..=bsegs {
            let u = s as f32 / bsegs as f32 * std::f32::consts::FRAC_PI_2;
            profile.push((bevel_size * u.cos(), -bevel_thickness * u.sin()));
        }
        // 最終: (0, -bevel_thickness) = 下端(元輪郭)
    } else {
        profile.push((0.0, depth));
        profile.push((0.0, 0.0));
    }

    let ring = |off: f32, y: f32, positions: &mut Vec<[f32; 3]>| -> u32 {
        let start = positions.len() as u32;
        for (i, p) in outline.iter().enumerate() {
            let q = *p + outward[i] * off;
            positions.push([q.x, y, q.y]);
        }
        start
    };
    let rings: Vec<u32> = profile
        .iter()
        .map(|&(off, y)| ring(off, y, &mut positions))
        .collect();

    let quad = |indices: &mut Vec<u32>, a0: u32, a1: u32, b0: u32, b1: u32| {
        indices.extend_from_slice(&[a0, b0, a1, a1, b0, b1]);
    };
    for r in 0..rings.len() - 1 {
        let a = rings[r];
        let b = rings[r + 1];
        for i in 0..n as u32 {
            let j = (i + 1) % n as u32;
            quad(&mut indices, a + i, a + j, b + i, b + j);
        }
    }
    // 上面キャップ(重心扇形・+Y向き)
    let top = rings[0];
    let top_y = profile[0].1;
    let c_top = positions.len() as u32;
    positions.push([centroid.x, top_y, centroid.y]);
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        indices.extend_from_slice(&[c_top, top + i, top + j]);
    }
    // 底面キャップ(-Y向き)
    let bot = *rings.last().unwrap();
    let bot_y = profile.last().unwrap().1;
    let c_bot = positions.len() as u32;
    positions.push([centroid.x, bot_y, centroid.y]);
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        indices.extend_from_slice(&[c_bot, bot + j, bot + i]);
    }

    // UV: 周回方向×高さの簡易マッピング(板張り/鋼板テクスチャ用)
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[0] + p[2]) * 0.08, p[1] * 0.25])
        .collect();

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// 2点間を結ぶ細い円柱(マスト・ロープ用)の Transform を計算。
/// 共有の単位円柱メッシュ(半径1・高さ1・Y軸沿い)に適用する。
pub fn line_transform(a: Vec3, b: Vec3, r: f32) -> Transform {
    let d = b - a;
    let len = d.length().max(1e-5);
    Transform {
        translation: (a + b) * 0.5,
        rotation: Quat::from_rotation_arc(Vec3::Y, d / len),
        scale: Vec3::new(r, len, r),
    }
}

/// 風をはらんで膨らんだ横帆(makeSquareSail相当)。
/// XY平面の w×h グリッドを -Z 方向に bulge だけ膨らませる。
pub fn square_sail_mesh(w: f32, h: f32, bulge: f32) -> Mesh {
    let nx = 8usize;
    let ny = 6usize;
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for iy in 0..=ny {
        for ix in 0..=nx {
            let u = ix as f32 / nx as f32;
            let v = iy as f32 / ny as f32;
            let x = (u - 0.5) * w;
            let y = (v - 0.5) * h;
            let z = -(u * std::f32::consts::PI).sin() * (v * std::f32::consts::PI).sin() * bulge;
            positions.push([x, y, z]);
            uvs.push([u, 1.0 - v]);
        }
    }
    let stride = (nx + 1) as u32;
    for iy in 0..ny as u32 {
        for ix in 0..nx as u32 {
            let i0 = iy * stride + ix;
            indices.extend_from_slice(&[i0, i0 + 1, i0 + stride, i0 + 1, i0 + stride + 1, i0 + stride]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// 三角形/四角形の帆(スパンカー・ジブ用)。頂点列からインデックス付きメッシュを作る
pub fn poly_sail_mesh(verts: &[Vec3], tris: &[[u32; 3]]) -> Mesh {
    let positions: Vec<[f32; 3]> = verts.iter().map(|v| [v.x, v.y, v.z]).collect();
    let uvs: Vec<[f32; 2]> = verts.iter().map(|v| [v.x * 0.2 + v.z * 0.2, v.y * 0.15]).collect();
    let mut indices: Vec<u32> = Vec::new();
    for t in tris {
        indices.extend_from_slice(t);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// 折れ線群を1つのラインメッシュ(LineList)にまとめる(手すり・索具・レーダー用)
pub fn line_segments_mesh(points: &[Vec3]) -> Mesh {
    let positions: Vec<[f32; 3]> = points.iter().map(|v| [v.x, v.y, v.z]).collect();
    let mut mesh = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh
}
