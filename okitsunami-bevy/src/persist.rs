//! 設定・戦績の永続化(Tauri版 Rust lib.rs と同スキーマのJSON)
#![allow(dead_code)]

use crate::ships::ShipType;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Settings {
    pub quality: Option<String>,
    pub muted: Option<bool>,
    pub last_ship: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SaveData {
    pub total_kills: u32,
    pub total_sinkings: u32,
    pub best_speed_kt: f32,
    pub total_play_seconds: f64,
}

/// ゲーム中の戦績(リソース)。終了時・節目でSaveDataとして保存
#[derive(Resource, Default)]
pub struct GameStats {
    pub data: SaveData,
    pub settings: Settings,
    pub last_kills_seen: u32,
    pub save_timer: f32,
}

fn data_dir() -> Option<PathBuf> {
    let dirs = directories::ProjectDirs::from("com", "hosomishunsuke", "okitsunami-bevy")?;
    let dir = dirs.data_dir().to_path_buf();
    fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

pub fn load_stats() -> GameStats {
    let mut stats = GameStats::default();
    if let Some(dir) = data_dir() {
        if let Ok(s) = fs::read_to_string(dir.join("save.json")) {
            if let Ok(d) = serde_json::from_str(&s) {
                stats.data = d;
            }
        }
        if let Ok(s) = fs::read_to_string(dir.join("settings.json")) {
            if let Ok(d) = serde_json::from_str(&s) {
                stats.settings = d;
            }
        }
    }
    stats
}

pub fn save_stats(stats: &GameStats) {
    if let Some(dir) = data_dir() {
        if let Ok(s) = serde_json::to_string_pretty(&stats.data) {
            let _ = fs::write(dir.join("save.json"), s);
        }
        if let Ok(s) = serde_json::to_string_pretty(&stats.settings) {
            let _ = fs::write(dir.join("settings.json"), s);
        }
    }
}

pub fn ship_type_to_str(t: ShipType) -> &'static str {
    match t {
        ShipType::Galleon => "galleon",
        ShipType::Battleship => "battleship",
        ShipType::Fishing => "fishing",
    }
}

pub fn ship_type_from_str(s: &str) -> ShipType {
    match s {
        "battleship" => ShipType::Battleship,
        "fishing" => ShipType::Fishing,
        _ => ShipType::Galleon,
    }
}

/// 毎フレーム:撃沈数の増分・最高速度・プレイ時間を更新し30秒ごとに保存
pub fn track_stats(
    time: Res<Time>,
    ship: Res<crate::core::PlayerShip>,
    enemy: Res<crate::core::Enemy>,
    mut stats: ResMut<GameStats>,
) {
    let dt = time.delta_secs() as f64;
    stats.data.total_play_seconds += dt;
    let kt = ship.speed * 1.944;
    if kt > stats.data.best_speed_kt {
        stats.data.best_speed_kt = kt;
    }
    if enemy.kills > stats.last_kills_seen {
        stats.data.total_kills += enemy.kills - stats.last_kills_seen;
        stats.last_kills_seen = enemy.kills;
        save_stats(&stats);
    }
    stats.save_timer += dt as f32;
    if stats.save_timer > 30.0 {
        stats.save_timer = 0.0;
        save_stats(&stats);
    }
}
