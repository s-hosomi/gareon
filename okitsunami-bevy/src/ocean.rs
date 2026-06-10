//! 海面:ゲルストナー波・さざ波法線・泡残留・航跡・ケルビン波
//! TS版 ocean.ts に対応。波の式は waves.rs の wave_wgsl()(CPUと単一ソース)。
//!
//! ★カスタムMaterialのリファレンス実装。sky.rs はこのパターンを踏襲すること:
//!   - `Handle::weak_from_u128` の固定ハンドルに `Shader::from_wgsl` で文字列シェーダーを登録
//!   - `AsBindGroup` の #[uniform(0)] に ShaderType 構造体(WGSL側と同レイアウト)
//!   - specialize で cull_mode を無効化
//!   - エンティティに NoFrustumCulling(頂点変位でAABBが狂うため)
#![allow(dead_code)]

use crate::core::{CamOrbit, OceanMesh, PlayerShip};
use crate::util::clamp;
use crate::waves::{wave_wgsl, WaveState, NW};
use crate::wind::Wind;
use crate::world::WorldState;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderRef, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::view::NoFrustumCulling;

pub const SEA_SIZE: f32 = 720.0;
pub const SEA_SEG: u32 = 240;

pub const OCEAN_SHADER_HANDLE: Handle<Shader> =
    Handle::weak_from_u128(0x6f6b_6974_7375_6e61_6d69_0001_0000_0001);

/// WGSL側の `struct OceanUniforms` と同レイアウト(std140)
#[derive(ShaderType, Clone, Copy)]
pub struct OceanUniforms {
    /// dirs[i] = (dir_x, dir_z, amp, 0)
    pub dirs: [Vec4; NW],
    /// k_omega[i] = (k, omega, 0, 0)
    pub k_omega: [Vec4; NW],
    /// trail[i] = (x, z, strength, 0) — 航跡20点
    pub trail: [Vec4; 20],
    pub center: Vec2,
    pub boat_pos: Vec2,
    pub boat_dir: Vec2,
    pub wind_dir: Vec2,
    pub sun_dir: Vec3,
    pub time: f32,
    pub sun_col: Vec3,
    pub speed: f32,
    pub horizon_col: Vec3,
    pub night: f32,
    pub mid_col: Vec3,
    pub flash: f32,
    pub fog_color: Vec3,
    pub fog_near: f32,
    pub fog_far: f32,
    pub _pad0: f32,
    pub _pad1: f32,
    pub _pad2: f32,
}

impl Default for OceanUniforms {
    fn default() -> Self {
        Self {
            dirs: [Vec4::ZERO; NW],
            k_omega: [Vec4::ZERO; NW],
            trail: [Vec4::ZERO; 20],
            center: Vec2::ZERO,
            boat_pos: Vec2::ZERO,
            boat_dir: Vec2::Y,
            wind_dir: Vec2::Y,
            sun_dir: Vec3::new(-0.6, 0.32, -0.35).normalize(),
            time: 0.0,
            sun_col: Vec3::new(1.0, 0.94, 0.85),
            speed: 0.0,
            horizon_col: Vec3::new(0.93, 0.83, 0.69),
            night: 0.0,
            mid_col: Vec3::new(0.6, 0.76, 0.83),
            flash: 0.0,
            fog_color: Vec3::new(0.62, 0.77, 0.81),
            fog_near: 90.0,
            fog_far: 460.0,
            _pad0: 0.0,
            _pad1: 0.0,
            _pad2: 0.0,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct OceanMaterial {
    #[uniform(0)]
    pub u: OceanUniforms,
}

impl Material for OceanMaterial {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(OCEAN_SHADER_HANDLE)
    }
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(OCEAN_SHADER_HANDLE)
    }
    fn specialize(
        _pipeline: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// プラグイン:シェーダー登録 + Material登録
pub struct OceanPlugin;

impl Plugin for OceanPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(
                OCEAN_SHADER_HANDLE.id(),
                Shader::from_wgsl(ocean_shader_source(), "okitsunami/ocean.wgsl"),
            );
        app.add_plugins(MaterialPlugin::<OceanMaterial>::default());
    }
}

/// 起動時:海面メッシュをスポーン
pub fn spawn_ocean(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<OceanMaterial>>,
) {
    let mesh = meshes.add(
        Plane3d::default()
            .mesh()
            .size(SEA_SIZE, SEA_SIZE)
            .subdivisions(SEA_SEG),
    );
    let mat = materials.add(OceanMaterial {
        u: OceanUniforms::default(),
    });
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::IDENTITY,
        NoFrustumCulling,
        OceanMesh,
    ));
}

/* ========== 航跡の記録(TS版 trail.ts) ========== */

