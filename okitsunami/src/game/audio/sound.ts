/* サウンド:WebAudio合成(風・波・雨・きしみ・雷・砲声・機関音) */
import { DEG, clamp } from "../util";
import { ship } from "../context";
import { wind } from "../wind";
import { world } from "../world";

interface SoundSystem {
  ctx: AudioContext | null;
  master: GainNode | null;
  windGain: GainNode | null;
  windFilter: BiquadFilterNode | null;
  seaGain: GainNode | null;
  rainGain: GainNode | null;
  engineOsc: OscillatorNode | null;
  engineLFO: OscillatorNode | null;
  engineLFOGain: GainNode | null;
  engineGain: GainNode | null;
  noiseBuf: AudioBuffer | null;
  muted: boolean;
  creakTimer: number;
}

export const sound: SoundSystem = {
  ctx: null, master: null, windGain: null, windFilter: null,
  seaGain: null, rainGain: null,
  engineOsc: null, engineLFO: null, engineLFOGain: null, engineGain: null,
  noiseBuf: null, muted: false, creakTimer: 5,
};

export function initSound() {
  if (sound.ctx) {
    sound.ctx.resume();
    return;
  }
  const AC = window.AudioContext || (window as any).webkitAudioContext;
  if (!AC) return;
  const ctx: AudioContext = new AC();
  sound.ctx = ctx;
  sound.master = ctx.createGain();
  sound.master.gain.value = 0.85;
  sound.master.connect(ctx.destination);

  // ホワイトノイズ(共用バッファ)
  const buf = ctx.createBuffer(1, ctx.sampleRate * 2, ctx.sampleRate);
  const d = buf.getChannelData(0);
  for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
  sound.noiseBuf = buf;

  // 波音:ローパスした低いノイズ
  const seaSrc = ctx.createBufferSource();
  seaSrc.buffer = buf;
  seaSrc.loop = true;
  const seaLP = ctx.createBiquadFilter();
  seaLP.type = "lowpass";
  seaLP.frequency.value = 380;
  seaLP.Q.value = 0.4;
  sound.seaGain = ctx.createGain();
  sound.seaGain.gain.value = 0.16;
  seaSrc.connect(seaLP).connect(sound.seaGain).connect(sound.master);
  seaSrc.start();

  // 雨音:ハイパスした細かいノイズ
  const rainSrc = ctx.createBufferSource();
  rainSrc.buffer = buf;
  rainSrc.loop = true;
  rainSrc.playbackRate.value = 1.07;
  const rainHP = ctx.createBiquadFilter();
  rainHP.type = "highpass";
  rainHP.frequency.value = 2600;
  rainHP.Q.value = 0.5;
  sound.rainGain = ctx.createGain();
  sound.rainGain.gain.value = 0.0;
  rainSrc.connect(rainHP).connect(sound.rainGain).connect(sound.master);
  rainSrc.start();

  // 機関音(戦艦・漁船用、帆船では無音)
  sound.engineOsc = ctx.createOscillator();
  sound.engineOsc.type = "sawtooth";
  sound.engineOsc.frequency.value = 50;
  sound.engineLFO = ctx.createOscillator(); // 漁船のポンポン用
  sound.engineLFO.frequency.value = 8;
  sound.engineLFOGain = ctx.createGain();
  sound.engineLFOGain.gain.value = 0;
  sound.engineLFO.connect(sound.engineLFOGain);
  const engLP = ctx.createBiquadFilter();
  engLP.type = "lowpass";
  engLP.frequency.value = 220;
  engLP.Q.value = 0.8;
  sound.engineGain = ctx.createGain();
  sound.engineGain.gain.value = 0;
  sound.engineLFOGain.connect(sound.engineGain.gain);
  sound.engineOsc.connect(engLP).connect(sound.engineGain).connect(sound.master);
  sound.engineOsc.start();
  sound.engineLFO.start();

  // 風音:バンドパスした中域ノイズ(風速で音量と高さが変わる)
  const windSrc = ctx.createBufferSource();
  windSrc.buffer = buf;
  windSrc.loop = true;
  windSrc.playbackRate.value = 0.93; // 波音と位相をずらす
  sound.windFilter = ctx.createBiquadFilter();
  sound.windFilter.type = "bandpass";
  sound.windFilter.frequency.value = 800;
  sound.windFilter.Q.value = 0.6;
  sound.windGain = ctx.createGain();
  sound.windGain.gain.value = 0.0;
  windSrc.connect(sound.windFilter).connect(sound.windGain).connect(sound.master);
  windSrc.start();
}

