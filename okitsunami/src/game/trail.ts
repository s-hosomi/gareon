/* 航跡の記録:過去の航路に泡の帯が残る */
import { G, ship } from "./context";
import { clamp } from "./util";

const trail = {
  pts: Array.from({ length: 20 }, () => ({ x: 0, z: 0, s: 0 })),
  timer: 0,
};

export function updateTrail(dt: number) {
  const s = Math.sin(ship.heading),
    c = Math.cos(ship.heading);
  const sx = ship.x - s * (ship.def.L + 1.2),
    sz = ship.z - c * (ship.def.L + 1.2); // 船尾の位置
  const str = clamp(ship.speed * 0.28, 0, 1);
  trail.timer += dt;
  if (trail.timer >= 0.3) {
    // 0.3秒ごとに航路を記録
    trail.timer = 0;
    trail.pts.pop();
    trail.pts.unshift({ x: sx, z: sz, s: str });
  }
  // 先頭の点は常に現在の船尾を追う
  trail.pts[0].x = sx;
  trail.pts[0].z = sz;
  trail.pts[0].s = str;
  const uT = G.oceanMat.uniforms.uTrail.value;
  const uS = G.oceanMat.uniforms.uTrailStr.value as Float32Array;
  for (let i = 0; i < 20; i++) {
    uT[i].set(trail.pts[i].x, trail.pts[i].z);
    uS[i] = trail.pts[i].s;
  }
}