#[derive(Resource)]
pub struct Trail {
    pub pts: [(f32, f32, f32); 20], // x, z, strength
    pub timer: f32,
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            pts: [(0.0, 0.0, 0.0); 20],
            timer: 0.0,
        }
    }
}

pub fn update_trail(time: Res<Time>, ship: Res<PlayerShip>, mut trail: ResMut<Trail>) {
    let dt = time.delta_secs().min(0.05);
    let s = ship.heading.sin();
    let c = ship.heading.cos();
    let sx = ship.x - s * (ship.def.l + 1.2);
    let sz = ship.z - c * (ship.def.l + 1.2); // 船尾の位置
    let str_ = clamp(ship.speed * 0.28, 0.0, 1.0);
    trail.timer += dt;
    if trail.timer >= 0.3 {
        // 0.3秒ごとに航路を記録
        trail.timer = 0.0;
        for i in (1..20).rev() {
            trail.pts[i] = trail.pts[i - 1];
        }
    }
    // 先頭の点は常に現在の船尾を追う
    trail.pts[0] = (sx, sz, str_);
}

/* ========== 毎フレームのuniform転送 ========== */

pub fn sync_ocean_uniforms(
    time: Res<Time>,
    ship: Res<PlayerShip>,
    wind: Res<Wind>,
    waves: Res<WaveState>,
    world: Res<WorldState>,
    trail: Res<Trail>,
    _cam: Res<CamOrbit>,
    mut materials: ResMut<Assets<OceanMaterial>>,
    query: Query<&MeshMaterial3d<OceanMaterial>, With<OceanMesh>>,
) {
    let Ok(handle) = query.single() else { return };
    let Some(mat) = materials.get_mut(&handle.0) else { return };
    let u = &mut mat.u;
    u.time = time.elapsed_secs();
    for i in 0..NW {
        let w = &waves.0[i];
        u.dirs[i] = Vec4::new(w.dir_x, w.dir_z, w.amp, 0.0);
        u.k_omega[i] = Vec4::new(w.k, w.omega, 0.0, 0.0);
    }
    for i in 0..20 {
        let (x, z, s) = trail.pts[i];
        u.trail[i] = Vec4::new(x, z, s, 0.0);
    }
    u.center = Vec2::new(ship.x, ship.z);
    u.boat_pos = Vec2::new(ship.x, ship.z);
    u.boat_dir = Vec2::new(ship.heading.sin(), ship.heading.cos());
    u.wind_dir = Vec2::new(wind.dir.sin(), wind.dir.cos());
    u.speed = ship.speed;
    // 世界システムからの色(world.rs の update_world が WorldState を更新する)
    u.sun_dir = world.active_dir;
    u.sun_col = world.ocean_sun_col;
    u.horizon_col = world.colors.horizon;
    u.mid_col = world.colors.mid;
    u.night = world.night;
    u.flash = world.flash;
    u.fog_color = world.colors.fog;
    u.fog_near = world.fog_near;
    u.fog_far = world.fog_far;
}

/* ========== WGSL(GLSL版 ocean.ts のシェーダーを移植) ========== */

fn ocean_shader_source() -> String {
    let wave_chunk = wave_wgsl();
    format!(
        r#"
#import bevy_pbr::view_transformations::position_world_to_clip
#import bevy_pbr::mesh_view_bindings::view

struct OceanUniforms {{
    dirs: array<vec4<f32>, {nw}>,
    k_omega: array<vec4<f32>, {nw}>,
    trail: array<vec4<f32>, 20>,
    center: vec2<f32>,
    boat_pos: vec2<f32>,
    boat_dir: vec2<f32>,
    wind_dir: vec2<f32>,
    sun_dir: vec3<f32>,
    time: f32,
    sun_col: vec3<f32>,
    speed: f32,
    horizon_col: vec3<f32>,
    night: f32,
    mid_col: vec3<f32>,
    flash: f32,
    fog_color: vec3<f32>,
    fog_near: f32,
    fog_far: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
}}

@group(2) @binding(0) var<uniform> ocean: OceanUniforms;

{wave_chunk}

// 直書き色をリニア空間へ(トーンマップはBevyのポストパスで適用)
fn srgb(c: vec3<f32>) -> vec3<f32> {{
    return pow(c, vec3(2.2));
}}

fn hash2(p: vec2<f32>) -> f32 {{
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}}

fn noise2(p: vec2<f32>) -> f32 {{
    let i = floor(p);
    var f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash2(i), hash2(i + vec2(1.0, 0.0)), f.x),
        mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), f.x),
        f.y,
    );
}}

struct Vertex {{
    @location(0) position: vec3<f32>,
}};

