/* 世界システム:昼夜サイクル・天候・霧・光源・稲妻トリガ */
import * as THREE from "three";
import { G } from "./context";
import { clamp, lerp, sstep } from "./util";
import { wind } from "./wind";
import { strikeLightning } from "./lightning";
import { playThunder } from "./audio/sound";

/* 時間帯パレット(太陽高度ごとの空・霧・光の色) */
const PALETTE = [
  { e: -0.5, horizon: 0x0a1426, mid: 0x081020, zenith: 0x04070f, sun: 0xc7d4ee, glow: 0x8aa0c8, fog: 0x0a1320, sunInt: 0.3, ambInt: 0.3, amb: 0x36476a, night: 1.0, star: 1.0 },
  { e: -0.18, horizon: 0x1c1c34, mid: 0x10142a, zenith: 0x070a16, sun: 0xc7d4ee, glow: 0x8aa0c8, fog: 0x121a2c, sunInt: 0.3, ambInt: 0.32, amb: 0x3c4a70, night: 0.92, star: 0.85 },
  { e: -0.02, horizon: 0xe07a3e, mid: 0x6a5577, zenith: 0x232f55, sun: 0xffc78a, glow: 0xff9a55, fog: 0xb08a78, sunInt: 0.7, ambInt: 0.5, amb: 0x6a6a88, night: 0.35, star: 0.15 },
  { e: 0.14, horizon: 0xeed4b0, mid: 0x99c2d4, zenith: 0x3e6b96, sun: 0xfff0d8, glow: 0xffd9a0, fog: 0x9fc4cf, sunInt: 1.25, ambInt: 0.75, amb: 0x6e8fa0, night: 0.0, star: 0.0 },
  { e: 0.55, horizon: 0xcfe3ee, mid: 0x8fc0dd, zenith: 0x2f74b4, sun: 0xfff8ec, glow: 0xfff2cf, fog: 0xb9d6e0, sunInt: 1.35, ambInt: 0.8, amb: 0x86a8ba, night: 0.0, star: 0.0 },
  { e: 0.95, horizon: 0xd8e8f0, mid: 0x8cc2e2, zenith: 0x2a6fb2, sun: 0xffffff, glow: 0xfff6da, fog: 0xc2dae4, sunInt: 1.4, ambInt: 0.85, amb: 0x8fb0c2, night: 0.0, star: 0.0 },
];
const STORM = {
  horizon: new THREE.Color(0x5b636b),
  mid: new THREE.Color(0x434b53),
  zenith: new THREE.Color(0x2b3138),
  fog: new THREE.Color(0x596169),
  amb: new THREE.Color(0x55606a),
  cloudLit: new THREE.Color(0x8a8f96),
  cloudShadow: new THREE.Color(0x2c3137),
};

export const world = {
  time: 13.5, // 時刻(h) 開始は昼下がり(日没まで実時間で約7分)
  daySec: 1800, // 1日=30分
  storminess: 0.12,
  targetStorm: 0.12,
  stormTimer: 150,
  rainAmt: 0,
  flash: 0,
  night: 0,
  boltLife: 0,
  thunderQueue: [] as Array<{ t: number; vol: number }>,
  colors: {
    horizon: new THREE.Color(),
    mid: new THREE.Color(),
    zenith: new THREE.Color(),
    sun: new THREE.Color(),
    glow: new THREE.Color(),
    fog: new THREE.Color(),
    amb: new THREE.Color(),
    cloudLit: new THREE.Color(),
    cloudShadow: new THREE.Color(),
  },
  sunDir: new THREE.Vector3(),
  moonDir: new THREE.Vector3(),
  activeDir: new THREE.Vector3(),
  activeCol: new THREE.Color(),
  pal: { sunInt: 1.25, ambInt: 0.75, night: 0, star: 0 },
};

const tmpColor = new THREE.Color();

