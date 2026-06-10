//! コア契約:状態・リソース・コンポーネント・イベント
//!
//! ★全モジュールが従う型定義。実装エージェントはこのファイルを変更しないこと。
//! 補助型が必要なら各自のモジュール内に定義する。
//!
//! 座標系(TS版から不変・Three.jsと同じ右手系Y-up):
//! - heading増加 = 画面では左回り。forward = (sin h, 0, cos h)
//! - **右舷ベクトル = (-cos h, 0, sin h)**、左舷 = (cos h, 0, -sin h)
//! - 船モデルはローカル -Z が船首。ワールド配置は rotate_y(heading + π)
#![allow(dead_code)]

use crate::ships::{ship_def, ShipDef, ShipType};
use bevy::prelude::*;

/* ========== 状態機械 ========== */

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GamePhase {
    #[default]
    Intro,
    Playing,
    GameOver,
}

/* ========== プレイヤー船(リソース) ========== */

#[derive(Resource)]
pub struct PlayerShip {
    pub x: f32,
    pub z: f32,
    pub heading: f32,
    pub speed: f32,
    pub rudder: f32,
    pub trim: f32,
    pub auto_trim: bool,
    pub heel: f32,
    pub pitch: f32,
    pub roll: f32,
    pub y: f32,
    pub boom_angle: f32,
    pub damage: f32,
    pub water: f32,
    pub pumping: bool,
    pub funnel_t: f32,
    pub ship_type: ShipType,
    pub def: ShipDef,
    /// 直近フレームの真風角(HUD用。update_ship_physicsが書く)
    pub twa: f32,
}

impl Default for PlayerShip {
    fn default() -> Self {
        Self {
            x: 0.0,
            z: 0.0,
            heading: 20.0 * crate::util::DEG,
            speed: 0.0,
            rudder: 0.0,
            trim: 0.5,
            auto_trim: true,
            heel: 0.0,
            pitch: 0.0,
            roll: 0.0,
            y: 0.0,
            boom_angle: 0.0,
            damage: 0.0,
            water: 0.0,
            pumping: false,
            funnel_t: 0.0,
            ship_type: ShipType::Galleon,
            def: ship_def(ShipType::Galleon),
            twa: 0.0,
        }
    }
}

/* ========== 砲撃 ========== */

#[derive(Resource, Default)]
pub struct Gunnery {
    pub reload_l: f32,
    pub reload_r: f32,
}

/// 斉射イベント(side: -1=左舷/前砲, +1=右舷/後砲。船首砲はside無視)
#[derive(Event)]
pub struct FireBroadside(pub i8);

/* ========== 敵船 ========== */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyState {
    Fight,
    Sinking,
}

/// 敵船の状態(単一の敵。リソース)。mesh実体は EnemyRoot エンティティ
#[derive(Resource)]
pub struct Enemy {
    pub x: f32,
    pub z: f32,
    pub y: f32,
    pub heading: f32,
    pub speed: f32,
    pub pitch: f32,
    pub roll: f32,
    pub damage: f32,
    pub reload: f32,
    pub state: EnemyState,
    pub sink_t: f32,
    pub kills: u32,
    pub dist: f32,
}

impl Default for Enemy {
    fn default() -> Self {
        Self {
            x: 0.0, z: 0.0, y: 0.0, heading: 0.0, speed: 3.0,
            pitch: 0.0, roll: 0.0, damage: 0.0, reload: 6.0,
            state: EnemyState::Fight, sink_t: 0.0, kills: 0, dist: 999.0,
        }
    }
}

/* ========== エンティティマーカー ========== */

/// プレイヤー船のルート(rebuild時にdespawnされる)
#[derive(Component)]
pub struct PlayerBoatRoot;

/// 敵船のルート
#[derive(Component)]
pub struct EnemyRoot;

/// 敵船の旗
#[derive(Component)]
pub struct EnemyFlag;

/// プレイヤー船の旗(風になびく)
#[derive(Component)]
pub struct BoatFlag;

/// 戦艦の主砲塔。base_rot: 後部砲塔はπ。z: 船体ローカルのZ位置
#[derive(Component)]
pub struct Turret {
    pub base_rot: f32,
    pub z: f32,
    /// 現在のローカル旋回角(rotation.y)。物理が更新し砲撃が参照
    pub rot: f32,
}

/// ガレオンの帆装グループ(ヤード回転用)
#[derive(Component)]
pub enum RigGroup {
    YardFore,
    YardMain,
    Spanker,
    JibGroup,
}

/// 膨らみアニメ対象の横帆(scale.z を変える)
#[derive(Component)]
pub struct SquareSail;