struct VertexOutput {{
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) crest: f32,
    @location(3) crest_past: f32,
}};

@vertex
fn vertex(v: Vertex) -> VertexOutput {{
    var pos = v.position;
    pos.x += ocean.center.x;
    pos.z += ocean.center.y; // 海面は船を追従
    let p = pos.xz;
    let tt = ocean.time;
    var h = wave_h(ocean.dirs, ocean.k_omega, p, tt);
    // 有限差分で法線
    let e = 0.9;
    let hx = wave_h(ocean.dirs, ocean.k_omega, p + vec2(e, 0.0), tt)
           - wave_h(ocean.dirs, ocean.k_omega, p - vec2(e, 0.0), tt);
    let hz = wave_h(ocean.dirs, ocean.k_omega, p + vec2(0.0, e), tt)
           - wave_h(ocean.dirs, ocean.k_omega, p - vec2(0.0, e), tt);
    // 少し前の波高:砕けた泡が波頭の通過後も残る表現に使う
    let crest_past = wave_h(ocean.dirs, ocean.k_omega, p, tt - 0.9);
    // ゲルストナー水平変位:波頭を尖らせ谷を広げる(チョップ)
    let disp = wave_chop(ocean.dirs, ocean.k_omega, p, tt);
    pos.x += disp.x;
    pos.z += disp.y;

    // --- 航跡の実体波:船速で波長が決まるケルビン波 ---
    if ocean.speed > 1.0 {{
        let fwd = normalize(ocean.boat_dir);
        let along = dot(p - ocean.boat_pos, -fwd); // 船尾方向の距離
        let side = dot(p - ocean.boat_pos, vec2(-fwd.y, fwd.x));
        if along > 0.0 && along < 70.0 {{
            let kw = 9.81 / max(ocean.speed * ocean.speed, 5.0); // 波数 = g/v^2
            let v_env = smoothstep((along * 0.37 + 2.0) * 0.45, along * 0.37 + 2.0, abs(side));
            let env = 1.0 - v_env;
            let fade_in = smoothstep(5.0, 10.0, along); // 船体の後ろから始まる
            let fade_out = 1.0 - smoothstep(8.0, 65.0, along);
            let amp_w = clamp(ocean.speed * 0.045, 0.0, 0.26);
            // 横波(船の後ろに等間隔で続くうねり)
            h += amp_w * sin(kw * along) * env * fade_in * fade_out;
            // 発散波(V字の腕に沿ったさざ波)
            let arm_d = abs(abs(side) - (1.8 + along * 0.32));
            h += amp_w * 0.8 * sin(kw * 1.6 * (along + abs(side) * 0.55))
               * (1.0 - smoothstep(0.3, 1.8, arm_d)) * fade_in * fade_out;
        }}
    }}
    pos.y = h;

    var out: VertexOutput;
    out.world_pos = pos;
    out.normal = normalize(vec3(-hx / (2.0 * e), 1.0, -hz / (2.0 * e)));
    out.crest = h;
    out.crest_past = crest_past;
    out.clip_position = position_world_to_clip(pos);
    return out;
}}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {{
    var n = normalize(in.normal);
    let cam_pos = view.world_position;
    let v = normalize(cam_pos - in.world_pos);
    let cam_dist = distance(cam_pos, in.world_pos);
    let tt = ocean.time;

    // さざ波:2スケールのノイズ勾配で法線を乱す(遠方ほど弱める)
    let p1 = in.world_pos.xz * 0.45 + ocean.wind_dir * tt * 0.65;
    let p2 = in.world_pos.xz * 1.7 - ocean.wind_dir * tt * 0.95;
    let e = 0.25;
    let g1 = vec2(
        noise2(p1 + vec2(e, 0.0)) - noise2(p1 - vec2(e, 0.0)),
        noise2(p1 + vec2(0.0, e)) - noise2(p1 - vec2(0.0, e)),
    );
    let g2 = vec2(
        noise2(p2 + vec2(e, 0.0)) - noise2(p2 - vec2(e, 0.0)),
        noise2(p2 + vec2(0.0, e)) - noise2(p2 - vec2(0.0, e)),
    );
    let detail = mix(0.38, 0.06, smoothstep(30.0, 260.0, cam_dist));
    n = normalize(n + vec3(g1.x + g2.x * 0.6, 0.0, g1.y + g2.y * 0.6) * detail);

    // 深い海色 → 浅い波頂色(夜は暗く沈む)
    let sea_dim = mix(1.0, 0.18, ocean.night);
    let deep = srgb(vec3(0.030, 0.145, 0.195)) * sea_dim;
    let shallow = srgb(vec3(0.085, 0.36, 0.40)) * sea_dim;
    let upness = clamp(in.crest * 0.5 + 0.5, 0.0, 1.0);
    var col = mix(deep, shallow, upness * 0.7);

    // 波頂を透過する太陽光(サブサーフェス・夜は弱い)
    let sss = pow(max(dot(v, ocean.sun_dir), 0.0), 3.0) * clamp(in.crest, 0.0, 1.6);
    col += srgb(vec3(0.05, 0.40, 0.36)) * sss * 0.45 * (1.0 - ocean.night * 0.75);

    // フレネル:反射ベクトルの仰角から現在の空の色を拾う
    let r = reflect(-v, n);
    let ry = clamp(r.y, 0.0, 1.0);
    let sky_ref = mix(ocean.horizon_col, ocean.mid_col, smoothstep(0.0, 0.5, ry));
    let fres = pow(1.0 - max(dot(n, v), 0.0), 3.0);
    col = mix(col, sky_ref, clamp(fres * 0.85 + 0.04, 0.0, 1.0));

    // 光源(太陽/月)のきらめき
    let hv = normalize(ocean.sun_dir + v);
    let spec = pow(max(dot(n, hv), 0.0), 260.0) * 3.0;
    let sparkle = pow(max(dot(n, hv), 0.0), 60.0) * 0.45;
    col += ocean.sun_col * (spec + sparkle);

    // 砕け波の白:風向きに筋状+砕けた泡は波頭の通過後もしばらく残る
    let wd = normalize(ocean.wind_dir + vec2(1e-4));
    let wp = vec2(dot(in.world_pos.xz, wd), dot(in.world_pos.xz, vec2(-wd.y, wd.x)));
    let steep = 1.0 - n.y;
    let foam_noise = noise2(wp * vec2(0.45, 1.7) + vec2(tt * 0.5, 0.0))
                   * noise2(in.world_pos.xz * 2.3 - tt * 0.2);
    let crest_h = max(in.crest, in.crest_past * 0.78); // 泡の残留
    let crest = smoothstep(0.55, 1.0, crest_h * 0.85 + steep * 4.0 + foam_noise * 0.7 - 0.45);
    let foam_col = mix(srgb(vec3(0.92, 0.97, 0.96)), srgb(vec3(0.42, 0.48, 0.56)), ocean.night * 0.65);
    col = mix(col, foam_col, crest * 0.85);

    // 乱流ノイズ(航跡・船首波で共用)
    let churn = noise2(in.world_pos.xz * 1.6 + tt * 0.5) * 0.6
              + noise2(in.world_pos.xz * 4.5 - tt * 0.9) * 0.4;

    // --- 航跡の泡:過去の航路に沿って曲がりながら広がり、薄れていく ---
    let d_boat = distance(in.world_pos.xz, ocean.boat_pos);
    if d_boat < 110.0 {{
        var foam_trail = 0.0;
        for (var i = 0; i < 19; i++) {{
            let a = ocean.trail[i].xy;
            let b = ocean.trail[i + 1].xy;
            let ab = b - a;
            let len2 = dot(ab, ab) + 1e-4;
            let tseg = clamp(dot(in.world_pos.xz - a, ab) / len2, 0.0, 1.0);
            let d = distance(in.world_pos.xz, a + ab * tseg);
            let age = (f32(i) + tseg) / 19.0; // 0=船尾 1=最古
            let width = 2.3 + age * 6.5; // 帯は広がる
            let str = min(ocean.trail[i].z, ocean.trail[i + 1].z);
            foam_trail = max(
                foam_trail,
                (1.0 - smoothstep(width * 0.22, width, d)) * (1.0 - age * age) * str,
            );
        }}
        foam_trail *= 0.35 + 0.85 * churn; // 渦で砕く
        col = mix(col, foam_col * 1.02, clamp(foam_trail, 0.0, 0.95));

        // 船首の砕け水("歯に咬んだ骨")
        let fwd = normalize(ocean.boat_dir);
        let bow_p = ocean.boat_pos + fwd * 7.6;
        let bone = (1.0 - smoothstep(1.0, 3.2, distance(in.world_pos.xz, bow_p)))
                 * clamp(ocean.speed * 0.22, 0.0, 0.9);
        col = mix(col, foam_col, bone * (0.35 + 0.6 * churn));
    }}

    // 稲妻のフラッシュが海面を照らす
    col += srgb(vec3(0.55, 0.60, 0.70)) * ocean.flash * 0.35;

    // フォグ
    let fog = smoothstep(ocean.fog_near, ocean.fog_far, cam_dist);
    col = mix(col, ocean.fog_color, fog);
    return vec4(col, 1.0);
}}
"#,
        nw = NW,
        wave_chunk = wave_chunk,
    )
}
