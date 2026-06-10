/* 漁船(和船スタイル・ディテール版) */
import * as THREE from "three";
import { G } from "../context";
import { enableShadows } from "./helpers";
import { makeBoatName, makeFrpTexture, makeNetTexture, makeTairyoBata, makeWindowStrip } from "./textures";

export function buildFishing() {
  const boat = new THREE.Group();
  G.boat = boat;
  G.squareSails.length = 0;
  G.yardFore = G.yardMain = G.spanker = G.jibGroup = null;

  const frpTex = makeFrpTexture();
  frpTex.repeat.set(2, 1);
  const whiteMat = new THREE.MeshStandardMaterial({ map: frpTex, color: 0xf4f2ea, roughness: 0.5 });
  const cabinMat = new THREE.MeshStandardMaterial({ color: 0xefede4, roughness: 0.5 });
  const blueMat = new THREE.MeshStandardMaterial({ color: 0x1f4f8a, roughness: 0.6 });
  const redMat = new THREE.MeshStandardMaterial({ color: 0xb8362a, roughness: 0.65 });
  const woodMat = new THREE.MeshStandardMaterial({ color: 0x9a7a52, roughness: 0.9 });
  const darkMat = new THREE.MeshStandardMaterial({ color: 0x2a2d31, roughness: 0.6 });
  const cyl = (r1: number, r2: number, h: number, x: number, y: number, z: number, rx?: number, rz?: number, mat?: THREE.Material) => {
    const m = new THREE.Mesh(new THREE.CylinderGeometry(r1, r2, h, 8), mat || darkMat);
    m.position.set(x, y, z);
    if (rx) m.rotation.x = rx;
    if (rz) m.rotation.z = rz;
    boat.add(m);
    return m;
  };

  /* --- 船体 --- */
  const hs = new THREE.Shape();
  hs.moveTo(0, -6.4);
  hs.quadraticCurveTo(1.75, -3.6, 1.8, 0);
  hs.quadraticCurveTo(1.8, 3.2, 1.5, 5.2);
  hs.lineTo(-1.5, 5.2);
  hs.quadraticCurveTo(-1.8, 3.2, -1.8, 0);
  hs.quadraticCurveTo(-1.75, -3.6, 0, -6.4);
  const hullGeo = new THREE.ExtrudeGeometry(hs, { depth: 1.7, bevelEnabled: true, bevelThickness: 0.55, bevelSize: 0.4, bevelSegments: 3 });
  hullGeo.rotateX(Math.PI / 2);
  const hull = new THREE.Mesh(hullGeo, whiteMat);
  hull.position.y = 1.5;
  boat.add(hull);

  // 青帯・赤い喫水線
  const bandGeo = new THREE.ExtrudeGeometry(hs, { depth: 0.34, bevelEnabled: false });
  bandGeo.rotateX(Math.PI / 2);
  const band = new THREE.Mesh(bandGeo, blueMat);
  band.scale.set(1.012, 1, 1.012);
  band.position.y = 1.35;
  boat.add(band);
  const wl = new THREE.Mesh(bandGeo, redMat);
  wl.scale.set(1.015, 0.8, 1.015);
  wl.position.y = 0.55;
  boat.add(wl);

  // 船名「第八沖津丸」(両舷の船首)
  const nameTex = makeBoatName("第八沖津丸");
  for (const side of [-1, 1]) {
    const nm = new THREE.Mesh(
      new THREE.PlaneGeometry(2.6, 0.65),
      new THREE.MeshBasicMaterial({ map: nameTex, transparent: true, side: THREE.DoubleSide })
    );
    nm.position.set(side * 1.55, 1.9, -3.6);
    nm.rotation.y = (side * Math.PI) / 2 + (side < 0 ? Math.PI : 0);
    boat.add(nm);
  }

  // 甲板
  const deckGeo = new THREE.ExtrudeGeometry(hs, { depth: 0.1, bevelEnabled: false });
  deckGeo.rotateX(Math.PI / 2);
  const deck = new THREE.Mesh(deckGeo, woodMat);
  deck.scale.set(0.9, 1, 0.93);
  deck.position.y = 1.62;
  boat.add(deck);

  // 反り上がる船首・錨ローラー・小錨
  const bow = new THREE.Mesh(new THREE.BoxGeometry(0.55, 1.0, 2.2), cabinMat);
  bow.position.set(0, 2.0, -6.0);
  bow.rotation.x = 0.42;
  boat.add(bow);
  cyl(0.08, 0.08, 0.4, 0, 2.5, -6.7, 0, Math.PI / 2, darkMat); // ローラー
  const anc = new THREE.Mesh(new THREE.BoxGeometry(0.3, 0.5, 0.08), darkMat);
  anc.position.set(0.35, 2.2, -6.5);
  anc.rotation.z = 0.3;
  boat.add(anc);

  // ブルワークのガンネル(チューブ一周)+ 船首手すり
  const gunwalePath: THREE.Vector3[] = [];
  hs.getPoints(24).forEach((p) => gunwalePath.push(new THREE.Vector3(p.x * 0.97, 2.05, p.y * 0.97)));
  const gwCurve = new THREE.CatmullRomCurve3(gunwalePath, true);
  boat.add(new THREE.Mesh(new THREE.TubeGeometry(gwCurve, 48, 0.07, 5, true), woodMat));
  const bowRailPts: number[] = [];
  for (const side of [-1, 1]) {
    bowRailPts.push(side * 1.1, 2.75, -4.6, side * 0.35, 2.95, -6.1);
    bowRailPts.push(side * 1.1, 2.05, -4.6, side * 1.1, 2.75, -4.6);
    bowRailPts.push(side * 0.35, 2.3, -6.1, side * 0.35, 2.95, -6.1);
  }
  bowRailPts.push(-0.35, 2.95, -6.1, 0.35, 2.95, -6.1);
  const brGeo = new THREE.BufferGeometry();
  brGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(bowRailPts), 3));
  boat.add(new THREE.LineSegments(brGeo, new THREE.LineBasicMaterial({ color: 0x55585c })));

  /* --- 操舵室 --- */
  const cabin = new THREE.Mesh(new THREE.BoxGeometry(2.4, 1.5, 2.4), cabinMat);
  cabin.position.set(0, 2.6, 2.6);
  boat.add(cabin);
  const winMat = new THREE.MeshStandardMaterial({
    map: makeWindowStrip(4, "#2c3238"),
    emissive: 0xffc56e,
    emissiveMap: makeWindowStrip(4, "#2c3238"),
    emissiveIntensity: 0.25,
    roughness: 0.6,
  });
  G.boatLampMats.push(winMat);
  const winF = new THREE.Mesh(new THREE.PlaneGeometry(2.1, 0.55), winMat);
  winF.position.set(0, 2.95, 1.38);
  winF.rotation.y = Math.PI;
  boat.add(winF);
  for (const sx of [-1, 1]) {
    const winS = new THREE.Mesh(new THREE.PlaneGeometry(1.8, 0.5), winMat);
    winS.position.set(sx * 1.21, 2.95, 2.6);
    winS.rotation.y = (sx * Math.PI) / 2;
    boat.add(winS);
  }
  // 登録番号(キャビン側面)
  const regTex = makeBoatName("OK2-3358");
  for (const sx of [-1, 1]) {
    const rg = new THREE.Mesh(
      new THREE.PlaneGeometry(1.3, 0.33),
      new THREE.MeshBasicMaterial({ map: regTex, transparent: true, side: THREE.DoubleSide })
    );
    rg.position.set(sx * 1.22, 2.3, 2.6);
    rg.rotation.y = (sx * Math.PI) / 2 + (sx < 0 ? Math.PI : 0);
    boat.add(rg);
  }
  // 引き戸・救命浮環
  const door = new THREE.Mesh(new THREE.PlaneGeometry(0.6, 1.1), new THREE.MeshStandardMaterial({ color: 0x9aa2a8, roughness: 0.6 }));
  door.position.set(0.4, 2.5, 3.81);
  boat.add(door);
  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.26, 0.07, 6, 14), new THREE.MeshStandardMaterial({ color: 0xe8e4da, roughness: 0.6 }));
  ring.position.set(-1.22, 2.7, 2.0);
  ring.rotation.y = Math.PI / 2;
  boat.add(ring);
  const ringStripe = new THREE.Mesh(new THREE.TorusGeometry(0.26, 0.075, 6, 14, Math.PI / 2), redMat);
  ringStripe.position.copy(ring.position);
  ringStripe.rotation.copy(ring.rotation);
  boat.add(ringStripe);
  // 屋根:手すり・レーダー・GPSドーム・アンテナ・拡声器・回転灯
  const roof = new THREE.Mesh(new THREE.BoxGeometry(2.6, 0.12, 2.6), blueMat);
  roof.position.set(0, 3.42, 2.6);
  boat.add(roof);
  const roofRailPts: number[] = [];
  for (const [x1, z1, x2, z2] of [[-1.2, 1.4, 1.2, 1.4], [1.2, 1.4, 1.2, 3.8], [1.2, 3.8, -1.2, 3.8], [-1.2, 3.8, -1.2, 1.4]] as const) {
    roofRailPts.push(x1, 3.75, z1, x2, 3.75, z2);
    roofRailPts.push(x1, 3.48, z1, x1, 3.75, z1);
  }
  const rrGeo = new THREE.BufferGeometry();
  rrGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(roofRailPts), 3));
  boat.add(new THREE.LineSegments(rrGeo, new THREE.LineBasicMaterial({ color: 0x55585c })));
  const dome = new THREE.Mesh(new THREE.SphereGeometry(0.26, 10, 8, 0, Math.PI * 2, 0, Math.PI / 2), cabinMat);
  dome.position.set(-0.6, 3.5, 2.3);
  boat.add(dome);
  const gps = new THREE.Mesh(new THREE.SphereGeometry(0.12, 8, 6), cabinMat);
  gps.position.set(0.1, 3.62, 2.1);
  boat.add(gps);
  cyl(0.018, 0.018, 1.7, 0.7, 4.3, 2.2, 0, 0.12);
  cyl(0.018, 0.018, 1.4, 0.98, 4.1, 2.9, 0, -0.1);
  cyl(0.018, 0.018, 1.2, -0.9, 4.0, 3.1, 0, 0.18);
  const horn = new THREE.Mesh(new THREE.ConeGeometry(0.12, 0.4, 8), darkMat); // 拡声器
  horn.rotation.x = -Math.PI / 2 + 0.3;
  horn.position.set(-0.5, 3.6, 1.6);
  boat.add(horn);
  const beaconMat = new THREE.MeshStandardMaterial({ color: 0xff8a2a, emissive: 0xff6a1a, emissiveIntensity: 0.3 });
  G.boatLampMats.push(beaconMat);
  const beacon = new THREE.Mesh(new THREE.CylinderGeometry(0.07, 0.09, 0.16, 8), beaconMat);
  beacon.position.set(0.55, 3.56, 2.6);
  boat.add(beacon);
  cyl(0.09, 0.11, 0.9, 0.85, 3.9, 3.4, 0, 0, darkMat);
  cyl(0.11, 0.11, 0.14, 0.85, 4.36, 3.4, 0, 0, redMat);

  /* --- マスト・ブーム・ステー・大漁旗 --- */
  cyl(0.06, 0.09, 4.2, 0, 3.6, 0.6, 0, 0, woodMat);
  cyl(0.04, 0.05, 2.6, 0, 4.6, -0.4, Math.PI / 2 - 0.5, 0, woodMat);
  const stayPts = [
    0, 5.6, 0.6, 0, 2.2, -5.6, // 前ステー
    0, 5.6, 0.6, 1.0, 2.1, 3.6, // 後ステー左右
    0, 5.6, 0.6, -1.0, 2.1, 3.6,
    0, 5.0, -0.95, 0, 3.6, 0.6, // ブームのトッピングリフト
  ];
  const stGeo = new THREE.BufferGeometry();
  stGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(stayPts), 3));
  boat.add(new THREE.LineSegments(stGeo, new THREE.LineBasicMaterial({ color: 0x3a3026 })));
  const flag = new THREE.Mesh(new THREE.PlaneGeometry(2.0, 1.25), new THREE.MeshBasicMaterial({ map: makeTairyoBata(), side: THREE.DoubleSide }));
  flag.position.set(1.0, 5.4, 0.6);
  flag.name = "flag";
  boat.add(flag);

  /* --- 集魚灯バー(マスト+キャビン屋根前) --- */
  const fishLampMat = new THREE.MeshStandardMaterial({ color: 0xfff6d8, emissive: 0xfff0b8, emissiveIntensity: 0.3 });
  G.boatLampMats.push(fishLampMat);
  cyl(0.04, 0.04, 3.2, 0, 3.3, 0.0, 0, Math.PI / 2, darkMat);
  for (let i = 0; i < 5; i++) {
    const lamp = new THREE.Mesh(new THREE.SphereGeometry(0.11, 8, 6), fishLampMat);
    lamp.position.set(-1.3 + i * 0.65, 3.16, 0.0);
    boat.add(lamp);
  }
  for (const sx of [-0.8, 0.8]) {
    // 屋根前の作業灯
    const wlamp = new THREE.Mesh(new THREE.BoxGeometry(0.18, 0.12, 0.12), fishLampMat);
    wlamp.position.set(sx, 3.55, 1.5);
    boat.add(wlamp);
  }

  /* --- 甲板の漁具 --- */
  const netTex = makeNetTexture();
  netTex.repeat.set(3, 1);
  const drum = new THREE.Mesh(new THREE.CylinderGeometry(0.45, 0.45, 1.6, 10), new THREE.MeshStandardMaterial({ map: netTex, roughness: 0.95 }));
  drum.rotation.z = Math.PI / 2;
  drum.position.set(0, 2.2, 4.4);
  boat.add(drum);
  cyl(0.05, 0.05, 0.7, -0.85, 1.95, 4.4, 0, 0, darkMat);
  cyl(0.05, 0.05, 0.7, 0.85, 1.95, 4.4, 0, 0, darkMat);
  const buoyMat = new THREE.MeshStandardMaterial({ color: 0xe87a2a, roughness: 0.6 });
  for (const [bx, bz] of [[-1.1, 1.2], [-0.9, 1.7], [-1.2, 0.6]] as const) {
    const b = new THREE.Mesh(new THREE.SphereGeometry(0.22, 8, 6), buoyMat);
    b.position.set(bx, 1.9, bz);
    boat.add(b);
  }
  for (let i = 0; i < 5; i++) {
    // 魚箱
    const fb = new THREE.Mesh(new THREE.BoxGeometry(0.6, 0.22, 0.4), new THREE.MeshStandardMaterial({ color: 0xdfe4e6, roughness: 0.7 }));
    fb.position.set(1.05, 1.78 + (i % 3) * 0.24, 0.6 + Math.floor(i / 3) * 0.5);
    fb.rotation.y = (Math.random() - 0.5) * 0.2;
    boat.add(fb);
  }
  // 青いカゴの山・クーラーボックス
  const basketMat = new THREE.MeshStandardMaterial({ color: 0x2a6fc2, roughness: 0.8 });
  for (let i = 0; i < 3; i++) {
    const bk = new THREE.Mesh(new THREE.BoxGeometry(0.5, 0.18, 0.36), basketMat);
    bk.position.set(-1.0, 1.78 + i * 0.2, -1.4);
    bk.rotation.y = (Math.random() - 0.5) * 0.25;
    boat.add(bk);
  }
  const cooler = new THREE.Mesh(new THREE.BoxGeometry(0.7, 0.45, 0.45), new THREE.MeshStandardMaterial({ color: 0x3a8fd0, roughness: 0.55 }));
  cooler.position.set(0.95, 1.95, -2.0);
  boat.add(cooler);
  const coolerLid = new THREE.Mesh(new THREE.BoxGeometry(0.74, 0.08, 0.49), new THREE.MeshStandardMaterial({ color: 0xeceae0, roughness: 0.55 }));
  coolerLid.position.set(0.95, 2.2, -2.0);
  boat.add(coolerLid);
  // ロープコイル×2・ハッチ縁材
  for (const [rx, rz] of [[0.2, 5.0], [-0.5, -2.6]] as const) {
    const coil = new THREE.Mesh(new THREE.TorusGeometry(0.22, 0.07, 6, 12), new THREE.MeshStandardMaterial({ color: 0x8a7a58, roughness: 1 }));
    coil.rotation.x = Math.PI / 2;
    coil.position.set(rx, 1.74, rz);
    boat.add(coil);
  }
  const hatch = new THREE.Mesh(new THREE.BoxGeometry(1.1, 0.16, 1.3), woodMat);
  hatch.position.set(0, 1.74, -0.6);
  boat.add(hatch);
  // タイヤフェンダー(吊りロープ付き)
  for (const side of [-1, 1])
    for (const fz of [-1.2, 1.6]) {
      const tire = new THREE.Mesh(new THREE.TorusGeometry(0.26, 0.09, 6, 12), darkMat);
      tire.position.set(side * 1.85, 1.55, fz);
      tire.rotation.y = Math.PI / 2;
      boat.add(tire);
      cyl(0.016, 0.016, 0.55, side * 1.86, 1.95, fz, 0, 0, darkMat);
    }
  cyl(0.16, 0.16, 0.5, 0, 1.95, -1.6, 0, Math.PI / 2, darkMat); // ウインチ

  /* --- 船首の小型砲 --- */
  cyl(0.14, 0.18, 0.5, 0, 2.0, -4.6, 0, 0, darkMat);
  const gTube = new THREE.Mesh(new THREE.CylinderGeometry(0.045, 0.06, 1.3, 6), darkMat);
  gTube.rotation.x = Math.PI / 2 - 0.1;
  gTube.position.set(0, 2.35, -5.2);
  boat.add(gTube);
  const shield = new THREE.Mesh(new THREE.BoxGeometry(0.7, 0.45, 0.08), darkMat);
  shield.position.set(0, 2.4, -4.85);
  boat.add(shield);

  /* --- 航海灯 --- */
  for (const [x, col] of [[-1.3, 0xff3b30], [1.3, 0x35d655]] as const) {
    const nm = new THREE.MeshStandardMaterial({ color: col, emissive: col, emissiveIntensity: 0.25 });
    G.boatLampMats.push(nm);
    const nl = new THREE.Mesh(new THREE.SphereGeometry(0.09, 6, 5), nm);
    nl.position.set(x, 2.5, 1.5);
    boat.add(nl);
  }

  G.lanternLight = new THREE.PointLight(0xfff0b8, 0, 20, 2);
  G.lanternLight.position.set(0, 3.4, 0.2);
  boat.add(G.lanternLight);

  enableShadows(boat);
  G.scene.add(boat);
}
