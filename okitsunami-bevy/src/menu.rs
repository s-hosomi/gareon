//! オープニング(船選択)とゲームオーバー画面 — TS版 ui/Intro.tsx, ui/GameOver.tsx の移植
//!
//! 実装エージェントへ:
//! - OnEnter(Intro): タイトル「沖つ波」・説明・船カード3枚・出航ボタンをspawn
//!   (操作説明: A/Dで舵、W/Sで帆・機関、Q/Eで斉射、マウスドラッグで見回し)
//!   戦績(GameStats)があれば「通算撃沈 N ・ 喪失 M」を表示
//! - 船カードクリックで選択状態(枠が brass 色に)。出航で:
//!   RebuildRequest(Some(type)) をセット → NextState(Playing)、PlayerShip.speed=1.2
//!   persist::save_settings で last_ship を保存
//! - OnEnter(GameOver): 「沈 没」+ 今回の撃沈数 + 再出航ボタン
//! - 再出航: TS版 resetGame の移植(ship/world/gunnery/enemyリセット・砲弾全消し)→ Playing
//! - PlayerSank イベントで Playing→GameOver(handle_sink システム)。GameStats.total_sinkings+1 と保存
//! - フォントは CommonAssets.font
#![allow(dead_code)]

use crate::core::*;
use crate::persist::GameStats;
use crate::ships::ShipType;
use crate::world::WorldState;
use bevy::prelude::*;

#[derive(Component)]
pub struct IntroRoot;

#[derive(Component)]
pub struct GameOverRoot;

/// 船カード(クリック対象)
#[derive(Component)]
pub struct ShipCard(pub ShipType);

#[derive(Component)]
pub struct StartButton;

#[derive(Component)]
pub struct RetryButton;

/// 現在選択中の船(Introで使用)
#[derive(Resource, Default)]
pub struct SelectedShip(pub ShipType);

pub fn spawn_intro(mut _commands: Commands, _common: Res<CommonAssets>, _stats: Res<GameStats>, _selected: Res<SelectedShip>) {
    todo!()
}

pub fn despawn_intro(mut _commands: Commands, _query: Query<Entity, With<IntroRoot>>) {
    todo!()
}

#[allow(clippy::too_many_arguments)]
pub fn intro_interaction(
    mut _commands: Commands,
    _cards: Query<(&Interaction, &ShipCard), Changed<Interaction>>,
    _start: Query<&Interaction, (With<StartButton>, Changed<Interaction>)>,
    mut _selected: ResMut<SelectedShip>,
    mut _rebuild: ResMut<RebuildRequest>,
    mut _ship: ResMut<PlayerShip>,
    mut _next: ResMut<NextState<GamePhase>>,
    mut _stats: ResMut<GameStats>,
) {
    todo!("カード選択表示の更新も(枠色変更)")
}

pub fn spawn_gameover(mut _commands: Commands, _common: Res<CommonAssets>, _enemy: Res<Enemy>) {
    todo!()
}

pub fn despawn_gameover(mut _commands: Commands, _query: Query<Entity, With<GameOverRoot>>) {
    todo!()
}

/// 沈没イベント → GameOver遷移 + 戦績保存
pub fn handle_sink(
    mut _events: EventReader<PlayerSank>,
    mut _next: ResMut<NextState<GamePhase>>,
    mut _stats: ResMut<GameStats>,
) {
    todo!()
}

/// 再出航(TS版 resetGame)
#[allow(clippy::too_many_arguments)]
pub fn retry_interaction(
    _retry: Query<&Interaction, (With<RetryButton>, Changed<Interaction>)>,
    mut _ship: ResMut<PlayerShip>,
    mut _world: ResMut<WorldState>,
    mut _gunnery: ResMut<Gunnery>,
    mut _enemy: ResMut<Enemy>,
    mut _balls: Query<(&mut CannonBall, &mut Visibility)>,
    mut _next: ResMut<NextState<GamePhase>>,
) {
    todo!()
}
