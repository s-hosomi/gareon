//! 空ドーム:時間帯・雲量・星・月・稲妻に対応
//! TS版 okitsunami/src/game/sky.ts の移植。
//!
//! 実装エージェントへ:
//! - ocean.rs と同じパターンで実装する(固定ハンドル+Shader::from_wgsl+AsBindGroup+specialize)
//! - GLSLフラグメントを WGSL に忠実移植(太陽・月・星・fbm雲・フラッシュ・srgb()ヘルパー)
//!   ※GLSLの smoothstep(a,b,x) で a>b の箇所は WGSLでは未定義 → `1.0 - smoothstep(b,a,x)` に書き換えること
//! - 頂点シェーダー: 方向ベクトル(=ローカル位置)を varying で渡すだけ。
//!   クリップ座標は position_world_to_clip(vertex + sky.center) を使い、centerはカメラ位置
//! - ドームは半径900のUV球。specializeで cull_mode = None(内側から見る)
//! - 深度: ドームが海や船を隠さないよう、specializeで
//!   `descriptor.depth_stencil.as_mut().map(|d| d.depth_write_enabled = false)` とし、
//!   さらに頂点出力のclip位置zをfar側に寄せる必要はない(半径900で十分遠い)
//! - sync_sky_uniforms が WorldState から毎フレーム色・方向を転送し、
//!   center をカメラのxyz(ドームがカメラ追従=どこまで航海しても破綻しない。TS版の改良点)
#![allow(dead_code)]

use crate::core::SkyDome;
use crate::world::WorldState;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderRef, ShaderType, SpecializedMeshPipelineError,
};

pub const SKY_SHADER_HANDLE: Handle<Shader> =
    Handle::weak_from_u128(0x6f6b_6974_7375_6e61_6d69_0002_0000_0001);

/// WGSL側 `struct SkyUniforms` と同レイアウト
#[derive(ShaderType, Clone, Copy)]
pub struct SkyUniforms {
    pub sun_dir: Vec3,
    pub time: f32,
    pub moon_dir: Vec3,
    pub cloud_cover: f32,
    pub horizon: Vec3,
    pub star_amt: f32,
    pub mid: Vec3,
    pub night: f32,
    pub zenith: Vec3,
    pub flash: f32,
    pub sun_glow: Vec3,
    pub _pad0: f32,
    pub cloud_lit: Vec3,
    pub _pad1: f32,
    pub cloud_shadow: Vec3,
    pub _pad2: f32,
    /// ドーム中心(=カメラ位置)
    pub center: Vec3,
    pub _pad3: f32,
}

impl Default for SkyUniforms {
    fn default() -> Self {
        Self {
            sun_dir: Vec3::new(-0.6, 0.32, -0.35).normalize(),
            time: 0.0,
            moon_dir: Vec3::new(0.6, 0.4, 0.35).normalize(),
            cloud_cover: 0.3,
            horizon: Vec3::new(0.93, 0.83, 0.69),
            star_amt: 0.0,
            mid: Vec3::new(0.6, 0.76, 0.83),
            night: 0.0,
            zenith: Vec3::new(0.24, 0.42, 0.59),
            flash: 0.0,
            sun_glow: Vec3::new(1.0, 0.85, 0.63),
            _pad0: 0.0,
            cloud_lit: Vec3::new(1.0, 0.94, 0.86),
            _pad1: 0.0,
            cloud_shadow: Vec3::new(0.55, 0.57, 0.6),
            _pad2: 0.0,
            center: Vec3::ZERO,
            _pad3: 0.0,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub u: SkyUniforms,
}

impl Material for SkyMaterial {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(SKY_SHADER_HANDLE)
    }
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(SKY_SHADER_HANDLE)
    }
    fn specialize(
        _pipeline: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        if let Some(d) = descriptor.depth_stencil.as_mut() {
            d.depth_write_enabled = false;
        }
        Ok(())
    }
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            SKY_SHADER_HANDLE.id(),
            Shader::from_wgsl(sky_shader_source(), "okitsunami/sky.wgsl"),
        );
        app.add_plugins(MaterialPlugin::<SkyMaterial>::default());
    }
}

/// 起動時:空ドームをスポーン(半径900のUV球+NoFrustumCulling+SkyDomeマーカー)
pub fn spawn_sky(
    mut _commands: Commands,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<SkyMaterial>>,
) {
    todo!("UV球(Sphere::new(900.0)).mesh().uv(48, 28) をspawnする。NoFrustumCulling必須")
}

/// 毎フレーム:WorldState→uniforms 転送 + ドーム中心をカメラに追従
pub fn sync_sky_uniforms(
    _time: Res<Time>,
    _world: Res<WorldState>,
    _cam: Query<&Transform, With<Camera3d>>,
    mut _materials: ResMut<Assets<SkyMaterial>>,
    _query: Query<&MeshMaterial3d<SkyMaterial>, With<SkyDome>>,
) {
    todo!("ocean.rs の sync_ocean_uniforms と同パターン。WorldState の colors/sun_dir/moon_dir/cloud_cover/pal_star/night/flash を転送")
}

/// WGSLソース(TS版 sky.ts の GLSL を移植)
fn sky_shader_source() -> String {
    todo!("ocean.rs の ocean_shader_source() を手本に、sky.ts のvertex/fragmentシェーダーをWGSL化する")
}
