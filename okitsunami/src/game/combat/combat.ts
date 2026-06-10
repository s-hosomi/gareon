/* 戦闘:大砲・砲弾・砲煙・敵船AI */
import * as THREE from "three";
import { G, ship, type Ball } from "../context";
import { DEG, clamp, lerp, wrapPi } from "../util";
import { wind } from "../wind";
import { seaHeight } from "../waves";
import { emitSmoke, updateSmoke } from "../fx/smoke";
import { emitWaterColumn } from "../fx/spray";
import { playCannon, playImpact } from "../audio/sound";
import { sailEfficiency } from "../physics/ship";
import type { GunDef } from "../ships/defs";

/* --- 砲弾プール --- */
function buildBalls() {
  const geo = new THREE.SphereGeometry(0.17, 8, 6);
  const mat = new THREE.MeshStandardMaterial({ color: 0x1d1f22, roughness: 0.5, metalness: 0.5 });
  for (let i = 0; i < 18; i++) {
    const m = new THREE.Mesh(geo, mat);
    m.visible = false;
    G.scene.add(m);
    G.balls.push({ mesh: m, active: false, x: 0, y: 0, z: 0, vx: 0, vy: 0, vz: 0, from: "player", dmg: 0.14, big: false });
  }
}

function fireBall(x: number, y: number, z: number, dirX: number, dirZ: number, from: "player" | "enemy", gun?: GunDef) {
  const b = G.balls.find((b: Ball) => !b.active);
  if (!b) return;
  const big = gun && gun.big;
  const elev = ((big ? 6 : 9) + Math.random() * 3) * DEG; // 重砲は低伸弾道
  const yaw = (Math.random() - 0.5) * 4 * DEG;
  const ca = Math.cos(yaw),
    sa = Math.sin(yaw);
  const dx = dirX * ca - dirZ * sa,
    dz = dirX * sa + dirZ * ca;
  const v = (gun && gun.v) || 58;
  b.active = true;
  b.from = from;
  b.dmg = (gun && gun.dmg) || 0.14;
  b.big = !!big;
  b.x = x; b.y = y; b.z = z;
  b.vx = dx * v * Math.cos(elev);
  b.vy = v * Math.sin(elev);
  b.vz = dz * v * Math.cos(elev);
  b.mesh.scale.setScalar(big ? 2.2 : 1);
  b.mesh.visible = true;
}

/* --- 斉射(船種の砲定義に従う) --- */
export const gunnery = { reloadL: 0, reloadR: 0 };

export function fireBroadside(side: number) {
  // side: -1=左舷 +1=右舷(船首砲は side 無視)
  const gun = ship.def.guns;
  if (gun.mode === "bow") side = -1; // 船首砲はLスロットを使う
  const rl = side < 0 ? "reloadL" : "reloadR";
  if (gunnery[rl] > 0 || !G.running) return;
  gunnery[rl] = gun.reload;
  const s = Math.sin(ship.heading),
    c = Math.cos(ship.heading);
  if (gun.mode === "turret") {
    // 砲塔が今向いている方向へ連装で射撃(左=前部砲塔、右=後部砲塔)
    const tg = G.boat.userData.turrets[side < 0 ? 0 : 1];
    const aim = ship.heading + tg.rotation.y; // 砲塔の世界方位
    const ax = Math.sin(aim),
      az = Math.cos(aim);
    const rxp = -Math.cos(aim),
      rzp = Math.sin(aim); // 砲身の左右オフセット方向
    // 砲塔の世界位置(モデルは-Zが前なので local z は後方オフセット)
    const tz = tg.userData.z;
    const bx0 = ship.x - s * tz,
      bz0 = ship.z - c * tz;
    for (const off of [-0.62, 0.62]) {
      const gx = bx0 + ax * 3.6 + rxp * off;
      const gz = bz0 + az * 3.6 + rzp * off;
      const gy = ship.y + gun.gy;
      fireBall(gx, gy, gz, ax, az, "player", gun);
      emitSmoke(gx + ax * 1.6, gy, gz + az * 1.6, 8, ax * 11, 0.7, az * 11, 1.8);
    }
    playCannon(1.35);
    G.camShake = Math.max(G.camShake, 0.6);
    return;
  }
  if (gun.mode === "bow") {
    // 船首から前方へ1発(舵で狙う)
    const gx = ship.x + s * (ship.def.L + 0.8);
    const gz = ship.z + c * (ship.def.L + 0.8);
    const gy = ship.y + gun.gy;
    fireBall(gx, gy, gz, s, c, "player", gun);
    emitSmoke(gx + s * 1.0, gy, gz + c * 1.0, 4, s * 7, 0.6, c * 7, 0.9);
  } else {
    // 右舷の単位ベクトルは (-cos h, sin h)。side=+1で右舷、-1で左舷
    const rx = -c * side,
      rz = s * side;
    for (const along of gun.alongs!) {
      const gx = ship.x + s * along + rx * ((gun.gx ?? 0) + 0.4);
      const gz = ship.z + c * along + rz * ((gun.gx ?? 0) + 0.4);
      const gy = ship.y + gun.gy;
      fireBall(gx, gy, gz, rx, rz, "player", gun);
      emitSmoke(gx + rx * 1.4, gy, gz + rz * 1.4, gun.big ? 8 : 5, rx * (gun.big ? 10 : 7), 0.6, rz * (gun.big ? 10 : 7), gun.big ? 1.8 : 1.2);
    }
  }
  playCannon(gun.big ? 1.35 : 1.0);
  G.camShake = Math.max(G.camShake, gun.big ? 0.6 : 0.35);
}

