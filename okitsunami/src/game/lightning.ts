/* 稲妻のボルト(ジグザグ+枝分かれ) */
import * as THREE from "three";
import { G, ship } from "./context";
import { clamp } from "./util";
import { world } from "./world";

export function buildLightning() {
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(24 * 6), 3));
  G.bolt = new THREE.LineSegments(
    geo,
    new THREE.LineBasicMaterial({
      color: 0xeef4ff,
      transparent: true,
      opacity: 0,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
    })
  );
  G.bolt.visible = false;
  G.bolt.frustumCulled = false;
  G.scene.add(G.bolt);
}

export function strikeLightning() {
  if (!G.bolt) return;
  const ang = Math.random() * Math.PI * 2;
  const dist = 90 + Math.random() * 230;
  let x = ship.x + Math.sin(ang) * dist,
    z = ship.z + Math.cos(ang) * dist;
  const p = (G.bolt.geometry.attributes.position as THREE.BufferAttribute).array as Float32Array;
  let seg = 0,
    y = 115;
  const branchAt = 3 + Math.floor(Math.random() * 3);
  let brX = 0,
    brY = -300,
    brZ = 0;
  for (let i = 0; i < 9 && seg < 24; i++) {
    const ny = y - 115 / 9;
    const nx = x + (Math.random() - 0.5) * 9,
      nz = z + (Math.random() - 0.5) * 9;
    p[seg * 6] = x; p[seg * 6 + 1] = y; p[seg * 6 + 2] = z;
    p[seg * 6 + 3] = nx; p[seg * 6 + 4] = ny; p[seg * 6 + 5] = nz;
    if (i === branchAt) { brX = nx; brY = ny; brZ = nz; }
    x = nx; z = nz; y = ny; seg++;
  }
  // 枝分かれ
  let cx = brX, cy = brY, cz = brZ;
  for (let i = 0; i < 4 && seg < 24; i++) {
    const ny = cy - 9,
      nx = cx + 4 + (Math.random() - 0.5) * 8,
      nz = cz + (Math.random() - 0.5) * 8;
    p[seg * 6] = cx; p[seg * 6 + 1] = cy; p[seg * 6 + 2] = cz;
    p[seg * 6 + 3] = nx; p[seg * 6 + 4] = ny; p[seg * 6 + 5] = nz;
    cx = nx; cz = nz; cy = ny; seg++;
  }
  for (; seg < 24; seg++) {
    for (let k = 0; k < 6; k++) p[seg * 6 + k] = 0;
    p[seg * 6 + 1] = -200;
    p[seg * 6 + 4] = -200;
  }
  (G.bolt.geometry.attributes.position as THREE.BufferAttribute).needsUpdate = true;
  world.boltLife = 0.22;
  world.flash = 1.0;
  world.thunderQueue.push({ t: dist / 340, vol: clamp(85 / dist, 0.18, 1) });
}
