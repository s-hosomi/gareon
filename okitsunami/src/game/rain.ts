/* 雨(風に流されるラインの筋) */
import * as THREE from "three";
import { G } from "./context";
import { wind } from "./wind";
import { world } from "./world";

export function buildRain() {
  const N = 520; // PC向けに増量
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(N * 6), 3));
  const mat = new THREE.LineBasicMaterial({ color: 0xa8becc, transparent: true, opacity: 0, depthWrite: false });
  G.rain = { mesh: new THREE.LineSegments(geo, mat), drops: new Float32Array(N * 3), N };
  G.rain.mesh.visible = false;
  G.rain.mesh.frustumCulled = false;
  for (let i = 0; i < N; i++) {
    G.rain.drops[i * 3] = (Math.random() - 0.5) * 70;
    G.rain.drops[i * 3 + 1] = Math.random() * 40;
    G.rain.drops[i * 3 + 2] = (Math.random() - 0.5) * 70;
  }
  G.scene.add(G.rain.mesh);
}

export function updateRain(dt: number) {
  const rain = G.rain;
  if (!rain) return;
  const amt = world.rainAmt;
  rain.mesh.visible = amt > 0.02;
  (rain.mesh.material as THREE.LineBasicMaterial).opacity = amt * 0.45;
  if (!rain.mesh.visible) return;
  const wv = wind.vec();
  const vx = wv.x * 0.8,
    vy = -24,
    vz = wv.y * 0.8;
  const len = 0.05; // 筋の長さ係数
  const p = (rain.mesh.geometry.attributes.position as THREE.BufferAttribute).array as Float32Array;
  const cx = G.camera.position.x,
    cy = G.camera.position.y,
    cz = G.camera.position.z;
  for (let i = 0; i < rain.N; i++) {
    let x = rain.drops[i * 3],
      y = rain.drops[i * 3 + 1],
      z = rain.drops[i * 3 + 2];
    x += vx * dt; y += vy * dt; z += vz * dt;
    if (y < -6) {
      x = (Math.random() - 0.5) * 70;
      z = (Math.random() - 0.5) * 70;
      y = 22 + Math.random() * 18;
    }
    rain.drops[i * 3] = x; rain.drops[i * 3 + 1] = y; rain.drops[i * 3 + 2] = z;
    const wx = cx + x, wy = cy + y - 12, wz = cz + z;
    p[i * 6] = wx; p[i * 6 + 1] = wy; p[i * 6 + 2] = wz;
    p[i * 6 + 3] = wx + vx * len; p[i * 6 + 4] = wy + vy * len; p[i * 6 + 5] = wz + vz * len;
  }
  (rain.mesh.geometry.attributes.position as THREE.BufferAttribute).needsUpdate = true;
}
