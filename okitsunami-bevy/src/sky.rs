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
use bevy::render::view::NoFrustumCulling;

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
/// TS版 buildSky():SphereGeometry(900, 48, 28) + BackSide ShaderMaterial 相当
pub fn spawn_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let mesh = meshes.add(Sphere::new(900.0).mesh().uv(48, 28));
    let mat = materials.add(SkyMaterial {
        u: SkyUniforms::default(),
    });
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::IDENTITY,
        // ドーム中心は頂点シェーダーでカメラに追従するため、AABBカリングは無効化
        NoFrustumCulling,
        SkyDome,
    ));
}

/// 毎フレーム:WorldState→uniforms 転送 + ドーム中心をカメラに追従
pub fn sync_sky_uniforms(
    time: Res<Time>,
    world: Res<WorldState>,
    cam: Query<&Transform, With<Camera3d>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    query: Query<&MeshMaterial3d<SkyMaterial>, With<SkyDome>>,
) {
    let Ok(handle) = query.single() else { return };
    let Some(mat) = materials.get_mut(&handle.0) else { return };
    let u = &mut mat.u;
    u.time = time.elapsed_secs();
    // 世界システムからの方向・色(world.rs の update_world が WorldState を更新する)
    u.sun_dir = world.sun_dir;
    u.moon_dir = world.moon_dir;
    u.cloud_cover = world.cloud_cover;
    u.star_amt = world.pal_star;
    u.night = world.night;
    u.flash = world.flash;
    u.horizon = world.colors.horizon;
    u.mid = world.colors.mid;
    u.zenith = world.colors.zenith;
    u.sun_glow = world.colors.glow;
    u.cloud_lit = world.colors.cloud_lit;
    u.cloud_shadow = world.colors.cloud_shadow;
    // ドーム中心はカメラ位置に追従(どこまで航海しても破綻しない。TS版の改良点)
    if let Ok(t) = cam.single() {
        u.center = t.translation;
    }
}

/// WGSLソース(TS版 sky.ts の GLSL を移植)
fn sky_shader_source() -> String {
    r#"
#import bevy_pbr::view_transformations::position_world_to_clip

struct SkyUniforms {
    sun_dir: vec3<f32>,
    time: f32,
    moon_dir: vec3<f32>,
    cloud_cover: f32,
    horizon: vec3<f32>,
    star_amt: f32,
    mid: vec3<f32>,
    night: f32,
    zenith: vec3<f32>,
    flash: f32,
    sun_glow: vec3<f32>,
    _pad0: f32,
    cloud_lit: vec3<f32>,
    _pad1: f32,
    cloud_shadow: vec3<f32>,
    _pad2: f32,
    // ドーム中心(=カメラ位置)
    center: vec3<f32>,
    _pad3: f32,
}

@group(2) @binding(0) var<uniform> sky: SkyUniforms;

// 直書き色をリニア空間へ(uniform色はRust側で変換済み。トーンマップはBevyのポストパス)
fn srgb(c: vec3<f32>) -> vec3<f32> {
    return pow(c, vec3(2.2));
}

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i), hash2(i + vec2(1.0, 0.0)), f.x),
        mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), f.x),
        f.y,
    );
}

fn fbm(p_in: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var p = p_in;
    for (var i = 0; i < 5; i++) {
        v += a * noise2(p);
        p = p * 2.13 + vec2(17.0, 9.0);
        a *= 0.5;
    }
    return v;
}

struct Vertex {
    @location(0) position: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    // 方向ベクトル(=ドームのローカル位置)
    @location(0) v_pos: vec3<f32>,
};

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    out.v_pos = v.position;
    // ドーム中心をカメラ位置へ平行移動(半径900で十分遠いのでzいじりは不要)
    out.clip_position = position_world_to_clip(v.position + sky.center);
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.v_pos);
    let h = dir.y;
    var c = mix(sky.horizon, sky.mid, smoothstep(0.0, 0.18, h));
    c = mix(c, sky.zenith, smoothstep(0.18, 0.65, h));

    // 太陽(地平線下に沈むと消える)
    let sun_up = smoothstep(-0.12, 0.02, sky.sun_dir.y);
    let sd = max(dot(dir, sky.sun_dir), 0.0);
    c += sky.sun_glow * smoothstep(0.9992, 0.9997, sd) * 3.5 * sun_up;
    c += sky.sun_glow * pow(sd, 160.0) * 1.2 * sun_up;
    c += sky.sun_glow * pow(sd, 6.0) * 0.25 * sun_up;

    // 月(夜のみ)
    let md = max(dot(dir, sky.moon_dir), 0.0);
    c += srgb(vec3(0.93, 0.96, 1.05)) * smoothstep(0.99955, 0.99985, md) * 2.4 * sky.night;
    c += srgb(vec3(0.55, 0.65, 0.88)) * pow(md, 90.0) * 0.5 * sky.night;

    // 星(夜・天頂付近ほど多い・またたき)
    if sky.star_amt > 0.01 && dir.y > 0.0 {
        let sp = dir * 230.0;
        let cell = floor(sp.xz) + floor(sp.y) * vec2(13.0, 7.0);
        let hs = hash2(cell);
        var star = smoothstep(0.9962, 0.9995, hs);
        // GLSLの smoothstep(0.5, 0.05, x) は a>b → 1.0 - smoothstep(0.05, 0.5, x)
        star *= 1.0 - smoothstep(0.05, 0.5, length(fract(sp.xz) - 0.5));
        let tw = 0.6 + 0.4 * sin(sky.time * 2.5 + hs * 60.0);
        c += srgb(vec3(0.9, 0.93, 1.0)) * star * tw * sky.star_amt
           * smoothstep(0.03, 0.2, dir.y) * 1.6;
    }

    // 流れる雲(雲量で被覆が変化、稲妻で内側から光る)
    if dir.y > 0.02 {
        var uv = dir.xz / (dir.y + 0.14) * 0.5;
        uv += vec2(sky.time * 0.005, sky.time * 0.002);
        let cl = fbm(uv * 1.5);
        let th = mix(0.80, 0.34, sky.cloud_cover);
        let cover = smoothstep(th, th + 0.22, cl);
        let fade = smoothstep(0.02, 0.22, dir.y);
        let lit = fbm(uv * 1.5 + sky.sun_dir.xz * 0.22);
        var cloud_col = mix(sky.cloud_shadow, sky.cloud_lit, smoothstep(0.35, 0.85, lit));
        cloud_col += srgb(vec3(0.85, 0.9, 1.0)) * sky.flash * 0.9;
        c = mix(c, cloud_col, cover * fade * 0.92);
    }

    // 全天のフラッシュと水平線の霞
    c += srgb(vec3(0.8, 0.85, 0.95)) * sky.flash * 0.18;
    c = mix(c, sky.horizon, (1.0 - smoothstep(0.0, 0.12, abs(h))) * 0.28);
    return vec4(c, 1.0);
}
"#
    .to_string()
}
