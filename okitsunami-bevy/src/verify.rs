//! 検証モード:--verify 起動でゲームを自動進行させ、
//! 昼(ガレオン)・夜・戦艦のスクリーンショットを /tmp に保存して終了する。
#![allow(dead_code)]

use crate::core::{GamePhase, PlayerShip, RebuildRequest, VerifyMode};
use crate::ships::ShipType;
use crate::world::WorldState;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

pub fn run_verify(
    mut vm: ResMut<VerifyMode>,
    mut next: ResMut<NextState<GamePhase>>,
    mut world_state: ResMut<WorldState>,
    mut ship: ResMut<PlayerShip>,
    mut rebuild: ResMut<RebuildRequest>,
    mut enemy: ResMut<crate::core::Enemy>,
    mut commands: Commands,
    mut exit: EventWriter<AppExit>,
) {
    if !vm.enabled {
        return;
    }
    vm.frame += 1;
    match vm.frame {
        25 => {
            // イントロ画面(船カード・説明テキスト)
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("/tmp/okb-intro.png"));
            vm.shots_taken += 1;
        }
        30 => {
            // 出航(ガレオン)・正午快晴に固定
            next.set(GamePhase::Playing);
            ship.speed = 1.2;
            world_state.time_h = 12.0;
            world_state.storminess = 0.1;
            world_state.target_storm = 0.1;
            world_state.storm_timer = 9999.0;
        }
        180 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("/tmp/okb-noon-galleon.png"));
            vm.shots_taken += 1;
        }
        200 => {
            world_state.time_h = 20.0; // 夜(ランタン・星・月)
        }
        330 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("/tmp/okb-night.png"));
            vm.shots_taken += 1;
        }
        350 => {
            // 戦艦に組み替えて昼に戻す
            rebuild.0 = Some(ShipType::Battleship);
            world_state.time_h = 12.5;
            ship.trim = 0.8;
        }
        500 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("/tmp/okb-battleship.png"));
            vm.shots_taken += 1;
        }
        520 => {
            // 漁船に組み替え
            rebuild.0 = Some(ShipType::Fishing);
            ship.trim = 0.7;
        }
        660 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("/tmp/okb-fishing.png"));
            vm.shots_taken += 1;
        }
        680 => {
            // 敵船を正面55mに引き寄せて撮影準備(グラフィック確認用)
            let fwd_x = ship.heading.sin();
            let fwd_z = ship.heading.cos();
            enemy.x = ship.x + fwd_x * 55.0;
            enemy.z = ship.z + fwd_z * 55.0;
            enemy.heading = ship.heading + 0.9; // 斜め向きでディテールが見える
            enemy.speed = 0.0;
        }
        740 => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk("/tmp/okb-enemy.png"));
            vm.shots_taken += 1;
        }
        790 => {
            info!("verify: スクリーンショット{}枚保存、終了します", vm.shots_taken);
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
