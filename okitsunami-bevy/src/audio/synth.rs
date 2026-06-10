//! DSPプリミティブと音源合成(WebAudio版 audio/sound.ts のフィルタ・エンベロープを忠実に再現)
//!
//! - Biquad は RBJ cookbook 係数(lowpass/highpass/bandpass)
//! - BedSource は常時鳴るベッド音(波・風・雨・機関)を1サンプルずつ合成する
//!   パラメータは256サンプルごとに Arc<BedParams> から読み直し、
//!   TS版 setTargetAtTime の時定数に合わせた一次スムージングでクリックノイズを防ぐ
//! - 単発音(砲声・被弾・雷・きしみ)は Vec<f32> にオフラインレンダリングして
//!   rodio::buffer::SamplesBuffer で再生する
#![allow(dead_code)]

use super::BedParams;
use std::sync::atomic::Ordering;
use std::sync::Arc;

pub const SAMPLE_RATE: u32 = 44100;
const FS: f32 = SAMPLE_RATE as f32;
const TAU: f32 = std::f32::consts::TAU;

/// パラメータ読み直しのブロック長(サンプル)
const BLOCK: u32 = 256;

/* ========== 乱数(音声スレッド専用の軽量LCG) ========== */

struct Lcg(u32);

impl Lcg {
    fn new(seed: u32) -> Self {
        Self(seed | 1)
    }
    /// -1..1 のホワイトノイズ
    fn noise(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.0 >> 8) as f32 / 8388608.0) - 1.0
    }
}

/// playbackRate 付きホワイトノイズ
/// (WebAudio の BufferSource.playbackRate 相当。線形補間なので rate<1 で自然に高域が落ち、
///  雷の轟き 0.45 / 砲声 0.6 / 風 0.93 / 雨 1.07 のスペクトル差を再現する)
struct RateNoise {
    rng: Lcg,
    rate: f32,
    phase: f32,
    cur: f32,
    next: f32,
}

impl RateNoise {
    fn new(seed: u32, rate: f32) -> Self {
        let mut rng = Lcg::new(seed);
        let cur = rng.noise();
        let next = rng.noise();
        Self { rng, rate, phase: 0.0, cur, next }
    }
    fn next_sample(&mut self) -> f32 {
        let v = self.cur + (self.next - self.cur) * self.phase;
        self.phase += self.rate;
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.cur = self.next;
            self.next = self.rng.noise();
        }
        v
    }
}

/* ========== RBJ biquad ========== */

