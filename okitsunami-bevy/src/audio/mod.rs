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
use crate::util::{clamp, DEG};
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
    /// 機関ゲイン/周波数の setTargetAtTime 時定数(漁船=0.3 / 戦艦=0.5。TS版準拠)
    pub engine_tau: AtomicF32,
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
            engine_tau: AtomicF32::new(0.3),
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

/// 起動時:音声スレッドを立ち上げ AudioCtl を登録する。
/// OutputStream は Send でないため専用スレッド内で生成し、recvループで生かし続ける。
pub fn setup_audio(mut commands: Commands) {
    let params = Arc::new(BedParams::default());
    let (tx, rx) = std::sync::mpsc::channel::<OneShot>();
    let thread_params = params.clone();

    std::thread::spawn(move || {
        // 音声デバイスが無い環境では無音で常駐(ゲーム本体は止めない)
        let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
            while rx.recv().is_ok() {}
            return;
        };
        // ベッド音(波・風・雨・機関)— 1本の連続Sourceとして鳴らし続ける
        let Ok(bed_sink) = rodio::Sink::try_new(&handle) else {
            while rx.recv().is_ok() {}
            return;
        };
        bed_sink.append(synth::BedSource::new(thread_params.clone()));

        // 単発音:都度Sinkを作ってdetach(同時複数再生可)。
        // recvブロッキングで常駐し、送信側(AudioCtl)が落ちたら終了 → _stream/bed_sinkがdropされる
        loop {
            let Ok(cmd) = rx.recv() else { break };
            // TS版 playCannon/playImpact/playThunder はミュート時に鳴らさない
            if thread_params.muted.load(Ordering::Relaxed) {
                continue;
            }
            let buf = match cmd {
                OneShot::Cannon { vol } => synth::render_cannon(vol),
                OneShot::Impact { vol } => synth::render_impact(vol),
                OneShot::Thunder { vol } => synth::render_thunder(vol),
                OneShot::Creak => synth::render_creak(),
            };
            if let Ok(sink) = rodio::Sink::try_new(&handle) {
                // 単発音もマスターゲイン(0.85)を通す(TS版は sound.master に接続)
                sink.set_volume(thread_params.master.get());
                sink.append(rodio::buffer::SamplesBuffer::new(1, synth::SAMPLE_RATE, buf));
                sink.detach();
            }
        }
    });

    commands.insert_resource(AudioCtl {
        params,
        tx,
        creak_timer: 5.0, // TS版 sound.creakTimer 初期値
    });
}

/// 毎フレーム:TS版 updateSound と同じ式でベッド音パラメータ更新 + SoundEvent転送 + きしみ判定
pub fn update_audio(
    time: Res<Time>,
    ship: Res<PlayerShip>,
    wind: Res<Wind>,
    world: Res<WorldState>,
    mut ctl: ResMut<AudioCtl>,
    mut events: EventReader<SoundEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    let muted = ctl.params.muted.load(Ordering::Relaxed);

    // 単発音イベント → 音声スレッドへ(ミュート時は読み捨て)
    for ev in events.read() {
        if muted {
            continue;
        }
        let shot = match ev {
            SoundEvent::Cannon { vol } => OneShot::Cannon { vol: *vol },
            SoundEvent::Impact { vol } => OneShot::Impact { vol: *vol },
            SoundEvent::Thunder { vol } => OneShot::Thunder { vol: *vol },
            SoundEvent::Creak => OneShot::Creak,
        };
        let _ = ctl.tx.send(shot);
    }
    // TS版 updateSound はミュート時に早期リターン
    if muted {
        return;
    }

    {
        let p = &ctl.params;
        // 風:風速で音量・音程が上下(嵐は唸る)
        let wv = clamp((wind.speed - 2.5) / 13.0, 0.0, 0.55);
        p.wind_gain.set(wv);
        p.wind_freq.set(480.0 + wind.speed * 85.0);
        p.wind_q.set(0.6 + world.storminess * 1.4);
        // 波:波の育ちと船速で音量が変わる
        let sea_level = 0.1
            + clamp(wind.speed / 7.0, 0.4, 2.2) * 0.07
            + clamp(ship.speed * 0.012, 0.0, 0.06);
        p.sea_gain.set(sea_level);
        // 雨:雨量に連動
        p.rain_gain.set(world.rain_amt * 0.3);
        // 機関音(機関船のみ。帆船では無音)
        let def = &ship.def;
        if !def.sail && ship.trim > 0.02 {
            let th = ship.trim;
            if def.engine_putt == Some(true) {
                // 漁船:ポンポンと脈打つ
                p.engine_freq.set(62.0 + th * 48.0);
                p.engine_lfo_freq.set(5.0 + th * 9.0);
                p.engine_lfo_amt.set(0.05);
                p.engine_gain.set(0.045 + th * 0.075);
                p.engine_tau.set(0.3);
            } else {
                // 戦艦:深く唸るタービン
                p.engine_freq.set(36.0 + th * 22.0);
                p.engine_lfo_amt.set(0.0);
                p.engine_gain.set(0.05 + th * 0.09);
                p.engine_tau.set(0.5);
            }
        } else {
            p.engine_gain.set(0.0);
            p.engine_tau.set(0.3);
        }
    }

    // きしみ:揺れているとき不定期に鳴る(時化は頻繁に)
    ctl.creak_timer -= dt * (1.0 + world.storminess * 1.6);
    if ctl.creak_timer <= 0.0 {
        ctl.creak_timer = 5.0 + rand::random::<f32>() * 9.0;
        if ship.roll.abs() > 2.5 * DEG || ship.pitch.abs() > 2.5 * DEG {
            let _ = ctl.tx.send(OneShot::Creak);
        }
    }
}