/* --- 敵船(黒帆の海賊狩り) --- */
function makeWarship() {
  const g = new THREE.Group();
  const hullMat = new THREE.MeshStandardMaterial({ color: 0x2e2620, roughness: 0.85 });
  const trimMat = new THREE.MeshStandardMaterial({ color: 0x6e1f1a, roughness: 0.8 });
  const sailMat = new THREE.MeshStandardMaterial({ color: 0x2b2d31, roughness: 0.9, side: THREE.DoubleSide });
  // 船体(中央+船首の楔+船尾楼)
  const hull = new THREE.Mesh(new THREE.BoxGeometry(4.6, 3.0, 15), hullMat);
  hull.position.y = 1.2;
  g.add(hull);
  const stripe = new THREE.Mesh(new THREE.BoxGeometry(4.7, 0.5, 15), trimMat);
  stripe.position.y = 2.45;
  g.add(stripe);
  const bow = new THREE.Mesh(new THREE.ConeGeometry(2.2, 4.5, 4), hullMat);
  bow.rotation.x = -Math.PI / 2;
  bow.rotation.y = Math.PI / 4;
  bow.scale.set(1.05, 1, 0.62);
  bow.position.set(0, 1.3, -9.5);
  g.add(bow);
  const castle = new THREE.Mesh(new THREE.BoxGeometry(4.0, 1.6, 4.2), hullMat);
  castle.position.set(0, 3.4, 5.2);
  g.add(castle);
  // マストと黒帆
  for (const [mz, h, w] of [[-4.8, 12, 5.2], [0.2, 14.5, 6.2], [5.0, 10.5, 4.4]] as const) {
    const mast = new THREE.Mesh(new THREE.CylinderGeometry(0.16, 0.22, h, 6), hullMat);
    mast.position.set(0, h / 2 + 2.2, mz);
    g.add(mast);
    for (const [sy, sw] of [[h * 0.42, w], [h * 0.72, w * 0.74]] as const) {
      const sail = new THREE.Mesh(new THREE.PlaneGeometry(sw, h * 0.26), sailMat);
      sail.position.set(0, sy + 2.2, mz - 0.25);
      g.add(sail);
    }
  }
  // 赤い旗
  const flag = new THREE.Mesh(new THREE.PlaneGeometry(1.6, 0.9), new THREE.MeshBasicMaterial({ color: 0x9e1c1c, side: THREE.DoubleSide }));
  flag.position.set(0.8, 17.5, 0.2);
  g.add(flag);
  g.userData.flag = flag;
  g.traverse((o) => {
    if ((o as THREE.Mesh).isMesh) {
      o.castShadow = true;
      o.receiveShadow = true;
    }
  });
  return g;
}

export function buildCombat() {
  buildBalls();
  G.enemy = {
    mesh: makeWarship(),
    x: 0, z: 0, y: 0, heading: 0, speed: 3,
    pitch: 0, roll: 0,
    damage: 0, reload: 6, state: "fight", sinkT: 0,
    kills: 0, dist: 999,
  };
  G.scene.add(G.enemy.mesh);
  respawnEnemy();
}