/// RBJ biquad(WebAudio BiquadFilterNode 相当)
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
        // 初期値はパススルー
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 }
    }

    fn set(&mut self, b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) {
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    pub fn set_lowpass(&mut self, freq: f32, q: f32) {
        let w = TAU * freq / FS;
        let (s, c) = w.sin_cos();
        let alpha = s / (2.0 * q);
        self.set(
            (1.0 - c) * 0.5,
            1.0 - c,
            (1.0 - c) * 0.5,
            1.0 + alpha,
            -2.0 * c,
            1.0 - alpha,
        );
    }

    pub fn set_highpass(&mut self, freq: f32, q: f32) {
        let w = TAU * freq / FS;
        let (s, c) = w.sin_cos();
        let alpha = s / (2.0 * q);
        self.set(
            (1.0 + c) * 0.5,
            -(1.0 + c),
            (1.0 + c) * 0.5,
            1.0 + alpha,
            -2.0 * c,
            1.0 - alpha,
        );
    }

    /// 定ピークゲイン0dB型(WebAudioのbandpassと同じ)
    pub fn set_bandpass(&mut self, freq: f32, q: f32) {
        let w = TAU * freq / FS;
        let (s, c) = w.sin_cos();
        let alpha = s / (2.0 * q);
        self.set(alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }

    /// Direct Form I
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

impl Default for Biquad {
    fn default() -> Self {
        Self::new()
    }
}

/* ========== エンベロープ(WebAudio AudioParam 互換) ========== */

/// setValueAtTime + exponentialRampToValueAtTime の連なりを時刻 t で評価する。
/// points[0] が setValueAtTime、以降は exponentialRamp の(時刻, 値)。
fn exp_env(points: &[(f32, f32)], t: f32) -> f32 {
    if t <= points[0].0 {
        return points[0].1;
    }
    for w in points.windows(2) {
        let (t0, v0) = w[0];
        let (t1, v1) = w[1];
        if t <= t1 {
            // 指数補間: v0 * (v1/v0)^((t-t0)/(t1-t0))
            return v0 * (v1.max(1e-5) / v0.max(1e-5)).powf((t - t0) / (t1 - t0));
        }
    }
    points.last().unwrap().1
}

/// setTargetAtTime の時定数 τ → 1サンプルあたりの一次スムージング係数
fn smooth_k(tau: f32) -> f32 {
    1.0 - (-1.0 / (tau * FS)).exp()
}

/* ========== ベッド音(波・風・雨・機関) ========== */

/// 常時鳴るベッド音。TS版 initSound のオーディオグラフを1本のSourceに畳み込んだもの:
/// - 波  : ノイズ → LP380 Q0.4 → seaGain
/// - 雨  : ノイズ(rate1.07) → HP2600 Q0.5 → rainGain
/// - 風  : ノイズ(rate0.93) → BP(可変freq/Q) → windGain
/// - 機関: 鋸波 → LP220 Q0.8 → (engineGain + LFOサイン×lfoAmt) ※LFOはゲイン変調=ポンポン
/// 合計 × master(ミュート時は時定数0.1でフェード)
pub struct BedSource {
    pub params: Arc<BedParams>,
    block: u32,
    // ノイズ源(WebAudio版は共用バッファをplaybackRate違いで再生して位相をずらしている)
    sea_noise: RateNoise,
    rain_noise: RateNoise,
    wind_noise: RateNoise,
    // フィルタ
    sea_lp: Biquad,
    rain_hp: Biquad,
    wind_bp: Biquad,
    engine_lp: Biquad,
    // 発振器位相(0..1)
    eng_phase: f32,
    lfo_phase: f32,
    // ターゲット値(ブロック境界で読み直す)
    t_master: f32,
    t_wind_gain: f32,
    t_wind_freq: f32,
    t_wind_q: f32,
    t_sea_gain: f32,
    t_rain_gain: f32,
    t_engine_gain: f32,
    t_engine_freq: f32,
    t_lfo_freq: f32,
    t_lfo_amt: f32,
    // スムージング済みの現在値
    c_master: f32,
    c_wind_gain: f32,
    c_wind_freq: f32,
    c_wind_q: f32,
    c_sea_gain: f32,
    c_rain_gain: f32,
    c_engine_gain: f32,
    c_engine_freq: f32,
    c_lfo_freq: f32,
    c_lfo_amt: f32,
    // スムージング係数(TS版 setTargetAtTime の時定数に対応)
    k_master: f32,    // τ=0.1 (setMuted)
    k_wind_gain: f32, // τ=0.4
    k_wind_freq: f32, // τ=0.6
    k_wind_q: f32,    // τ=0.8
    k_sea: f32,       // τ=0.8
    k_rain: f32,      // τ=0.7
    k_lfo: f32,       // τ=0.3
    k_engine: f32,    // τ=0.3(漁船)/ 0.5(戦艦)— engine_tau から毎ブロック更新
}

impl BedSource {
    pub fn new(params: Arc<BedParams>) -> Self {
        let mut sea_lp = Biquad::new();
        sea_lp.set_lowpass(380.0, 0.4); // 波音:ローパスした低いノイズ
        let mut rain_hp = Biquad::new();
        rain_hp.set_highpass(2600.0, 0.5); // 雨音:ハイパスした細かいノイズ
        let mut wind_bp = Biquad::new();
        wind_bp.set_bandpass(800.0, 0.6); // 風音:バンドパスした中域ノイズ
        let mut engine_lp = Biquad::new();
        engine_lp.set_lowpass(220.0, 0.8); // 機関音のローパス

        let master = if params.muted.load(Ordering::Relaxed) { 0.0 } else { params.master.get() };
        let (wg, wf, wq) = (params.wind_gain.get(), params.wind_freq.get(), params.wind_q.get());
        let (sg, rg) = (params.sea_gain.get(), params.rain_gain.get());
        let (eg, ef, lf, la) = (
            params.engine_gain.get(),
            params.engine_freq.get(),
            params.engine_lfo_freq.get(),
            params.engine_lfo_amt.get(),
        );
        Self {
            params,
            block: 0,
            sea_noise: RateNoise::new(0x6f15_aaf2, 1.0),
            rain_noise: RateNoise::new(0x2545_f491, 1.07), // 波音と位相をずらす
            wind_noise: RateNoise::new(0x9e37_79b9, 0.93), // 同上
            sea_lp,
            rain_hp,
            wind_bp,
            engine_lp,
            eng_phase: 0.0,
            lfo_phase: 0.0,
            t_master: master,
            t_wind_gain: wg,
            t_wind_freq: wf,
            t_wind_q: wq,
            t_sea_gain: sg,
            t_rain_gain: rg,
            t_engine_gain: eg,
            t_engine_freq: ef,
            t_lfo_freq: lf,
            t_lfo_amt: la,
            c_master: master,
            c_wind_gain: wg,
            c_wind_freq: wf,
            c_wind_q: wq,
            c_sea_gain: sg,
            c_rain_gain: rg,
            c_engine_gain: eg,
            c_engine_freq: ef,
            c_lfo_freq: lf,
            c_lfo_amt: la,
            k_master: smooth_k(0.1),
            k_wind_gain: smooth_k(0.4),
            k_wind_freq: smooth_k(0.6),
            k_wind_q: smooth_k(0.8),
            k_sea: smooth_k(0.8),
            k_rain: smooth_k(0.7),
            k_lfo: smooth_k(0.3),
            k_engine: smooth_k(0.3),
        }
    }
}

impl Iterator for BedSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        // 256サンプルごとにパラメータを読み直す
        if self.block == 0 {
            let p = &self.params;
            self.t_master = if p.muted.load(Ordering::Relaxed) { 0.0 } else { p.master.get() };
            self.t_wind_gain = p.wind_gain.get();
            self.t_wind_freq = p.wind_freq.get();
            self.t_wind_q = p.wind_q.get();
            self.t_sea_gain = p.sea_gain.get();
            self.t_rain_gain = p.rain_gain.get();
            self.t_engine_gain = p.engine_gain.get();
            self.t_engine_freq = p.engine_freq.get();
            self.t_lfo_freq = p.engine_lfo_freq.get();
            self.t_lfo_amt = p.engine_lfo_amt.get();
            self.k_engine = smooth_k(p.engine_tau.get().max(0.05));
            // 風のバンドパス係数はブロック境界で更新(τ≫ブロック長なのでクリックは出ない)
            self.wind_bp.set_bandpass(self.c_wind_freq.clamp(40.0, 12000.0), self.c_wind_q.max(0.05));
        }
        self.block = (self.block + 1) % BLOCK;

        // 一次スムージング(setTargetAtTime 相当)
        self.c_master += (self.t_master - self.c_master) * self.k_master;
        self.c_wind_gain += (self.t_wind_gain - self.c_wind_gain) * self.k_wind_gain;
        self.c_wind_freq += (self.t_wind_freq - self.c_wind_freq) * self.k_wind_freq;
        self.c_wind_q += (self.t_wind_q - self.c_wind_q) * self.k_wind_q;
        self.c_sea_gain += (self.t_sea_gain - self.c_sea_gain) * self.k_sea;
        self.c_rain_gain += (self.t_rain_gain - self.c_rain_gain) * self.k_rain;
        self.c_engine_gain += (self.t_engine_gain - self.c_engine_gain) * self.k_engine;
        self.c_engine_freq += (self.t_engine_freq - self.c_engine_freq) * self.k_engine;
        self.c_lfo_freq += (self.t_lfo_freq - self.c_lfo_freq) * self.k_lfo;
        self.c_lfo_amt += (self.t_lfo_amt - self.c_lfo_amt) * self.k_lfo;

        // 波:ローパスした低いノイズ
        let sea = self.sea_lp.process(self.sea_noise.next_sample()) * self.c_sea_gain;
        // 雨:ハイパスした細かいノイズ
        let rain = self.rain_hp.process(self.rain_noise.next_sample()) * self.c_rain_gain;
        // 風:バンドパスした中域ノイズ(風速で音量と高さが変わる)
        let wind = self.wind_bp.process(self.wind_noise.next_sample()) * self.c_wind_gain;
        // 機関:鋸波 → LP220 → ゲイン(LFOがゲインに加算され漁船のポンポンになる)
        self.eng_phase += self.c_engine_freq / FS;
        if self.eng_phase >= 1.0 {
            self.eng_phase -= 1.0;
        }
        let saw = 2.0 * self.eng_phase - 1.0;
        self.lfo_phase += self.c_lfo_freq / FS;
        if self.lfo_phase >= 1.0 {
            self.lfo_phase -= 1.0;
        }
        let lfo = (self.lfo_phase * TAU).sin() * self.c_lfo_amt;
        let engine = self.engine_lp.process(saw) * (self.c_engine_gain + lfo);

        Some((sea + rain + wind + engine) * self.c_master)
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

/* ========== 単発音レンダラ ========== */

fn seed() -> u32 {
    rand::random::<u32>()
}

/// 砲声(TS版 playCannon):
/// ノイズ(rate0.6)→LP180 Q1.1、env 0.0001→vol*0.7@12ms→0.0001@0.9s
/// + 低い衝撃:サイン62→38Hz(指数スイープ0.3s)、env vol*0.5→0.0001@0.35s
pub fn render_cannon(vol: f32) -> Vec<f32> {
    let n = (1.0 * FS) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = RateNoise::new(seed(), 0.6);
    let mut lp = Biquad::new();
    lp.set_lowpass(180.0, 1.1);
    let boom_env = [(0.0, 0.0001), (0.012, vol * 0.7), (0.9, 0.0001)];
    let imp_env = [(0.0, vol * 0.5), (0.35, 0.0001)];
    let mut phase = 0.0f32;
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / FS;
        // 轟き
        *o = lp.process(noise.next_sample()) * exp_env(&boom_env, t);
        // 低い衝撃(oscはT+0.4で停止)
        if t < 0.4 {
            // exponentialRampToValueAtTime による周波数スイープ 62→38Hz
            let f = if t < 0.3 { 62.0 * (38.0f32 / 62.0).powf(t / 0.3) } else { 38.0 };
            phase += f / FS;
            *o += (phase * TAU).sin() * exp_env(&imp_env, t);
        }
    }
    out
}

/// 被弾(TS版 playImpact):ノイズ→BP330 Q1.4、env 0.0001→vol*0.5@10ms→0.0001@0.22s
pub fn render_impact(vol: f32) -> Vec<f32> {
    let n = (0.3 * FS) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = RateNoise::new(seed(), 1.0);
    let mut bp = Biquad::new();
    bp.set_bandpass(330.0, 1.4);
    let env = [(0.0, 0.0001), (0.01, vol * 0.5), (0.22, 0.0001)];
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / FS;
        *o = bp.process(noise.next_sample()) * exp_env(&env, t);
    }
    out
}

