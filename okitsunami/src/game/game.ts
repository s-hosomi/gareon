/* ゲームオーケストレーター:初期化・メインループ・UI連携API */
import * as THREE from "three";
import { G, ship } from "./context";
import { clamp, DEG } from "./util";
import { wind } from "./wind";
import { updateWaves, waveState } from "./waves";
import { buildSky } from "./sky";
import { updateWorld, weatherName, world } from "./world";
import { buildLightning } from "./lightning";
import { buildRain, updateRain } from "./rain";
import { buildWildlife, updateWildlife } from "./wildlife";
import { buildOcean } from "./ocean";
import { SHIP_DEFS, type ShipType } from "./ships/defs";
import { rebuildBoat } from "./ships";
import { buildSpray, updateSpray } from "./fx/spray";
import { buildSmoke } from "./fx/smoke";
import { initSound, setMuted, sound, updateSound } from "./audio/sound";
import { pointOfSailName, updateShip } from "./physics/ship";
import { buildCombat, fireBroadside, gunnery, respawnEnemy, updateCombat } from "./combat/combat";
import { updateTrail } from "./trail";
import { attachCameraControls, updateCamera } from "./camera";
import { applyQuality, buildComposer, renderFrame, resizeComposer, type Quality } from "./post";
import { useHud } from "../state/store";
import { loadSave, loadSettings, saveSave, saveSettings, type SaveData } from "../state/persist";

let stats: SaveData = { total_kills: 0, total_sinkings: 0, best_speed_kt: 0, total_play_seconds: 0 };
let lastKills = 0;
let saveTimer = 0;

const keys: Record<string, boolean> = {};

export function initGame(container: HTMLElement) {
  /* --- レンダラー --- */
  G.renderer = new THREE.WebGLRenderer({ antialias: true, powerPreference: "high-performance" });
  G.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  G.renderer.setSize(window.innerWidth, window.innerHeight);
  G.renderer.toneMapping = THREE.ACESFilmicToneMapping;
  G.renderer.toneMappingExposure = 1.15;
  G.renderer.outputColorSpace = THREE.SRGBColorSpace;
  G.renderer.shadowMap.enabled = true;
  G.renderer.shadowMap.type = THREE.PCFShadowMap;
  container.appendChild(G.renderer.domElement);

  G.scene = new THREE.Scene();
  G.scene.fog = new THREE.Fog(0x9fc4cf, 90, 460);
  G.camera = new THREE.PerspectiveCamera(62, window.innerWidth / window.innerHeight, 0.1, 1200);

  buildSky();
  buildOcean();
  ship.def = SHIP_DEFS.galleon;
  ship.type = "galleon";
  rebuildBoat("galleon");
  buildSpray();
  buildSmoke();
  buildRain();
  buildLightning();
  buildWildlife();
  buildCombat();
  buildLights();
  buildComposer(window.innerWidth, window.innerHeight);
  applyQuality("high");

  attachCameraControls(G.renderer.domElement);
  setupKeyboard();

  window.addEventListener("resize", () => {
    G.camera.aspect = window.innerWidth / window.innerHeight;
    G.camera.updateProjectionMatrix();
    G.renderer.setSize(window.innerWidth, window.innerHeight);
    resizeComposer(window.innerWidth, window.innerHeight);
  });

  G.onSink = sink;

  // デバッグ用ハンドル(コンソールから世界状態を触れる)
  (window as any).__OKITSU__ = { G, ship, world };

  /* --- 設定・戦績の読み込み(Rust側) --- */
  loadSettings().then((s) => {
    if (s.quality) setQuality(s.quality);
    if (s.muted != null) {
      sound.muted = s.muted;
      useHud.setState({ muted: s.muted });
    }
    if (s.last_ship && SHIP_DEFS[s.last_ship]) {
      useHud.setState({ shipType: s.last_ship });
    }
  });
  loadSave().then((s) => {
    stats = s;
    useHud.setState({ totalKills: s.total_kills, totalSinkings: s.total_sinkings });
  });

  requestAnimationFrame(animate);
}

