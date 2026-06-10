/* 生き物:海鳥・イルカ・水平線の船影 */
import * as THREE from "three";
import { G, ship } from "./context";
import { lerp, sstep } from "./util";
import { seaHeight } from "./waves";
import { world } from "./world";

export function buildWildlife() {
  const wl: NonNullable<typeof G.wildlife> = {
    birds: [], dolphins: [], dolphinActive: false, dolphinT: 40, dolphinLife: 0, dolphinSide: 1, ships: [],
  };
  G.wildlife = wl;

  // --- 海鳥 ---
  const birdMat = new THREE.MeshBasicMaterial({ color: 0xdfe6ec });
  for (let i = 0; i < 5; i++) {
    const b = new THREE.Group();
    const body = new THREE.Mesh(new THREE.ConeGeometry(0.09, 0.55, 5), birdMat);
    body.rotation.x = -Math.PI / 2;
    b.add(body);
    const wingGeo = new THREE.PlaneGeometry(1.05, 0.32);
    wingGeo.rotateX(-Math.PI / 2);
    const wgL = wingGeo.clone(); wgL.translate(-0.55, 0, 0);
    const wgR = wingGeo.clone(); wgR.translate(0.55, 0, 0);
    const wL = new THREE.Mesh(wgL, new THREE.MeshBasicMaterial({ color: 0xdfe6ec, side: THREE.DoubleSide }));
    const wR = new THREE.Mesh(wgR, wL.material);
    b.add(wL); b.add(wR);
    b.userData = {
      wL, wR,
      ang: Math.random() * Math.PI * 2,
      spd: 0.45 + Math.random() * 0.35,
      r: 11 + Math.random() * 13,
      hgt: 13 + Math.random() * 11,
      ph: Math.random() * 10,
      ox: (Math.random() - 0.5) * 30,
      oz: (Math.random() - 0.5) * 30,
    };
    G.scene.add(b);
    wl.birds.push(b);
  }

  // --- イルカの群れ(待機:呼ばれたら船と並走) ---
  const dolMat = new THREE.MeshStandardMaterial({ color: 0x5d6873, roughness: 0.5 });
  for (let i = 0; i < 4; i++) {
    const d = new THREE.Group();
    const body = new THREE.Mesh(new THREE.CylinderGeometry(0.07, 0.24, 1.3, 8), dolMat);
    body.rotation.x = Math.PI / 2;
    d.add(body);
    const nose = new THREE.Mesh(new THREE.ConeGeometry(0.23, 0.55, 8), dolMat);
    nose.rotation.x = -Math.PI / 2;
    nose.position.z = -0.9;
    d.add(nose);
    const fin = new THREE.Mesh(new THREE.ConeGeometry(0.09, 0.34, 5), dolMat);
    fin.position.set(0, 0.27, -0.1);
    fin.rotation.x = 0.5;
    d.add(fin);
    const fluke = new THREE.Mesh(new THREE.BoxGeometry(0.5, 0.04, 0.2), dolMat);
    fluke.position.z = 0.72;
    d.add(fluke);
    d.visible = false;
    d.userData = { lateral: 4.5 + i * 1.15, ahead: 3 - i * 2.3, ph: i * 1.45 };
    G.scene.add(d);
    wl.dolphins.push(d);
  }

  // --- 水平線の船影 ---
  for (let i = 0; i < 2; i++) {
    const g = new THREE.Group();
    const silMat = new THREE.MeshBasicMaterial({ color: 0x2a3340 });
    const sailMatD = new THREE.MeshBasicMaterial({ color: 0x49545f, side: THREE.DoubleSide });
    const hull = new THREE.Mesh(new THREE.BoxGeometry(2.2, 2.0, 14), silMat);
    hull.position.y = 1.0;
    g.add(hull);
    for (const mz of [-4, 0, 4]) {
      const mast = new THREE.Mesh(new THREE.BoxGeometry(0.2, 11, 0.2), silMat);
      mast.position.set(0, 7, mz);
      g.add(mast);
      const sail = new THREE.Mesh(new THREE.PlaneGeometry(4.4, 6.5), sailMatD);
      sail.position.set(0, 7.5, mz);
      g.add(sail);
    }
    const lamp = new THREE.Mesh(new THREE.SphereGeometry(0.35, 6, 5), new THREE.MeshBasicMaterial({ color: 0xffb45e }));
    lamp.position.set(0, 3.4, 6.8);
    g.add(lamp);
    g.userData = { heading: Math.random() * Math.PI * 2, lamp };
    g.position.set((Math.random() - 0.5) * 600, 0, (Math.random() - 0.5) * 600);
    G.scene.add(g);
    wl.ships.push(g);
  }
}