export function respawnEnemy() {
  const enemy = G.enemy!;
  const bearing = ship.heading + (Math.random() < 0.5 ? 1 : -1) * (0.7 + Math.random() * 0.9);
  const dist = 260 + Math.random() * 80;
  enemy.x = ship.x + Math.sin(bearing) * dist;
  enemy.z = ship.z + Math.cos(bearing) * dist;
  enemy.heading = Math.atan2(ship.x - enemy.x, ship.z - enemy.z);
  enemy.damage = 0;
  enemy.speed = 3;
  enemy.reload = 7;
  enemy.state = "fight";
  enemy.sinkT = 0;
  enemy.mesh.visible = true;
  enemy.mesh.rotation.set(0, 0, 0);
}

function enemyFire(rx: number, rz: number) {
  const enemy = G.enemy!;
  const s = Math.sin(enemy.heading),
    c = Math.cos(enemy.heading);
  for (let k = 0; k < 4; k++) {
    const along = -4.5 + k * 3.0;
    const gx = enemy.x + s * along + rx * 2.5;
    const gz = enemy.z + c * along + rz * 2.5;
    const gy = enemy.y + 2.6;
    fireBall(gx, gy, gz, rx, rz, "enemy");
    emitSmoke(gx + rx * 1.2, gy, gz + rz * 1.2, 4, rx * 7, 0.6, rz * 7, 1.2);
  }
  playCannon(clamp(120 / enemy.dist, 0.15, 0.8));
}

/* --- 船体との命中判定(船のローカル座標で箱判定) --- */
function hitShip(b: Ball, sx: number, sz: number, sy: number, heading: number, halfL: number, halfW: number) {
  const dx = b.x - sx,
    dz = b.z - sz;
  const s = Math.sin(heading),
    c = Math.cos(heading);
  const along = dx * s + dz * c; // 前後方向
  const lat = dx * c - dz * s; // 左右方向
  return Math.abs(along) < halfL && Math.abs(lat) < halfW && b.y > sy - 1.5 && b.y < sy + 7;
}