/// 夜間に点灯する発光マテリアルを持つ部品。
/// ★rebuild_boat はこのコンポーネント経由で emissive を毎フレーム調整する。
/// base: 日中の emissive 係数(通常0.25相当)
#[derive(Component)]
pub struct BoatLamp {
    pub mat: Handle<StandardMaterial>,
    /// emissive の基準色(これに強度を掛ける)
    pub color: Color,
}

/// 船のランタン(PointLight)。夜に intensity が上がる
#[derive(Component)]
pub struct LanternLight;

/// 砲弾(プール式。activeでなければ非表示で待機)
#[derive(Component)]
pub struct CannonBall {
    pub active: bool,
    pub vel: Vec3,
    pub from_player: bool,
    pub dmg: f32,
    pub big: bool,
}

/// 飛沫パーティクル(プール式)
#[derive(Component)]
pub struct SprayParticle {
    pub vel: Vec3,
    pub life: f32,
}

/// 煙パーティクル(プール式)
#[derive(Component)]
pub struct SmokeParticle {
    pub vel: Vec3,
    pub life: f32,
}

/// カメラを向く板ポリ(飛沫・煙)
#[derive(Component)]
pub struct Billboard;

/// 雨のラインメッシュ
#[derive(Component)]
pub struct RainLines;

/// 稲妻のラインメッシュ
#[derive(Component)]
pub struct LightningBolt;

/// 海鳥
#[derive(Component)]
pub struct Bird {
    pub ang: f32,
    pub spd: f32,
    pub r: f32,
    pub hgt: f32,
    pub ph: f32,
    pub ox: f32,
    pub oz: f32,
}

/// 海鳥の翼(左右)
#[derive(Component)]
pub struct BirdWing {
    pub left: bool,
}

/// イルカ
#[derive(Component)]
pub struct Dolphin {
    pub lateral: f32,
    pub ahead: f32,
    pub ph: f32,
}

/// 水平線の船影
#[derive(Component)]
pub struct DistantShip {
    pub heading: f32,
}

/// 船影の舷灯
#[derive(Component)]
pub struct DistantShipLamp;

/// 主光源(太陽/月を兼ねるDirectionalLight)
#[derive(Component)]
pub struct SunLight;

/// 海面エンティティ
#[derive(Component)]
pub struct OceanMesh;

/// 空ドーム
#[derive(Component)]
pub struct SkyDome;

/* ========== FXイベント ========== */

/// 飛沫を出す(x,y,z, n個, power, sin(heading), cos(heading))
#[derive(Event)]
pub struct EmitSpray {
    pub pos: Vec3,
    pub n: u32,
    pub power: f32,
    pub s: f32,
    pub c: f32,
}

/// 着弾の水柱
#[derive(Event)]
pub struct EmitWaterColumn {
    pub pos: Vec3,
    pub power: f32,
}

/// 煙を出す
#[derive(Event)]
pub struct EmitSmoke {
    pub pos: Vec3,
    pub n: u32,
    pub vel: Vec3,
    pub spread: f32,
}

/* ========== 音イベント(audioモジュールが消費) ========== */

#[derive(Event)]
pub enum SoundEvent {
    Cannon { vol: f32 },
    Impact { vol: f32 },
    Thunder { vol: f32 },
    Creak,
}

/* ========== 沈没 ========== */

#[derive(Event)]
pub struct PlayerSank;

/* ========== カメラ ========== */

#[derive(Resource)]
pub struct CamOrbit {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub dragging: bool,
    /// 追従カメラの現在位置(平滑化用)
    pub pos: Vec3,
    pub shake: f32,
    pub fov: f32,
}

impl Default for CamOrbit {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
            dragging: false,
            pos: Vec3::new(0.0, 12.0, -28.0),
            shake: 0.0,
            fov: 62.0,
        }
    }
}

/* ========== 検証モード(--verify でスクリーンショット撮影後に終了) ========== */

#[derive(Resource, Default)]
pub struct VerifyMode {
    pub enabled: bool,
    pub frame: u64,
    pub shots_taken: u32,
}

/* ========== アセット共有ハンドル ========== */

/// 起動時に生成する共有ハンドル(フォント・パーティクル用クアッド等)
#[derive(Resource, Default)]
pub struct CommonAssets {
    pub font: Handle<Font>,
    /// 飛沫用の小さなクアッド + ソフト円テクスチャのマテリアル
    pub spray_mesh: Handle<Mesh>,
    pub spray_mat: Handle<StandardMaterial>,
    /// 煙用
    pub smoke_mesh: Handle<Mesh>,
    pub smoke_mat: Handle<StandardMaterial>,
    /// 砲弾
    pub ball_mesh: Handle<Mesh>,
    pub ball_mat: Handle<StandardMaterial>,
}

/* ========== 船の組み替え要求 ========== */

/// Some(type) が入っていたら次フレームで船を作り替える(menu/intro が書く)
#[derive(Resource, Default)]
pub struct RebuildRequest(pub Option<ShipType>);