export function playCreak() {
  const ctx = sound.ctx;
  if (!ctx || !sound.master) return;
  const osc = ctx.createOscillator();
  osc.type = "sawtooth";
  const f0 = 62 + Math.random() * 28;
  osc.frequency.setValueAtTime(f0, ctx.currentTime);
  osc.frequency.linearRampToValueAtTime(f0 * 0.78, ctx.currentTime + 0.7);
  const lp = ctx.createBiquadFilter();
  lp.type = "lowpass";
  lp.frequency.value = 240;
  lp.Q.value = 2.2;
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, ctx.currentTime);
  g.gain.exponentialRampToValueAtTime(0.085, ctx.currentTime + 0.12);
  g.gain.exponentialRampToValueAtTime(0.0001, ctx.currentTime + 0.85);
  osc.connect(lp).connect(g).connect(sound.master);
  osc.start();
  osc.stop(ctx.currentTime + 0.9);
}

export function playThunder(vol: number) {
  const ctx = sound.ctx;
  if (!ctx || sound.muted || !sound.master || !sound.noiseBuf) return;
  const T = ctx.currentTime;
  // 低い轟き
  const rumble = ctx.createBufferSource();
  rumble.buffer = sound.noiseBuf;
  rumble.playbackRate.value = 0.45;
  const lp = ctx.createBiquadFilter();
  lp.type = "lowpass";
  lp.frequency.value = 95;
  lp.Q.value = 1.3;
  const g1 = ctx.createGain();
  g1.gain.setValueAtTime(0.0001, T);
  g1.gain.exponentialRampToValueAtTime(vol * 0.55, T + 0.06);
  g1.gain.exponentialRampToValueAtTime(0.0001, T + 2.8);
  rumble.connect(lp).connect(g1).connect(sound.master);
  rumble.start();
  rumble.stop(T + 3);
  // 鋭い割れ目(近い雷ほど強い)
  const crack = ctx.createBufferSource();
  crack.buffer = sound.noiseBuf;
  const bp = ctx.createBiquadFilter();
  bp.type = "bandpass";
  bp.frequency.value = 900;
  bp.Q.value = 1.6;
  const g2 = ctx.createGain();
  g2.gain.setValueAtTime(0.0001, T);
  g2.gain.exponentialRampToValueAtTime(vol * vol * 0.4, T + 0.015);
  g2.gain.exponentialRampToValueAtTime(0.0001, T + 0.35);
  crack.connect(bp).connect(g2).connect(sound.master);
  crack.start();
  crack.stop(T + 0.5);
}

export function playCannon(vol: number) {
  const ctx = sound.ctx;
  if (!ctx || sound.muted || !sound.master || !sound.noiseBuf) return;
  const T = ctx.currentTime;
  const boom = ctx.createBufferSource();
  boom.buffer = sound.noiseBuf;
  boom.playbackRate.value = 0.6;
  const lp = ctx.createBiquadFilter();
  lp.type = "lowpass";
  lp.frequency.value = 180;
  lp.Q.value = 1.1;
  const g1 = ctx.createGain();
  g1.gain.setValueAtTime(0.0001, T);
  g1.gain.exponentialRampToValueAtTime(vol * 0.7, T + 0.012);
  g1.gain.exponentialRampToValueAtTime(0.0001, T + 0.9);
  boom.connect(lp).connect(g1).connect(sound.master);
  boom.start();
  boom.stop(T + 1);
  // 低い衝撃
  const osc = ctx.createOscillator();
  osc.type = "sine";
  osc.frequency.setValueAtTime(62, T);
  osc.frequency.exponentialRampToValueAtTime(38, T + 0.3);
  const g2 = ctx.createGain();
  g2.gain.setValueAtTime(vol * 0.5, T);
  g2.gain.exponentialRampToValueAtTime(0.0001, T + 0.35);
  osc.connect(g2).connect(sound.master);
  osc.start();
  osc.stop(T + 0.4);
}

