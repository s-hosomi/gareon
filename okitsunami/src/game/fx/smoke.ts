/* 砲煙・煙突の煙(ゆっくり膨らんで風に漂う白煙) */
import * as THREE from "three";
import { G } from "./../context";
import { lerp } from "./../util";
import { wind } from "./../wind";

export function buildSmoke() {
  const N = 140; // PC向け増量
  const geo = new THREE.BufferGeometry();
  const pos = new Float32Array(N * 3);
  for (let i = 0; i < N; i++) pos[i * 3 + 1] = -100;
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  const cv = document.createElement("canvas");
  cv.width = cv.height = 48;
  const g = cv.getContext("2d")!;
  const grad = g.createRadialGradient(24, 24, 2, 24, 24, 23);
  grad.addColorStop(0, "rgba(235,235,230,0.7)");
  grad.addColorStop(0.55, "rgba(210,212,210,0.35)");
  grad.addColorStop(1, "rgba(200,202,200,0)");
  g.fillStyle = grad;
  g.fillRect(0, 0, 48, 48);
  const tex = new THREE.CanvasTexture(cv);
  tex.colorSpace = THREE.SRGBColorSpace;
  const mat = new THREE.PointsMaterial({
    size: 2.6,
    map: tex,
    transparent: true,
    opacity: 0.85,
    depthWrite: false,
    color: 0xe8e9e6,
    sizeAttenuation: true,
  });
  const mesh = new THREE.Points(geo, mat);
  mesh.frustumCulled = false;
  G.scene.add(mesh);
  G.smoke = { mesh, pos, vel: new Float32Array(N * 3), life: new Float32Array(N), next: 0, N };
}

export function emitSmoke(
  x: number, y: number, z: number, n: number,
  vx: number, vy: number, vz: number, spread: number
) {
  const smoke = G.smoke;
  if (!smoke) return;
  for (let k = 0; k < n; k++) {
    const i = smoke.next;
    smoke.next = (smoke.next + 1) % smoke.N;
    smoke.pos[i * 3] = x + (Math.random() - 0.5) * spread;
    smoke.pos[i * 3 + 1] = y + (Math.random() - 0.5) * spread * 0.5;
    smoke.pos[i * 3 + 2] = z + (Math.random() - 0.5) * spread;
    smoke.vel[i * 3] = vx + (Math.random() - 0.5) * 1.6;
    smoke.vel[i * 3 + 1] = vy + Math.random() * 0.8;
    smoke.vel[i * 3 + 2] = vz + (Math.random() - 0.5) * 1.6;
    smoke.life[i] = 1.6 + Math.random() * 1.4;
  }
}

export function updateSmoke(dt: number) {
  const smoke = G.smoke;
  if (!smoke) return;
  const wv = wind.vec();
  for (let i = 0; i < smoke.N; i++) {
    if (smoke.life[i] <= 0) continue;
    smoke.life[i] -= dt;
    // 風に流されつつ減速して漂う
    smoke.vel[i * 3] = lerp(smoke.vel[i * 3], wv.x * 0.5, 1 - Math.exp(-dt * 1.2));
    smoke.vel[i * 3 + 2] = lerp(smoke.vel[i * 3 + 2], wv.y * 0.5, 1 - Math.exp(-dt * 1.2));
    smoke.vel[i * 3 + 1] *= Math.exp(-dt * 0.8);
    smoke.pos[i * 3] += smoke.vel[i * 3] * dt;
    smoke.pos[i * 3 + 1] += (smoke.vel[i * 3 + 1] + 0.5) * dt;
    smoke.pos[i * 3 + 2] += smoke.vel[i * 3 + 2] * dt;
    if (smoke.life[i] <= 0) smoke.pos[i * 3 + 1] = -100;
  }
  const attr = smoke.mesh.geometry.attributes.position as THREE.BufferAttribute;
  (attr.array as Float32Array).set(smoke.pos);
  attr.needsUpdate = true;
}
