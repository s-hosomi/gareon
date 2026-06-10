//! 稲妻のボルト(ジグザグ+枝分かれ)— TS版 lightning.ts の移植
//!
//! - LineList メッシュ(24セグメント×2頂点)。マテリアルは unlit + 加算ブレンド
//! - world.strike_requested を消費して strike を実行(TS版 strikeLightning)
//! - world.bolt_life に応じて不透明度を毎フレーム更新(TS版 updateWorld 内の処理もここで行う)
//! - 雷鳴キューへの push(dist/340, clamp(85/dist,0.18,1))は world.thunder_queue へ
#![allow(dead_code)]

use crate::core::{LightningBolt, PlayerShip};
use crate::util::clamp;
use crate::world::WorldState;
use bevy::pbr::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::view::NoFrustumCulling;
use rand::random;

/// ボルトのセグメント数(本幹9+枝4+予備)
pub const BOLT_SEGS: usize = 24;

/// 起動時:稲妻のLineListメッシュをspawn(初期Hidden)
pub fn spawn_lightning(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 24セグメント × 2頂点。strike時にCPUから書き換える
    let mut mesh = Mesh::new(
        PrimitiveTopology::LineList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0_f32, 0.0, 0.0]; BOLT_SEGS * 2],
    );

    // ほぼ白(0xeef4ff)・加算ブレンド。alpha が輝度として効く
    let mat = materials.add(StandardMaterial {
        base_color: Color::srgba_u8(0xee, 0xf4, 0xff, 0),
        unlit: true,
        alpha_mode: AlphaMode::Add,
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
        LightningBolt,
    ));
}

/// TS版 strikeLightning:ジグザグの本幹+枝分かれを頂点バッファに書き込む
fn strike_lightning(world: &mut WorldState, ship: &PlayerShip, p: &mut [[f32; 3]]) {
    let ang = random::<f32>() * std::f32::consts::PI * 2.0;
    let dist = 90.0 + random::<f32>() * 230.0;
    let mut x = ship.x + ang.sin() * dist;
    let mut z = ship.z + ang.cos() * dist;
    let mut seg = 0_usize;
    let mut y = 115.0_f32;
    let branch_at = 3 + (random::<f32>() * 3.0).floor() as i32;
    let (mut br_x, mut br_y, mut br_z) = (0.0_f32, -300.0_f32, 0.0_f32);
    // 本幹(空から海面へジグザグに降りる)
    let mut i = 0;
    while i < 9 && seg < BOLT_SEGS {
        let ny = y - 115.0 / 9.0;
        let nx = x + (random::<f32>() - 0.5) * 9.0;
        let nz = z + (random::<f32>() - 0.5) * 9.0;
        p[seg * 2] = [x, y, z];
        p[seg * 2 + 1] = [nx, ny, nz];
        if i == branch_at {
            br_x = nx;
            br_y = ny;
            br_z = nz;
        }
        x = nx;
        z = nz;
        y = ny;
        seg += 1;
        i += 1;
    }
    // 枝分かれ
    let (mut cx, mut cy, mut cz) = (br_x, br_y, br_z);
    let mut i = 0;
    while i < 4 && seg < BOLT_SEGS {
        let ny = cy - 9.0;
        let nx = cx + 4.0 + (random::<f32>() - 0.5) * 8.0;
        let nz = cz + (random::<f32>() - 0.5) * 8.0;
        p[seg * 2] = [cx, cy, cz];
        p[seg * 2 + 1] = [nx, ny, nz];
        cx = nx;
        cz = nz;
        cy = ny;
        seg += 1;
        i += 1;
    }
    // 余ったセグメントは海面下に退避
    while seg < BOLT_SEGS {
        p[seg * 2] = [0.0, -200.0, 0.0];
        p[seg * 2 + 1] = [0.0, -200.0, 0.0];
        seg += 1;
    }
    world.bolt_life = 0.22;
    world.flash = 1.0;
    // 雷鳴は距離分だけ遅れて届く
    world
        .thunder_queue
        .push((dist / 340.0, clamp(85.0 / dist, 0.18, 1.0)));
}

/// 毎フレーム:strike_requested の消費と bolt_life の減衰・ちらつき表示
pub fn update_lightning(
    time: Res<Time>,
    mut world: ResMut<WorldState>,
    ship: Res<PlayerShip>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut query: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &mut Visibility), With<LightningBolt>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mesh3d, mat3d, mut visibility)) = query.single_mut() else {
        return;
    };

    // --- 発生要求の消費(TS版 strikeLightning 呼び出し相当) ---
    if world.strike_requested {
        world.strike_requested = false;
        if let Some(mesh) = meshes.get_mut(&mesh3d.0) {
            if let Some(VertexAttributeValues::Float32x3(p)) =
                mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            {
                strike_lightning(&mut world, &ship, p);
            }
        }
    }

    // --- 寿命の減衰とちらつき(TS版 updateWorld 内の処理) ---
    if world.bolt_life > 0.0 {
        world.bolt_life -= dt;
        if let Some(mat) = materials.get_mut(&mat3d.0) {
            mat.base_color
                .set_alpha((world.bolt_life.max(0.0) / 0.22) * (0.55 + random::<f32>() * 0.45));
        }
        *visibility = if world.bolt_life > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        // 消える間際にもう一度空を光らせる(リターンストローク)
        if world.bolt_life < 0.12 && world.bolt_life > 0.08 {
            world.flash = world.flash.max(0.65);
        }
    }
}