export function playImpact(vol: number) {
  const ctx = sound.ctx;
  if (!ctx || sound.muted || !sound.master || !sound.noiseBuf) return;
  const T = ctx.currentTime;
  const src = ctx.createBufferSource();
  src.buffer = sound.noiseBuf;
  const bp = ctx.createBiquadFilter();
  bp.type = "bandpass";
  bp.frequency.value = 330;
  bp.Q.value = 1.4;
  const g = ctx.createGain();
  g.gain.setValueAtTime(0.0001, T);
  g.gain.exponentialRampToValueAtTime(vol * 0.5, T + 0.01);
  g.gain.exponentialRampToValueAtTime(0.0001, T + 0.22);
  src.connect(bp).connect(g).connect(sound.master);
  src.start();
  src.stop(T + 0.3);
}

export function updateSound(dt: number) {
  if (!sound.ctx || sound.muted) return;
  const T = sound.ctx.currentTime;
  // 風:風速で音量・音程が上下(嵐は唸る)
  const wv = clamp((wind.speed - 2.5) / 13, 0, 0.55);
  sound.windGain!.gain.setTargetAtTime(wv, T, 0.4);
  sound.windFilter!.frequency.setTargetAtTime(480 + wind.speed * 85, T, 0.6);
  sound.windFilter!.Q.setTargetAtTime(0.6 + world.storminess * 1.4, T, 0.8);
  // 波:波の育ちと船速で音量が変わる
  const seaLevel = 0.1 + clamp(wind.speed / 7, 0.4, 2.2) * 0.07 + clamp(ship.speed * 0.012, 0, 0.06);
  sound.seaGain!.gain.setTargetAtTime(seaLevel, T, 0.8);
  // 雨:雨量に連動
  sound.rainGain!.gain.setTargetAtTime(world.rainAmt * 0.3, T, 0.7);
  // 機関音(機関船のみ)
  if (sound.engineGain) {
    const def = ship.def;
    if (!def.sail && ship.trim > 0.02) {
      const th = ship.trim;
      if (def.engine === "putt") {
        // 漁船:ポンポンと脈打つ
        sound.engineOsc!.frequency.setTargetAtTime(62 + th * 48, T, 0.3);
        sound.engineLFO!.frequency.setTargetAtTime(5 + th * 9, T, 0.3);
        sound.engineLFOGain!.gain.setTargetAtTime(0.05, T, 0.3);
        sound.engineGain.gain.setTargetAtTime(0.045 + th * 0.075, T, 0.3);
      } else {
        // 戦艦:深く唸るタービン
        sound.engineOsc!.frequency.setTargetAtTime(36 + th * 22, T, 0.5);
        sound.engineLFOGain!.gain.setTargetAtTime(0, T, 0.3);
        sound.engineGain.gain.setTargetAtTime(0.05 + th * 0.09, T, 0.5);
      }
    } else {
      sound.engineGain.gain.setTargetAtTime(0, T, 0.3);
    }
  }
  // きしみ:揺れているとき不定期に鳴る(時化は頻繁に)
  sound.creakTimer -= dt * (1 + world.storminess * 1.6);
  if (sound.creakTimer <= 0) {
    sound.creakTimer = 5 + Math.random() * 9;
    if (Math.abs(ship.roll) > 2.5 * DEG || Math.abs(ship.pitch) > 2.5 * DEG) playCreak();
  }
}

export function setMuted(m: boolean) {
  sound.muted = m;
  if (sound.master && sound.ctx) {
    sound.master.gain.setTargetAtTime(m ? 0 : 0.85, sound.ctx.currentTime, 0.1);
  }
}