function samplePalette(e: number) {
  let a = PALETTE[0],
    b = PALETTE[PALETTE.length - 1];
  for (let i = 0; i < PALETTE.length - 1; i++) {
    if (e >= PALETTE[i].e && e <= PALETTE[i + 1].e) {
      a = PALETTE[i];
      b = PALETTE[i + 1];
      break;
    }
  }
  const t = clamp((e - a.e) / (b.e - a.e + 1e-6), 0, 1);
  const C = world.colors;
  for (const k of ["horizon", "mid", "zenith", "sun", "glow", "fog", "amb"] as const) {
    C[k].setHex(a[k]).lerp(tmpColor.setHex(b[k]), t);
  }
  world.pal = {
    sunInt: lerp(a.sunInt, b.sunInt, t),
    ambInt: lerp(a.ambInt, b.ambInt, t),
    night: lerp(a.night, b.night, t),
    star: lerp(a.star, b.star, t),
  };
}

export function updateWorld(dt: number, t: number) {
  // --- 時間(夜は速く流れて朝が早く来る) ---
  const timeScale = 1 + world.night * 1.5;
  world.time = (world.time + (dt * 24 * timeScale) / world.daySec) % 24;
  const dayFrac = (world.time - 6) / 12;
  const sy = Math.sin(dayFrac * Math.PI) * 0.92; // 太陽高度
  const az = (world.time / 24) * Math.PI * 2 - Math.PI * 0.5;
  const hC = Math.sqrt(Math.max(1 - sy * sy, 0.001));
  world.sunDir.set(Math.cos(az) * hC, sy, Math.sin(az) * hC);
  const my = clamp(0.28 + 0.4 * -sy, 0.18, 0.75); // 月は太陽の反対側
  const mhC = Math.sqrt(1 - my * my);
  world.moonDir.set(Math.cos(az + Math.PI * 0.92) * mhC, my, Math.sin(az + Math.PI * 0.92) * mhC);

  // --- 天候の推移 ---
  world.stormTimer -= dt;
  if (world.stormTimer <= 0) {
    world.stormTimer = 100 + Math.random() * 130;
    const r = Math.random();
    world.targetStorm = r < 0.45 ? Math.random() * 0.25 : r < 0.75 ? 0.3 + Math.random() * 0.3 : 0.72 + Math.random() * 0.28;
  }
  world.storminess = lerp(world.storminess, world.targetStorm, 1 - Math.exp(-dt * 0.018));
  const storm = world.storminess;
  wind.baseSpeed = 4.5 + Math.pow(storm, 1.25) * 14.5; // 嵐は18m/s超
  world.rainAmt = sstep(0.52, 0.85, storm);

  // --- パレット(時間帯)+嵐の灰色を混ぜる ---
  samplePalette(sy);
  const C = world.colors;
  world.night = world.pal.night;
  const sBlend = storm * (0.85 - world.night * 0.45);
  C.horizon.lerp(STORM.horizon, sBlend);
  C.mid.lerp(STORM.mid, sBlend);
  C.zenith.lerp(STORM.zenith, sBlend);
  C.fog.lerp(STORM.fog, sBlend);
  C.amb.lerp(STORM.amb, sBlend);
  C.cloudLit.setHex(0xfff0dc).lerp(STORM.cloudLit, storm * 0.9).lerp(tmpColor.setHex(0x3a4660), world.night * 0.85);
  C.cloudShadow.setHex(0x8b9098).lerp(STORM.cloudShadow, storm * 0.9).lerp(tmpColor.setHex(0x10141f), world.night * 0.85);

  // --- 昼夜で光源を切り替え(太陽⇄月) ---
  const wt = sstep(-0.1, 0.0, sy);
  world.activeDir.copy(world.moonDir).lerp(world.sunDir, wt).normalize();
  world.activeCol.setHex(0xb9c8ea).lerp(C.sun, wt);
  const lightInt = lerp(0.34, world.pal.sunInt, wt) * (1 - storm * 0.55);

  G.sunLight.position.copy(world.activeDir).multiplyScalar(300).add(G.boat.position);
  G.sunLight.target.position.copy(G.boat.position);
  G.sunLight.target.updateMatrixWorld();
  G.sunLight.color.copy(world.activeCol);
  G.sunLight.intensity = lightInt * 2.4; // リニアワークフローぶん引き上げ
  G.ambLight.color.copy(C.amb);
  G.ambLight.intensity = (world.pal.ambInt * (1 - storm * 0.3) + world.flash * 1.1) * 1.6;
  G.hemiLight.color.copy(C.mid);
  G.hemiLight.groundColor.copy(C.fog).multiplyScalar(0.35);
  G.hemiLight.intensity = 0.5 * (1 - world.night * 0.5);

  // --- 霧(嵐と雨で視界が落ちる) ---
  const fogFar = (lerp(460, 195, storm) - world.rainAmt * 55) * (1 - world.night * 0.22);
  const fog = G.scene.fog as THREE.Fog;
  fog.color.copy(C.fog);
  fog.near = fogFar * 0.18;
  fog.far = fogFar;

  // --- 空シェーダーへ ---
  const su = G.skyMat.uniforms;
  su.uTime.value = t;
  su.uSunDir.value.copy(world.sunDir);
  su.uMoonDir.value.copy(world.moonDir);
  su.uHorizon.value.copy(C.horizon);
  su.uMid.value.copy(C.mid);
  su.uZenith.value.copy(C.zenith);
  su.uSunGlow.value.copy(C.glow);
  su.uCloudLit.value.copy(C.cloudLit);
  su.uCloudShadow.value.copy(C.cloudShadow);
  su.uCloudCover.value = clamp(0.28 + storm * 0.72, 0, 1);
  su.uStarAmt.value = world.pal.star;
  su.uNight.value = world.night;
  su.uFlash.value = world.flash;

  // --- 海シェーダーへ ---
  const ou = G.oceanMat.uniforms;
  ou.uSunDir.value.copy(world.activeDir);
  ou.uSunCol.value.copy(world.activeCol).multiplyScalar(lerp(0.5, 1.0, wt));
  ou.uHorizonCol.value.copy(C.horizon);
  ou.uMidCol.value.copy(C.mid);
  ou.uNight.value = world.night;
  ou.uFlash.value = world.flash;
  ou.uFogColor.value.copy(C.fog);
  ou.uFogNear.value = fog.near;
  ou.uFogFar.value = fog.far;

  // --- 船のランタン(夜に灯る) ---
  const lampGlow = world.night * (0.9 + 0.1 * Math.sin(t * 7.3));
  if (G.lanternLight) G.lanternLight.intensity = lampGlow * 14; // 物理減衰ぶん強め
  for (const m of G.boatLampMats) m.emissiveIntensity = 0.25 + lampGlow * 1.3;

  // --- 稲妻 ---
  world.flash = Math.max(world.flash - dt * 4.5, 0);
  if (storm > 0.72 && Math.random() < dt * (storm - 0.68) * 1.5) strikeLightning();
  if (world.boltLife > 0 && G.bolt) {
    world.boltLife -= dt;
    (G.bolt.material as THREE.LineBasicMaterial).opacity = (Math.max(world.boltLife, 0) / 0.22) * (0.55 + Math.random() * 0.45);
    G.bolt.visible = world.boltLife > 0;
    if (world.boltLife < 0.12 && world.boltLife > 0.08) world.flash = Math.max(world.flash, 0.65);
  }
  // 雷鳴(距離分だけ遅れて届く)
  for (let i = world.thunderQueue.length - 1; i >= 0; i--) {
    world.thunderQueue[i].t -= dt;
    if (world.thunderQueue[i].t <= 0) {
      playThunder(world.thunderQueue[i].vol);
      world.thunderQueue.splice(i, 1);
    }
  }
}

export function weatherName() {
  const s = world.storminess;
  if (s < 0.2) return "快晴";
  if (s < 0.45) return "晴れ";
  if (s < 0.62) return "曇り";
  if (s < 0.8) return "スコール";
  return "嵐";
}