function respawnDistantShip(g: THREE.Group) {
  const bearing = ship.heading + (Math.random() - 0.5) * 2.4;
  const dist = 340 + Math.random() * 80;
  g.position.x = ship.x + Math.sin(bearing) * dist;
  g.position.z = ship.z + Math.cos(bearing) * dist;
  g.userData.heading = Math.random() * Math.PI * 2;
}

export function updateWildlife(dt: number, t: number) {
  const wl = G.wildlife;
  if (!wl) return;
  const storm = world.storminess;

  // --- 海鳥:晴れた日は船の周りを旋回、嵐が来ると去る ---
  const birdsOut = storm < 0.55 && world.night < 0.6;
  for (const b of wl.birds) {
    const u = b.userData;
    u.ang += u.spd * dt;
    const cx = ship.x + u.ox,
      cz = ship.z + u.oz;
    const tx = cx + Math.cos(u.ang) * u.r;
    const tz = cz + Math.sin(u.ang) * u.r;
    const targetH = birdsOut ? u.hgt + Math.sin(t * 0.7 + u.ph) * 2 : 90; // 嵐は空高く去る
    b.position.set(tx, lerp(b.position.y || targetH, targetH, 1 - Math.exp(-dt * 0.6)), tz);
    b.rotation.y = -u.ang + Math.PI;
    b.visible = b.position.y < 70;
    // 羽ばたき(滑空を挟む)
    const glide = sstep(0.25, 0.75, Math.sin(t * 0.45 + u.ph) * 0.5 + 0.5);
    const flap = Math.sin(t * 7.5 + u.ph) * (0.18 + 0.42 * glide);
    u.wL.rotation.z = flap;
    u.wR.rotation.z = -flap;
  }

  // --- イルカ:穏やかな昼に時々現れて並走ジャンプ ---
  if (!wl.dolphinActive) {
    wl.dolphinT -= dt;
    if (wl.dolphinT <= 0 && storm < 0.35 && world.night < 0.5 && ship.speed > 1.5) {
      wl.dolphinActive = true;
      wl.dolphinLife = 26;
      wl.dolphinSide = Math.random() < 0.5 ? 1 : -1;
      for (const d of wl.dolphins) d.visible = true;
    }
  } else {
    wl.dolphinLife -= dt;
    const fadeOut = Math.max(0, Math.min(1, wl.dolphinLife / 2.5)); // 最後は潜って去る
    const s = Math.sin(ship.heading),
      c = Math.cos(ship.heading);
    for (const d of wl.dolphins) {
      const u = d.userData;
      const lat = u.lateral * wl.dolphinSide;
      const px = ship.x + s * u.ahead + -c * lat;
      const pz = ship.z + c * u.ahead + s * lat;
      const arc = Math.sin(t * 2.3 + u.ph);
      const py = seaHeight(px, pz, t) * 0.4 + arc * 1.15 - 0.5 - (1 - fadeOut) * 2.5;
      d.position.set(px, py, pz);
      d.rotation.set(0, 0, 0);
      d.rotateY(ship.heading + Math.PI);
      d.rotateX(Math.cos(t * 2.3 + u.ph) * 0.55); // 弧に沿って体を傾ける
    }
    if (wl.dolphinLife <= 0) {
      wl.dolphinActive = false;
      wl.dolphinT = 55 + Math.random() * 70;
      for (const d of wl.dolphins) d.visible = false;
    }
  }

  // --- 水平線の船影:ゆっくり航行し、遠ざかったら別の方角に現れる ---
  for (const g of wl.ships) {
    const u = g.userData;
    g.position.x += Math.sin(u.heading) * 1.8 * dt;
    g.position.z += Math.cos(u.heading) * 1.8 * dt;
    g.position.y = seaHeight(g.position.x, g.position.z, t) * 0.5;
    g.rotation.y = u.heading + Math.PI;
    const d = Math.hypot(g.position.x - ship.x, g.position.z - ship.z);
    if (d > 500 || d < 130) respawnDistantShip(g);
    u.lamp.visible = world.night > 0.4; // 夜は舷灯
  }
}
