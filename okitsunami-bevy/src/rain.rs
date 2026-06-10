//! 雨(風に流されるラインの筋)— TS版 rain.ts の移植
//!
//! - LineList メッシュ(520本×2頂点)を毎フレーム書き換える
//!   (Assets<Mesh> から取得して ATTRIBUTE_POSITION を更新)
//! - マテリアルは unlit の StandardMaterial(淡青 0xa8becc、alpha_mode: Blend で雨量に応じ不透明度)
//! - drops 状態(各滴のカメラ相対位置)は RainState リソースに保持
//! - world.rain_amt が 0.02 未満なら Visibility::Hidden
#![allow(dead_code)]

use crate::core::RainLines;
use crate::wind::Wind;
use crate::world::WorldState;
use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use rand::random;

/// 雨滴の本数(PC向けに増量)
pub const RAIN_N: usize = 520;

#[derive(Resource)]
pub struct RainState {
    /// 各滴のカメラ相対位置
    pub drops: Vec<Vec3>,
}

impl Default for RainState {
    fn default() -> Self {
        // TS版 buildRain の初期分布(x,z: ±35, y: 0..40)
        let drops = (0..RAIN_N)
            .map(|_| {
                Vec3::new(
                    (random::<f32>() - 0.5) * 70.0,
                    random::<f32>() * 40.0,
                    (random::<f32>() - 0.5) * 70.0,
                )
            })
            .collect();
        Self { drops }
    }
}

/// 起動時:雨のLineListメッシュをspawn(初期は非表示・不透明度0)
pub fn spawn_rain(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // RAIN_N 本 × 2頂点。毎フレームCPUから書き換えるので MAIN_WORLD も保持する
    let mut mesh = Mesh::new(
        PrimitiveTopology::LineList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0_f32, 0.0, 0.0]; RAIN_N * 2],
    );

    // 淡青のライン。雨量に応じて update_rain が alpha を書き換える
    let mat = materials.add(StandardMaterial {
        base_color: Color::srgba_u8(0xa8, 0xbe, 0xcc, 0),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(mat),
        Transform::IDENTITY,
        Visibility::Hidden,
        NoFrustumCulling, // TS版 frustumCulled = false
        NotShadowCaster,
        NotShadowReceiver,
        RainLines,
    ));
}

/// 毎フレーム:落下・リスポーン・カメラ相対→ワールド頂点書き込み(TS版 updateRain)
pub fn update_rain(
    time: Res<Time>,
    wind: Res<Wind>,
    world: Res<WorldState>,
    mut state: ResMut<RainState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cam: Query<&Transform, With<Camera3d>>,
    mut query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &mut Visibility), With<RainLines>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mesh3d, mat3d, mut visibility)) = query.single_mut() else {
        return;
    };
    let amt = world.rain_amt;
    let visible = amt > 0.02;
    let was_visible = *visibility != Visibility::Hidden;
    if visible != was_visible {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    // 無雨時はマテリアル書き込みもしない(常時GPU再準備を避ける)
    if !visible {
        return;
    }
    if let Some(mat) = materials.get_mut(&mat3d.0) {
        mat.base_color.set_alpha(amt * 0.45);
    }

    let wv = wind.vec();
    let vx = wv.x * 0.8;
    let vy = -24.0_f32;
    let vz = wv.y * 0.8;
    let len = 0.05; // 筋の長さ係数

    let Ok(cam_tf) = cam.single() else { return };
    let (cx, cy, cz) = (
        cam_tf.translation.x,
        cam_tf.translation.y,
        cam_tf.translation.z,
    );

    let Some(mesh) = meshes.get_mut(&mesh3d.0) else {
        return;
    };
    let Some(VertexAttributeValues::Float32x3(p)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };

    for (i, d) in state.drops.iter_mut().enumerate() {
        let mut x = d.x;
        let mut y = d.y;
        let mut z = d.z;
        x += vx * dt;
        y += vy * dt;
        z += vz * dt;
        if y < -6.0 {
            x = (random::<f32>() - 0.5) * 70.0;
            z = (random::<f32>() - 0.5) * 70.0;
            y = 22.0 + random::<f32>() * 18.0;
        }
        *d = Vec3::new(x, y, z);
        let wx = cx + x;
        let wy = cy + y - 12.0;
        let wz = cz + z;
        p[i * 2] = [wx, wy, wz];
        p[i * 2 + 1] = [wx + vx * len, wy + vy * len, wz + vz * len];
    }
}
