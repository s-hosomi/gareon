//! ゲーム中HUD:コンパス・計器・舵/トリムスライダー・斉射・損傷/排水・敵船情報
//! TS版 ui/ 以下のReactコンポーネント群を bevy_ui で再現する。
//!
//! 実装エージェントへ:
//! - OnEnter(Playing) で spawn_hud、OnExit(Playing) で despawn
//! - 配色はTS版 App.css の値(brass #c9a14e, foam #eaf6f4, glass rgba(13,31,40,.55))
//! - コンパス: ships::textures の compass_rose_image()/needle_image()/wind_arrow_image() を
//!   ImageNode で重ね、針は Transform::rotation(UIノードの回転は0.16で描画に反映される)。
//!   ★針の角度は -heading、風矢印は -(wind.dir+π)(画面回転方向に合わせ負値)
//! - 舵スライダー(横)・トリムレバー(縦)はドラッグ可能なUIノード。
//!   Interaction + カーソル位置から値を計算し PlayerShip.rudder / trim を書く
//!   (rudderはキーボードと共存: ドラッグ中のみ書き込み)
//! - 斉射ボタン2(リロード中は秒数表示+灰色)、押下で FireBroadside 送信
//! - 排水ボタン: 押下中 ship.pumping = true(浸水>0.02のときのみ表示)
//! - 敵船バー(HP・距離・撃沈数)は dist<320 か沈没中のみ表示
//! - 帆走状態チップ(point_of_sail_name / ヒール警告 / 機関出力表示)・時刻天候チップ
//! - テキストは CommonAssets.font(日本語フォント)を必ず指定
//! - 更新は Changed 検出より単純に毎フレーム上書きでよい(値テキストは0.2秒間引き)
#![allow(dead_code)]

use crate::core::*;
use crate::physics::point_of_sail_name;
use crate::wind::Wind;
use crate::world::{weather_name, WorldState};
use bevy::prelude::*;

/// HUDルートのマーカー
#[derive(Component)]
pub struct HudRoot;

/// HUD更新対象を識別するマーカー群(実装側で自由に追加してよい)
#[derive(Component)]
pub enum HudItem {
    SpeedText,
    WindText,
    PosChip,
    WorldChip,
    CompassNeedle,
    WindArrow,
    WaterBar,
    DamageBar,
    StatusBox,
    PumpButton,
    FireL,
    FireR,
    EnemyBox,
    EnemyHpBar,
    EnemyDistText,
    KillText,
    TillerKnob,
    TrimFill,
    TrimValue,
    AutoTrimButton,
}

pub fn spawn_hud(mut _commands: Commands, _common: Res<CommonAssets>, _ship: Res<PlayerShip>) {
    todo!("HUDツリーをspawn(HudRoot配下)")
}

pub fn despawn_hud(mut _commands: Commands, _query: Query<Entity, With<HudRoot>>) {
    todo!()
}

/// 毎フレームのHUD更新(テキスト・バー・針の回転・表示切替)
#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    _time: Res<Time>,
    _ship: Res<PlayerShip>,
    _wind: Res<Wind>,
    _world: Res<WorldState>,
    _enemy: Res<Enemy>,
    _gunnery: Res<Gunnery>,
    mut _texts: Query<(&HudItem, Option<&mut Text>)>,
    mut _styles: Query<(&HudItem, &mut Node)>,
    mut _transforms: Query<(&HudItem, &mut Transform)>,
    mut _vis: Query<(&HudItem, &mut Visibility)>,
) {
    todo!("TS版 syncHud + 各コンポーネント描画の移植(クエリ構成は実装に合わせて変更可)")
}

/// UIインタラクション(ボタン押下・スライダードラッグ)
#[allow(clippy::too_many_arguments)]
pub fn hud_interaction(
    _windows: Query<&Window>,
    _buttons: Query<(&Interaction, &HudItem), Changed<Interaction>>,
    _held: Query<(&Interaction, &HudItem)>,
    mut _ship: ResMut<PlayerShip>,
    mut _fire: EventWriter<FireBroadside>,
) {
    todo!("斉射/排水/自動トリム/舵・トリムドラッグ")
}