/// 雷鳴(TS版 playThunder):
/// 低い轟き:ノイズ(rate0.45)→LP95 Q1.3、env 0.0001→vol*0.55@60ms→0.0001@2.8s(3sまで)
/// 鋭い割れ目(近い雷ほど強い):ノイズ→BP900 Q1.6、env 0.0001→vol²*0.4@15ms→0.0001@0.35s(0.5sまで)
pub fn render_thunder(vol: f32) -> Vec<f32> {
    let n = (3.0 * FS) as usize;
    let mut out = vec![0.0f32; n];
    let mut rumble = RateNoise::new(seed(), 0.45);
    let mut lp = Biquad::new();
    lp.set_lowpass(95.0, 1.3);
    let g1 = [(0.0, 0.0001), (0.06, vol * 0.55), (2.8, 0.0001)];
    let mut crack = RateNoise::new(seed(), 1.0);
    let mut bp = Biquad::new();
    bp.set_bandpass(900.0, 1.6);
    let g2 = [(0.0, 0.0001), (0.015, vol * vol * 0.4), (0.35, 0.0001)];
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / FS;
        *o = lp.process(rumble.next_sample()) * exp_env(&g1, t);
        if t < 0.5 {
            *o += bp.process(crack.next_sample()) * exp_env(&g2, t);
        }
    }
    out
}

/// きしみ(TS版 playCreak):
/// 鋸波 f0=62+rand*28 → 0.7sで f0*0.78 へ線形スイープ、LP240 Q2.2、
/// env 0.0001→0.085@0.12s→0.0001@0.85s(0.9sまで)
pub fn render_creak() -> Vec<f32> {
    let n = (0.9 * FS) as usize;
    let mut out = vec![0.0f32; n];
    let mut rng = Lcg::new(seed());
    let f0 = 62.0 + (rng.noise() * 0.5 + 0.5) * 28.0;
    let mut lp = Biquad::new();
    lp.set_lowpass(240.0, 2.2);
    let env = [(0.0, 0.0001), (0.12, 0.085), (0.85, 0.0001)];
    let mut phase = 0.0f32;
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / FS;
        // linearRampToValueAtTime による周波数スイープ
        let f = f0 + (f0 * 0.78 - f0) * (t / 0.7).min(1.0);
        phase += f / FS;
        if phase >= 1.0 {
            phase -= 1.0;
        }
        let saw = 2.0 * phase - 1.0;
        *o = lp.process(saw) * exp_env(&env, t);
    }
    out
}
