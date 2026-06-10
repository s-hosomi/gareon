/* 船首の波しぶき・着弾の水柱(Pointsパーティクル) */
import * as THREE from "three";
import { G, ship } from "./../context";

export function buildSpray() {
  const N = 360; // PC向け増量
  const geo = new THREE.BufferGeometry();
  const pos = new Float32Array(N * 3);
  for (let i = 0; i < N; i++) pos[i * 3 + 1] = -100; // 最初は海中に隠す
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));

  const cv = document.createElement("canvas");
  cv.width = cv.height = 32;
  const g = cv.getContext("2d")!;
  const grad = g.createRadialGradient(16, 16, 1, 16, 16, 15);
  grad.addColorStop(0, "rgba(255,255,255,0.95)");
  grad.addColorStop(0.5, "rgba(235,250,255,0.5)");
  grad.addColorStop(1, "rgba(235,250,255,0)");
  g.fillStyle = grad;
  g.fillRect(0, 0, 32, 32);
  const tex = new THREE.CanvasTexture(cv);
  tex.colorSpace = THREE.SRGBColorSpace;

  const mat = new THREE.PointsMaterial({
    size: 0.85,
    map: tex,
    transparent: true,
    opacity: 0.9,
    depthWrite: false,
    color: 0xeefaff,
    sizeAttenuation: true,
  });
  const mesh = new THREE.Points(geo, mat);
  mesh.frustumCulled = false;
  G.scene.add(mesh);
  G.spray = { mesh, pos, vel: new Float32Array(N * 3), life: new Float32Array(N), next: 0, N };
}

export function emitSpray(x: number, y: number, z: number, n: number, power: number, s: number, c: number) {
  const spray = G.spray;
  if (!spray) return;
  for (let k = 0; k < n; k++) {
    const i = spray.next;
    spray.next = (spray.next + 1) % spray.N;
    const spread = Math.random() - 0.5;
    spray.pos[i * 3] = x + -c * spread * 2.6 + (Math.random() - 0.5) * 0.6;
    spray.pos[i * 3 + 1] = y + Math.random() * 0.4;
    spray.pos[i * 3 + 2] = z + s * spread * 2.6 + (Math.random() - 0.5) * 0.6;
    // 上+横+進行方向へ飛び散る
    spray.vel[i * 3] = s * ship.speed * 0.6 + -c * spread * (2.5 + power * 2) + (Math.random() - 0.5);
    spray.vel[i * 3 + 1] = 2.2 + Math.random() * 2.8 * power;
    spray.vel[i * 3 + 2] = c * ship.speed * 0.6 + s * spread * (2.5 + power * 2) + (Math.random() - 0.5);
    spray.life[i] = 0.7 + Math.random() * 0.7;
  }
}

/* 着弾の水柱(スプレーのプールへ直接書き込む) */
export function emitWaterColumn(x: number, y: number, z: number, power: number) {
  const spray = G.spray;
  if (!spray) return;
  const n = Math.ceil(10 + power * 10);
  for (let k = 0; k < n; k++) {
    const i = spray.next;
    spray.next = (spray.next + 1) % spray.N;
    const a = Math.random() * Math.PI * 2,
      r = Math.random() * 0.7;
    spray.pos[i * 3] = x + Math.sin(a) * r;
    spray.pos[i * 3 + 1] = y + Math.random() * 0.3;
    spray.pos[i * 3 + 2] = z + Math.cos(a) * r;
    spray.vel[i * 3] = Math.sin(a) * (0.8 + Math.random() * 1.6);
    spray.vel[i * 3 + 1] = 5.5 + Math.random() * 4.5 * power; // 高く吹き上がる
    spray.vel[i * 3 + 2] = Math.cos(a) * (0.8 + Math.random() * 1.6);
    spray.life[i] = 0.9 + Math.random() * 0.6;
  }
}

export function updateSpray(dt: number) {
  const spray = G.spray;
  if (!spray) return;
  for (let i = 0; i < spray.N; i++) {
    if (spray.life[i] <= 0) continue;
    spray.life[i] -= dt;
    if (spray.life[i] <= 0) {
      spray.pos[i * 3 + 1] = -100;
      continue;
    }
    spray.vel[i * 3 + 1] -= 7.5 * dt; // 重力(空気抵抗ぶん軽め)
    spray.pos[i * 3] += spray.vel[i * 3] * dt;
    spray.pos[i * 3 + 1] += spray.vel[i * 3 + 1] * dt;
    spray.pos[i * 3 + 2] += spray.vel[i * 3 + 2] * dt;
    if (spray.pos[i * 3 + 1] < -2) {
      spray.life[i] = 0;
      spray.pos[i * 3 + 1] = -100;
    }
  }
  const attr = spray.mesh.geometry.attributes.position as THREE.BufferAttribute;
  (attr.array as Float32Array).set(spray.pos);
  attr.needsUpdate = true;
}
