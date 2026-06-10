//! 沖つ波 — Bevy実装エントリポイント
//! システムの実行順はTS版 game.ts のメインループ順を踏襲する。

mod audio;
mod camera;
mod collision;
mod combat;
mod core;
mod fx;
mod hud;
mod lightning;
mod menu;
mod ocean;
mod persist;
mod physics;
mod rain;
mod rebuild;
mod ships;
mod sky;
mod util;
mod verify;
mod waves;
mod wildlife;
mod wind;
mod world;

use crate::core::*;
use bevy::prelude::*;
use bevy::window::PresentMode;

fn main() {
    let verify = std::env::args().any(|a| a == "--verify");
    // --scale1: スケール係数1.0強制(非Retinaディスプレイの再現テスト用)
    let scale1 = std::env::args().any(|a| a == "--scale1");

    let mut resolution: bevy::window::WindowResolution = (1600.0, 1000.0).into();
    if scale1 {
        resolution = resolution.with_scale_factor_override(1.0);
    }

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "沖つ波 — Okitsunami".into(),
            resolution,
            present_mode: PresentMode::AutoVsync,
            ..default()
        }),
        ..default()
    }))
    .add_plugins((ocean::OceanPlugin, sky::SkyPlugin))
    .init_state::<GamePhase>()
    /* ---- リソース ---- */
    .init_resource::<PlayerShip>()
    .init_resource::<wind::Wind>()
    .init_resource::<waves::WaveState>()
    .init_resource::<world::WorldState>()
    .init_resource::<Gunnery>()
    .init_resource::<Enemy>()
    .init_resource::<CamOrbit>()
    .init_resource::<CommonAssets>()
    .init_resource::<RebuildRequest>()
    .init_resource::<ocean::Trail>()
    .init_resource::<rain::RainState>()
    .init_resource::<wildlife::DolphinState>()
    .init_resource::<fx::FxPools>()
    .init_resource::<menu::SelectedShip>()
    .init_resource::<hud::UiPumpHeld>();

    // フォントはOnEnter(Intro)がStartupより先に走るため、App構築時に登録する
    // (初期ステートのOnEnterはStartupスケジュールより先に実行される)
    {
        let font = Font::try_from_bytes(ships::textures::FONT_BYTES.to_vec())
            .expect("埋め込みフォントの読み込みに失敗");
        let handle = app.world_mut().resource_mut::<Assets<Font>>().add(font);
        app.insert_resource(CommonAssets {
            font: handle,
            ..default()
        });
    }

    app
    .insert_resource(persist::load_stats())
    .insert_resource(VerifyMode {
        enabled: verify,
        ..default()
    })
    /* ---- イベント ---- */
    .add_event::<FireBroadside>()
    .add_event::<EmitSpray>()
    .add_event::<EmitWaterColumn>()
    .add_event::<EmitSmoke>()
    .add_event::<SoundEvent>()
    .add_event::<PlayerSank>()
    /* ---- 起動 ---- */
    .add_systems(
        Startup,
        (
            camera::spawn_camera,
            world::spawn_world_lighting,
            ocean::spawn_ocean,
            sky::spawn_sky,
            fx::spawn_fx_pools,
            rain::spawn_rain,
            lightning::spawn_lightning,
            wildlife::spawn_wildlife,
            audio::setup_audio,
            initial_boat,
        )
            .chain(),
    )
    .add_systems(Startup, combat::spawn_combat.after(fx::spawn_fx_pools))
    /* ---- メニュー ---- */
    .add_systems(OnEnter(GamePhase::Intro), menu::spawn_intro)
    .add_systems(OnExit(GamePhase::Intro), menu::despawn_intro)
    .add_systems(OnEnter(GamePhase::GameOver), menu::spawn_gameover)
    .add_systems(OnExit(GamePhase::GameOver), menu::despawn_gameover)
    .add_systems(OnEnter(GamePhase::Playing), hud::spawn_hud)
    .add_systems(OnExit(GamePhase::Playing), hud::despawn_hud)
    .add_systems(
        Update,
        (
            menu::intro_interaction.run_if(in_state(GamePhase::Intro)),
            menu::retry_interaction.run_if(in_state(GamePhase::GameOver)),
        ),
    )
    /* ---- ゲーム本体(TS版 animate() の順) ---- */
    .add_systems(Update, (rebuild::rebuild_boat, verify::run_verify))
    .add_systems(
        Update,
        (
            camera::keyboard_input,
            camera::mouse_orbit,
            world::update_world,
            wind::update_wind,
            waves::update_waves,
            physics::update_ship_physics,
            physics::update_rig,
            physics::update_turrets,
            camera::update_camera,
        )
            .chain()
            .run_if(in_state(GamePhase::Playing)),
    )
    .add_systems(
        Update,
        (
            ocean::update_trail,
            rain::update_rain,
            lightning::update_lightning,
            wildlife::update_wildlife,
            combat::fire_broadside,
            combat::update_balls,
            combat::update_enemy,
            collision::ship_collision,
            fx::consume_fx_events,
            fx::update_spray,
            fx::update_smoke,
            fx::billboard_particles,
        )
            .chain()
            .after(camera::update_camera)
            .run_if(in_state(GamePhase::Playing)),
    )
    .add_systems(
        Update,
        (
            ocean::sync_ocean_uniforms,
            sky::sync_sky_uniforms,
            audio::update_audio,
            hud::update_hud,
            hud::hud_interaction,
            menu::handle_sink,
            persist::track_stats,
        )
            .chain() // 順序を決定的に(hud_interaction→次フレームのkeyboard_inputの前提を固定)
            .after(fx::billboard_particles)
            .run_if(in_state(GamePhase::Playing)),
    )
    // 空と海はメニュー中も背景として更新しておく
    .add_systems(
        Update,
        (
            world::update_world,
            wind::update_wind,
            waves::update_waves,
            ocean::sync_ocean_uniforms,
            sky::sync_sky_uniforms,
        )
            .chain()
            .run_if(not(in_state(GamePhase::Playing))),
    );

    app.run();
}


/// 起動時にガレオンを組んでおく(イントロ背景にも映る)
fn initial_boat(mut request: ResMut<RebuildRequest>) {
    request.0 = Some(ships::ShipType::Galleon);
}
