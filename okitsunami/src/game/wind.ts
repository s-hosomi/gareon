/* 風システム(突風・風向変化) */
import * as THREE from "three";
import { DEG, lerp } from "./util";

export const wind = {
  baseSpeed: 7.0, // m/s
  speed: 7.0,
  dir: -35 * DEG, // 風が「吹いて行く」方向(世界座標)
  baseDir: -35 * DEG,
  update(t: number, dt: number) {
    // ゆっくりした風向の振れ + 突風(複数周期の合成ノイズ)
    const gust =
      Math.sin(t * 0.31) * 0.45 +
      Math.sin(t * 0.83 + 1.7) * 0.3 +
      Math.sin(t * 1.9 + 0.4) * 0.18 +
      Math.sin(t * 4.3 + 2.2) * 0.08;
    const veer = Math.sin(t * 0.07) * 0.5 + Math.sin(t * 0.023 + 3) * 0.7;
    const targetSpeed = this.baseSpeed * (1 + gust * 0.38);
    const targetDir = this.baseDir + veer * 14 * DEG;
    this.speed = lerp(this.speed, targetSpeed, 1 - Math.exp(-dt * 0.8));
    this.dir = lerp(this.dir, targetDir, 1 - Math.exp(-dt * 0.3));
  },
  vec() {
    return new THREE.Vector2(Math.sin(this.dir), Math.cos(this.dir)).multiplyScalar(this.speed);
  },
};
