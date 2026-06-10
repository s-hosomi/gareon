/* 追従カメラ + PC向けマウスオービット/ズーム
   左ドラッグで船の周りを見回し(離すとゆっくり正面へ復帰)、ホイールでズーム */
import { G, ship } from "./context";
import { clamp, lerp } from "./util";

const camState = { x: 0, y: 12, z: -28 };
export const orbit = {
  yaw: 0, // 追加の方位オフセット(ドラッグ中のみ保持)
  pitch: 0, // 上下の見回し
  zoom: 1, // カメラ距離倍率
  dragging: false,
};

export function updateCamera(dt: number) {
  // ドラッグしていない間はゆっくり正面へ戻る
  if (!orbit.dragging) {
    orbit.yaw = lerp(orbit.yaw, 0, 1 - Math.exp(-dt * 1.2));
    orbit.pitch = lerp(orbit.pitch, 0, 1 - Math.exp(-dt * 1.2));
  }
  const back = ship.def.camBack * orbit.zoom,
    up = ship.def.camUp * orbit.zoom * (1 + orbit.pitch * 1.6);
  const ang = ship.heading + orbit.yaw;
  const tx = ship.x - Math.sin(ang) * back;
  const tz = ship.z - Math.cos(ang) * back;
  const ty = ship.y + up;
  const k = 1 - Math.exp(-dt * 2.2);
  camState.x = lerp(camState.x, tx, k);
  camState.y = lerp(camState.y, ty, k * 1.4);
  camState.z = lerp(camState.z, tz, k);
  G.camera.position.set(camState.x, camState.y, camState.z);
  // 砲撃・被弾のシェイク
  if (G.camShake > 0.001) {
    G.camera.position.x += (Math.random() - 0.5) * G.camShake;
    G.camera.position.y += (Math.random() - 0.5) * G.camShake * 0.7;
    G.camera.position.z += (Math.random() - 0.5) * G.camShake;
    G.camShake *= Math.exp(-dt * 5);
  }
  G.camera.lookAt(ship.x, ship.y + ship.def.lookUp, ship.z);
  // 船のヒールにつられてカメラもわずかに傾く(乗っている感覚)
  G.camera.rotateZ(-ship.roll * 0.25);
  // 速度が乗ると画角が広がり疾走感が出る
  const targetFov = clamp(60 + ship.speed * 1.4, 60, 72);
  G.camera.fov = lerp(G.camera.fov, targetFov, 1 - Math.exp(-dt * 1.5));
  G.camera.updateProjectionMatrix();
}

/* マウスでの見回し・ズームをcanvasに取り付ける */
export function attachCameraControls(el: HTMLElement) {
  let lastX = 0,
    lastY = 0;
  el.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    orbit.dragging = true;
    lastX = e.clientX;
    lastY = e.clientY;
    el.setPointerCapture(e.pointerId);
  });
  el.addEventListener("pointermove", (e) => {
    if (!orbit.dragging) return;
    orbit.yaw -= (e.clientX - lastX) * 0.006;
    orbit.pitch = clamp(orbit.pitch + (e.clientY - lastY) * 0.004, -0.5, 1.2);
    lastX = e.clientX;
    lastY = e.clientY;
  });
  const release = () => (orbit.dragging = false);
  el.addEventListener("pointerup", release);
  el.addEventListener("pointercancel", release);
  el.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      orbit.zoom = clamp(orbit.zoom * (1 + Math.sign(e.deltaY) * 0.08), 0.55, 2.2);
    },
    { passive: false }
  );
}
