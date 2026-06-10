//! DSPプリミティブと音源合成
//!
//! 実装エージェントへ:
//! - Biquad フィルタ(lowpass/bandpass/highpass、RBJ cookbook係数)を実装
//! - BedSource: rodio::Source(f32, モノラル, 44100Hz)。サンプルごとに
//!   ホワイトノイズ→(波LP380 / 雨HP2600 / 風BP可変)の3系統 + 機関(鋸波×LFO×LP220)を合成し
//!   BedParams を数百サンプルごとに読み直してスムージング適用
//! - 単発音レンダラ(Vec<f32>を返す):
//!   render_cannon(vol) … ノイズLP180(0.9s, exp減衰)+ サイン62→38Hz(0.35s)
//!   render_impact(vol) … ノイズBP330 Q1.4(0.22s)
//!   render_thunder(vol) … ノイズ再生速度0.45相当のLP95轟き(2.8s)+ BP900の割れ目(vol²×0.4, 0.35s)
//!   render_creak() … 鋸波62-90→×0.78Hzスイープ + LP240 Q2.2(0.85s)
//!   各エンベロープはTS版 sound.ts の値に合わせる
#![allow(dead_code)]

use super::BedParams;
use std::sync::Arc;

pub const SAMPLE_RATE: u32 = 44100;

/// RBJ biquad
pub struct Biquad {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Biquad {
    pub fn new() -> Self {
        todo!()
    }
    pub fn set_lowpass(&mut self, _freq: f32, _q: f32) {
        todo!()
    }
    pub fn set_highpass(&mut self, _freq: f32, _q: f32) {
        todo!()
    }
    pub fn set_bandpass(&mut self, _freq: f32, _q: f32) {
        todo!()
    }
    pub fn process(&mut self, _x: f32) -> f32 {
        todo!()
    }
}

/// 常時鳴るベッド音(波・風・雨・機関)
pub struct BedSource {
    pub params: Arc<BedParams>,
    // 内部状態(フィルタ・位相・スムージング済みゲイン等)は実装側で追加
}

impl BedSource {
    pub fn new(_params: Arc<BedParams>) -> Self {
        todo!()
    }
}

impl Iterator for BedSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        todo!("1サンプル合成")
    }
}

impl rodio::Source for BedSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

pub fn render_cannon(_vol: f32) -> Vec<f32> {
    todo!()
}
pub fn render_impact(_vol: f32) -> Vec<f32> {
    todo!()
}
pub fn render_thunder(_vol: f32) -> Vec<f32> {
    todo!()
}
pub fn render_creak() -> Vec<f32> {
    todo!()
}
