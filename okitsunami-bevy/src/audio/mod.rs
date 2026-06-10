//! サウンド:rodioによるDSP合成(WebAudio版 audio/sound.ts の移植)
//!
//! 実装エージェントへ(設計指針):
//! - bevy_audio は使わず、専用スレッドで rodio の OutputStream を保持する
//!   (OutputStreamはSendでないため thread::spawn 内で生成し、mpsc::Receiver でコマンド受信)
//! - 常時鳴る「ベッド音」(波・風・雨・機関)は1本の連続 rodio::Source(synth::BedSource)で合成し、
//!   パラメータは Arc<BedParams>(AtomicU32にf32をビットキャスト)経由で毎フレーム更新
//! - 単発音(砲声・被弾・雷・きしみ)は synth.rs の関数で Vec<f32> に合成して
//!   rodio::buffer::SamplesBuffer で Sink に append(同時複数可)
//! - update_audio システムが TS版 updateSound と同じ式でパラメータを計算して書き込む
//! - SoundEvent を mpsc 経由で音声スレッドへ送る
//! - ミュート: AudioCtl.muted。マスターゲイン0.85
#![allow(dead_code)]

pub mod synth;

use crate::core::{PlayerShip, SoundEvent};
use crate::wind::Wind;
use crate::world::WorldState;
use bevy::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

/// f32をAtomicU32で共有するヘルパー
pub struct AtomicF32(AtomicU32);

impl AtomicF32 {
    pub fn new(v: f32) -> Self {
        Self(AtomicU32::new(v.to_bits()))
    }
    pub fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed);
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// ベッド音のリアルタイムパラメータ(ゲームスレッド→音声スレッド)
pub struct BedParams {
    pub master: AtomicF32,
    pub wind_gain: AtomicF32,
    pub wind_freq: AtomicF32,
    pub wind_q: AtomicF32,
    pub sea_gain: AtomicF32,
    pub rain_gain: AtomicF32,
    pub engine_gain: AtomicF32,
    pub engine_freq: AtomicF32,
    pub engine_lfo_freq: AtomicF32,
    pub engine_lfo_amt: AtomicF32,
    pub muted: AtomicBool,
}

impl Default for BedParams {
    fn default() -> Self {
        Self {
            master: AtomicF32::new(0.85),
            wind_gain: AtomicF32::new(0.0),
            wind_freq: AtomicF32::new(800.0),
            wind_q: AtomicF32::new(0.6),
            sea_gain: AtomicF32::new(0.16),
            rain_gain: AtomicF32::new(0.0),
            engine_gain: AtomicF32::new(0.0),
            engine_freq: AtomicF32::new(50.0),
            engine_lfo_freq: AtomicF32::new(8.0),
            engine_lfo_amt: AtomicF32::new(0.0),
            muted: AtomicBool::new(false),
        }
    }
}

/// 音声スレッドへの単発音コマンド
pub enum OneShot {
    Cannon { vol: f32 },
    Impact { vol: f32 },
    Thunder { vol: f32 },
    Creak,
}

#[derive(Resource)]
pub struct AudioCtl {
    pub params: Arc<BedParams>,
    pub tx: std::sync::mpsc::Sender<OneShot>,
    pub creak_timer: f32,
}

/// 起動時:音声スレッドを立ち上げ AudioCtl を登録する
pub fn setup_audio(mut _commands: Commands) {
    todo!("thread::spawn で OutputStream::try_default → BedSource を再生、mpsc受信ループで単発音をSink再生。AudioCtlをinsert_resource")
}

/// 毎フレーム:TS版 updateSound と同じ式でベッド音パラメータ更新 + SoundEvent転送 + きしみ判定
pub fn update_audio(
    _time: Res<Time>,
    _ship: Res<PlayerShip>,
    _wind: Res<Wind>,
    _world: Res<WorldState>,
    mut _ctl: ResMut<AudioCtl>,
    mut _events: EventReader<SoundEvent>,
) {
    todo!("TS版 updateSound の移植(風・波・雨・機関のパラメータ、creak_timer、SoundEvent→OneShot送信)")
}