function buildLights() {
  G.sunLight = new THREE.DirectionalLight(0xfff0d8, 3.0);
  G.sunLight.position.set(-180, 96, -105);
  G.sunLight.castShadow = true;
  G.sunLight.shadow.mapSize.set(2048, 2048);
  G.sunLight.shadow.camera.near = 120;
  G.sunLight.shadow.camera.far = 520;
  G.sunLight.shadow.camera.left = -45;
  G.sunLight.shadow.camera.right = 45;
  G.sunLight.shadow.camera.top = 45;
  G.sunLight.shadow.camera.bottom = -45;
  G.sunLight.shadow.bias = -0.0004;
  G.sunLight.shadow.normalBias = 0.6;
  G.scene.add(G.sunLight);
  G.scene.add(G.sunLight.target);
  G.ambLight = new THREE.AmbientLight(0x6e8fa0, 1.2);
  G.scene.add(G.ambLight);
  G.hemiLight = new THREE.HemisphereLight(0x99c2d4, 0x0e3a4a, 0.5);
  G.scene.add(G.hemiLight);
}

/* --- キーボード(PC操作) --- */
function setupKeyboard() {
  addEventListener("keydown", (e) => {
    keys[e.key] = true;
    if (e.key === "q" || e.key === "Q") fireBroadside(-1);
    if (e.key === "e" || e.key === "E") fireBroadside(1);
    if (e.key === "m" || e.key === "M") toggleMute();
  });
  addEventListener("keyup", (e) => {
    keys[e.key] = false;
  });
}

let keyAccum = 0;
function processKeys(dt: number) {
  keyAccum += dt;
  if (keyAccum < 0.033) return;
  keyAccum = 0;
  if (keys["ArrowLeft"] || keys["a"] || keys["A"]) {
    ship.rudder = clamp(ship.rudder - 0.08, -1, 1);
  } else if (keys["ArrowRight"] || keys["d"] || keys["D"]) {
    ship.rudder = clamp(ship.rudder + 0.08, -1, 1);
  } else if (!uiRudderHeld) {
    ship.rudder *= 0.9;
    if (Math.abs(ship.rudder) < 0.02) ship.rudder = 0;
  }
  if (keys["ArrowUp"] || keys["w"] || keys["W"]) {
    ship.trim = clamp(ship.trim + 0.02, 0, 1);
    ship.autoTrim = false;
  }
  if (keys["ArrowDown"] || keys["s"] || keys["S"]) {
    ship.trim = clamp(ship.trim - 0.02, 0, 1);
    ship.autoTrim = false;
  }
  ship.pumping = uiPumpHeld || !!keys["p"] || !!keys["P"];
}

/* --- HUD同期 --- */
let hudTimer = 0;
function syncHud(dt: number, twa: number) {
  const enemy = G.enemy!;
  // 毎フレーム:針・レバー・リロード
  useHud.setState({
    heading: ship.heading,
    windDir: wind.dir,
    rudder: ship.rudder,
    trim: ship.trim,
    autoTrim: ship.autoTrim,
    reloadL: gunnery.reloadL,
    reloadR: gunnery.reloadR,
  });
  hudTimer += dt;
  if (hudTimer > 0.2) {
    hudTimer = 0;
    const hh = Math.floor(world.time),
      mm = Math.floor((world.time % 1) * 60);
    let pos: string, luffing: boolean;
    if (Math.abs(ship.heel) / DEG > 18) {
      pos = "ヒール過大!帆を緩めろ";
      luffing = true;
    } else if (!ship.def.sail) {
      const th = ship.trim;
      pos = th < 0.05 ? "機関停止" : th < 0.4 ? "微速前進" : th < 0.78 ? "半速前進" : "全速前進";
      luffing = false;
    } else {
      [pos, luffing] = pointOfSailName(twa);
    }
    useHud.setState({
      speedKt: ship.speed * 1.944,
      windKt: wind.speed * 1.944,
      pointOfSail: pos,
      luffing,
      timeText: `${String(hh).padStart(2, "0")}:${String(mm).padStart(2, "0")}`,
      weather: weatherName(),
      water: ship.water,
      damage: ship.damage,
      enemyVisible: enemy.dist < 320 || enemy.state === "sinking",
      enemyHp: Math.max(0, 1 - enemy.damage),
      enemyDistText: enemy.state === "sinking" ? "撃沈!" : `${Math.round(enemy.dist)}m`,
      kills: enemy.kills,
    });
    // 戦績の更新
    const kt = ship.speed * 1.944;
    if (kt > stats.best_speed_kt) stats.best_speed_kt = kt;
    if (enemy.kills > lastKills) {
      stats.total_kills += enemy.kills - lastKills;
      lastKills = enemy.kills;
      useHud.setState({ totalKills: stats.total_kills });
      saveSave(stats);
    }
  }
  // プレイ時間(30秒ごとに保存)
  stats.total_play_seconds += dt;
  saveTimer += dt;
  if (saveTimer > 30) {
    saveTimer = 0;
    saveSave(stats);
  }
}

