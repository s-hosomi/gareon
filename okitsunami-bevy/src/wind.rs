//! 風システム(突風・風向変化)— TS版 wind.ts に対応
#![allow(dead_code)]

use crate::util::{lerp, DEG};
use bevy::prelude::*;

#[derive(Resource)]
pub struct Wind {
    pub base_speed: f32,
    pub speed: f32,
    /// 風が「吹いて行く」方向(世界座標)
    pub dir: f32,
    pub base_dir: f32,
}

impl Default for Wind {
    fn default() -> Self {
        Self {
            base_speed: 7.0,
            speed: 7.0,
            dir: -35.0 * DEG,
            base_dir: -35.0 * DEG,
        }
    }
}

impl Wind {
    pub fn vec(&self) -> Vec2 {
        Vec2::new(self.dir.sin(), self.dir.cos()) * self.speed
    }
}

pub fn update_wind(time: Res<Time>, mut wind: ResMut<Wind>) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    // ゆっくりした風向の振れ + 突風(複数周期の合成ノイズ)
    let gust = (t * 0.31).sin() * 0.45
        + (t * 0.83 + 1.7).sin() * 0.3
        + (t * 1.9 + 0.4).sin() * 0.18
        + (t * 4.3 + 2.2).sin() * 0.08;
    let veer = (t * 0.07).sin() * 0.5 + (t * 0.023 + 3.0).sin() * 0.7;
    let target_speed = wind.base_speed * (1.0 + gust * 0.38);
    let target_dir = wind.base_dir + veer * 14.0 * DEG;
    wind.speed = lerp(wind.speed, target_speed, 1.0 - (-dt * 0.8).exp());
    wind.dir = lerp(wind.dir, target_dir, 1.0 - (-dt * 0.3).exp());
}