export function updateCombat(dt: number, t: number) {
  const enemy = G.enemy;
  if (!enemy) return;

  // --- リロード ---
  gunnery.reloadL = Math.max(0, gunnery.reloadL - dt);
  gunnery.reloadR = Math.max(0, gunnery.reloadR - dt);

  // --- 砲弾の弾道 ---
  for (const b of G.balls) {
    if (!b.active) continue;
    b.vy -= 9.81 * dt;
    b.x += b.vx * dt;
    b.y += b.vy * dt;
    b.z += b.vz * dt;
    b.mesh.position.set(b.x, b.y, b.z);
    // 命中判定
    if (b.from === "player" && enemy.state === "fight" && hitShip(b, enemy.x, enemy.z, enemy.y, enemy.heading, 8.5, 3.2)) {
      b.active = false;
      b.mesh.visible = false;
      enemy.damage = Math.min(1, enemy.damage + b.dmg);
      emitSmoke(b.x, b.y, b.z, b.big ? 10 : 6, 0, 1.5, 0, b.big ? 2.4 : 1.5);
      playImpact(clamp(140 / enemy.dist, 0.2, 0.9));
      if (enemy.damage >= 1) {
        enemy.state = "sinking";
        enemy.sinkT = 0;
      }
      continue;
    }
    if (b.from === "enemy" && hitShip(b, ship.x, ship.z, ship.y, ship.heading, ship.def.hitAlong, ship.def.hitLat)) {
      b.active = false;
      b.mesh.visible = false;
      ship.damage = Math.min(1, ship.damage + 0.055 * ship.def.armor);
      ship.water = Math.min(1, ship.water + 0.03 * ship.def.armor);
      emitSmoke(b.x, b.y, b.z, 6, 0, 1.5, 0, 1.5);
      playImpact(1.0);
      G.camShake = Math.max(G.camShake, 0.7);
      continue;
    }
    // 着水
    const h = seaHeight(b.x, b.z, t);
    if (b.y <= h) {
      b.active = false;
      b.mesh.visible = false;
      emitWaterColumn(b.x, h, b.z, b.big ? 1.8 : 1.0);
    }
    if (b.y < -10 || Math.abs(b.x - ship.x) > 600) {
      b.active = false;
      b.mesh.visible = false;
    }
  }

  // --- 敵AI ---
  const dxp = ship.x - enemy.x,
    dzp = ship.z - enemy.z;
  enemy.dist = Math.hypot(dxp, dzp);
  const bearing = Math.atan2(dxp, dzp);

  if (enemy.state === "fight") {
    // 目標方位:遠ければ追跡、近ければ並走して舷側を向ける
    let desired: number;
    if (enemy.dist > 90) {
      desired = bearing; // 追跡
    } else {
      const a1 = bearing + Math.PI / 2,
        a2 = bearing - Math.PI / 2;
      desired = Math.abs(wrapPi(a1 - enemy.heading)) < Math.abs(wrapPi(a2 - enemy.heading)) ? a1 : a2;
    }
    // ノーゴーゾーン回避(横帆船は風上38°に立てない)
    const windFrom = wind.dir + Math.PI;
    const offWind = wrapPi(desired - windFrom);
    if (Math.abs(offWind) < 40 * DEG) {
      desired = windFrom + Math.sign(offWind || 1) * 42 * DEG;
    }
    // 回頭と帆走(常に最適トリムで走る熟練の敵クルー)
    const turn = clamp(wrapPi(desired - enemy.heading), -1, 1);
    enemy.heading += turn * 0.22 * dt * clamp(enemy.speed * 0.4, 0.3, 1);
    const twaE = wrapPi(enemy.heading - windFrom);
    const effE = sailEfficiency(twaE);
    const targetSpd = effE * clamp(wind.speed * 0.5, 1.5, 6.2) * (1 - enemy.damage * 0.4);
    enemy.speed = lerp(enemy.speed, targetSpd, 1 - Math.exp(-dt * 0.25));
    enemy.x += Math.sin(enemy.heading) * enemy.speed * dt;
    enemy.z += Math.cos(enemy.heading) * enemy.speed * dt;

    // 砲撃:射程内でプレイヤーがほぼ真横にいるとき
    enemy.reload -= dt;
    if (enemy.reload <= 0 && enemy.dist < 110) {
      const s = Math.sin(enemy.heading),
        c = Math.cos(enemy.heading);
      const lat = dxp * c - dzp * s; // プレイヤーの左右位置
      const along = dxp * s + dzp * c;
      if (Math.abs(Math.atan2(Math.abs(along), Math.abs(lat))) < 32 * DEG) {
        const side = Math.sign(lat) || 1;
        enemyFire(c * side, -s * side);
        enemy.reload = 9 + Math.random() * 3;
      }
    }
    // 大破した敵は煙を引く
    if (enemy.damage > 0.45 && Math.random() < dt * 6) {
      emitSmoke(enemy.x, enemy.y + 4, enemy.z, 1, 0, 2.2, 0, 2.0);
    }
  } else if (enemy.state === "sinking") {
    enemy.sinkT += dt;
    enemy.speed *= Math.exp(-dt * 0.5);
    enemy.x += Math.sin(enemy.heading) * enemy.speed * dt;
    enemy.z += Math.cos(enemy.heading) * enemy.speed * dt;
    if (Math.random() < dt * 10) emitSmoke(enemy.x, enemy.y + 3, enemy.z, 1, 0, 2.5, 0, 2.4);
    if (enemy.sinkT > 8) {
      enemy.kills++;
      respawnEnemy();
    }
  }

  // --- 敵の姿勢(波に乗せる) ---
  const sE = Math.sin(enemy.heading),
    cE = Math.cos(enemy.heading);
  const hB = seaHeight(enemy.x + sE * 7, enemy.z + cE * 7, t);
  const hS = seaHeight(enemy.x - sE * 7, enemy.z - cE * 7, t);
  const sinkY = enemy.state === "sinking" ? -enemy.sinkT * 0.85 : 0;
  enemy.y = lerp(enemy.y, (hB + hS) / 2 + sinkY, 1 - Math.exp(-dt * 2.2));
  enemy.pitch = lerp(enemy.pitch, Math.atan2(hB - hS, 14) + (enemy.state === "sinking" ? enemy.sinkT * 0.06 : 0), 1 - Math.exp(-dt * 2));
  enemy.roll = lerp(enemy.roll, Math.sin(t * 0.6 + 2) * 0.04 + (enemy.state === "sinking" ? enemy.sinkT * 0.05 : 0), 1 - Math.exp(-dt * 2));
  enemy.mesh.position.set(enemy.x, enemy.y, enemy.z);
  enemy.mesh.rotation.set(0, 0, 0);
  enemy.mesh.rotateY(enemy.heading + Math.PI);
  enemy.mesh.rotateX(enemy.pitch);
  enemy.mesh.rotateZ(enemy.roll);
  // 旗は風になびく向き
  const wv2 = wind.vec();
  enemy.mesh.userData.flag.rotation.y = Math.atan2(wv2.x, wv2.y) - enemy.heading - Math.PI + Math.PI / 2;

  updateSmoke(dt);
}