/* --- メインループ --- */
let lastT = 0;
function animate(now: number) {
  requestAnimationFrame(animate);
  const t = now * 0.001;
  const dt = Math.min(t - lastT, 0.05);
  lastT = t;
  if (!G.running || dt <= 0) return;

  processKeys(dt);
  updateWorld(dt, t); // 昼夜・天候・稲妻(風の強さもここで決まる)
  wind.update(t, dt);
  updateWaves(dt);
  const twa = updateShip(dt, t);
  updateCamera(dt);
  updateSpray(dt);
  updateSound(dt);
  updateTrail(dt);
  updateRain(dt);
  updateWildlife(dt, t);
  updateCombat(dt, t);
  syncHud(dt, twa);

  // シェーダーへ波と風の状態を転送
  const u = G.oceanMat.uniforms;
  u.uTime.value = t;
  for (let i = 0; i < waveState.length; i++) {
    (u.uDirX.value as Float32Array)[i] = waveState[i].dirX;
    (u.uDirZ.value as Float32Array)[i] = waveState[i].dirZ;
    (u.uAmp.value as Float32Array)[i] = waveState[i].amp;
  }
  u.uCenter.value.set(ship.x, ship.z);
  u.uBoatPos.value.set(ship.x, ship.z);
  u.uBoatDir.value.set(Math.sin(ship.heading), Math.cos(ship.heading));
  u.uWindDir.value.set(Math.sin(wind.dir), Math.cos(wind.dir));
  u.uSpeed.value = ship.speed;

  renderFrame();
}

/* =========================================================
   UI向け公開API
========================================================= */
let uiPumpHeld = false;
let uiRudderHeld = false;

export function startVoyage(type: ShipType) {
  if (type !== ship.type) rebuildBoat(type);
  useHud.setState({
    phase: "playing",
    shipType: type,
    sail: ship.def.sail,
    trimLabel: ship.def.trimLabel,
    gunLabels: ship.def.guns.labels,
    gunMode: ship.def.guns.mode,
  });
  gunnery.reloadL = 0;
  gunnery.reloadR = 0;
  G.running = true;
  ship.speed = 1.2; // 出航の初速
  initSound(); // ユーザー操作を起点に音を開始
  saveSettings({ quality: useHud.getState().quality, muted: sound.muted, last_ship: type });
}

function sink() {
  if (!G.running) return;
  G.running = false;
  stats.total_sinkings += 1;
  useHud.setState({ phase: "gameover", totalSinkings: stats.total_sinkings });
  saveSave(stats);
}

export function resetGame() {
  ship.speed = 1.2;
  ship.water = 0;
  ship.damage = 0;
  ship.heel = 0;
  ship.pitch = 0;
  ship.roll = 0;
  ship.pumping = false;
  if (ship.def.sail) {
    ship.trim = 0.5;
    ship.autoTrim = true;
  } else {
    ship.trim = 0.6;
    ship.autoTrim = false;
  }
  world.storminess = 0.2;
  world.targetStorm = 0.18;
  world.stormTimer = 150;
  gunnery.reloadL = 0;
  gunnery.reloadR = 0;
  respawnEnemy();
  lastKills = 0;
  if (G.enemy) G.enemy.kills = 0;
  for (const b of G.balls) {
    b.active = false;
    b.mesh.visible = false;
  }
  useHud.setState({ phase: "playing", kills: 0 });
  G.running = true;
}

export function setRudder(v: number, held: boolean) {
  ship.rudder = clamp(v, -1, 1);
  uiRudderHeld = held;
}

export function setTrim(v: number) {
  ship.trim = clamp(v, 0, 1);
  ship.autoTrim = false;
}

export function setAutoTrim(on: boolean) {
  ship.autoTrim = on;
}

export function setPumping(on: boolean) {
  uiPumpHeld = on;
  ship.pumping = on;
}

export function firePort() {
  fireBroadside(-1);
}
export function fireStarboard() {
  fireBroadside(1);
}

export function toggleMute() {
  if (!sound.ctx) initSound();
  const m = !sound.muted;
  setMuted(m);
  useHud.setState({ muted: m });
  saveSettings({ quality: useHud.getState().quality, muted: m, last_ship: useHud.getState().shipType });
}

export function setQuality(q: Quality) {
  applyQuality(q);
  useHud.setState({ quality: q });
  saveSettings({ quality: q, muted: sound.muted, last_ship: useHud.getState().shipType });
}
