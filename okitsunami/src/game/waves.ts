/* =========================================================
   波スペクトラム — CPU(浮力・着弾)とGPU(海面描画)の単一ソース
   高調波・チョップ係数もここだけで定義し、GLSLチャンクを生成する。
   ※旧版はJSとシェーダーの二重実装だったが、本実装では必ず一致する。
========================================================= */
import { DEG, clamp, lerp } from "./util";
import { wind } from "./wind";

export const WAVE_DEFS = [
  { dir: 8 * DEG, len: 85, amp: 0.34, speedMul: 1.0 }, // 長いうねり
  { dir: 0 * DEG, len: 52, amp: 0.5, speedMul: 1.0 },
  { dir: 16 * DEG, len: 34, amp: 0.36, speedMul: 1.0 },
  { dir: -24 * DEG, len: 21, amp: 0.22, speedMul: 1.05 },
  { dir: 33 * DEG, len: 13, amp: 0.12, speedMul: 1.1 },
  { dir: -44 * DEG, len: 8.0, amp: 0.07, speedMul: 1.15 },
  { dir: 57 * DEG, len: 5.0, amp: 0.04, speedMul: 1.25 }, // 風浪
  { dir: -66 * DEG, len: 3.2, amp: 0.024, speedMul: 1.35 },
];
export const GRAV = 9.81;

/* 山が鋭く谷が広い波形を作る高調波(JSとGLSLで共有) */
export const HARM = { a2: 0.18, p2: 1.2, a3: 0.07, p3: 2.1 };
/* ゲルストナー水平変位(チョップ)の係数 */
export const CHOP = 0.52;

export const waveState = WAVE_DEFS.map((w) => ({
  dirX: Math.sin(w.dir),
  dirZ: Math.cos(w.dir),
  k: (2 * Math.PI) / w.len,
  omega: Math.sqrt((GRAV * 2 * Math.PI) / w.len) * w.speedMul,
  amp: w.amp,
  baseAmp: w.amp,
  baseDir: w.dir,
  curDir: w.dir,
}));

export const NW = waveState.length;

export function updateWaves(dt: number) {
  const windFactor = clamp(wind.speed / 7.0, 0.35, 3.1); // 風速→波高(嵐は3倍超)
  for (const w of waveState) {
    const targetAmp = w.baseAmp * windFactor;
    w.amp = lerp(w.amp, targetAmp, 1 - Math.exp(-dt * 0.15)); // 海はゆっくり育つ
    const targetDir = w.baseDir * 0.45 + wind.dir * 0.55; // 風向へ寄る
    w.curDir = lerp(w.curDir, targetDir, 1 - Math.exp(-dt * 0.05));
    w.dirX = Math.sin(w.curDir);
    w.dirZ = Math.cos(w.curDir);
  }
}

/* CPU側 波高サンプリング(浮力・着弾用) — GLSLのwaveH()と同一式 */
export function seaHeight(x: number, z: number, t: number) {
  let h = 0;
  for (const w of waveState) {
    const f = w.k * (w.dirX * x + w.dirZ * z) - w.omega * t;
    h += w.amp * (Math.sin(f) + HARM.a2 * Math.sin(2 * f + HARM.p2) + HARM.a3 * Math.sin(3 * f + HARM.p3));
  }
  return h;
}

/* GPU側 波高関数のGLSLチャンク(uniform宣言込み)。
   定数はすべて上のJS定義から埋め込まれるため、両者は構造的に一致する。 */
export const WAVE_GLSL = /* glsl */ `
#define NW ${NW}
uniform float uDirX[NW]; uniform float uDirZ[NW];
uniform float uK[NW]; uniform float uOmega[NW]; uniform float uAmp[NW];

float waveH(vec2 p, float tt){
  float h = 0.0;
  for(int i=0;i<NW;i++){
    float f = uK[i]*(uDirX[i]*p.x + uDirZ[i]*p.y) - uOmega[i]*tt;
    // 山が鋭く谷が広い実海面の波形(高調波を重ねる)
    h += uAmp[i]*(sin(f) + ${HARM.a2.toFixed(4)}*sin(2.0*f + ${HARM.p2.toFixed(4)}) + ${HARM.a3.toFixed(4)}*sin(3.0*f + ${HARM.p3.toFixed(4)}));
  }
  return h;
}

vec2 waveChop(vec2 p, float tt){
  vec2 disp = vec2(0.0);
  for(int i=0;i<NW;i++){
    float f = uK[i]*(uDirX[i]*p.x + uDirZ[i]*p.y) - uOmega[i]*tt;
    disp += vec2(uDirX[i], uDirZ[i]) * uAmp[i] * ${CHOP.toFixed(4)} * cos(f);
  }
  return disp;
}
`;
