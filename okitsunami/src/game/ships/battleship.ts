/* 戦艦(弩級戦艦スタイル・主砲塔は独立射撃)
   砲塔のワールド照準方位 = ship.heading + turret.rotation.y(後部砲塔は baseRot=π) */
import * as THREE from "three";
import { G } from "../context";
import { enableShadows } from "./helpers";
import { makePlankTexture, makeSteelTexture, makeWindowStrip } from "./textures";

export function buildBattleship() {
  const boat = new THREE.Group();
  G.boat = boat;
  G.squareSails.length = 0;
  G.yardFore = G.yardMain = G.spanker = G.jibGroup = null;

  const steelTex = makeSteelTexture(false);
  steelTex.repeat.set(2.4, 1);
  const hullMat = new THREE.MeshStandardMaterial({ map: steelTex, color: 0x9aa0a6, roughness: 0.62, metalness: 0.3 });
  const greyMat = new THREE.MeshStandardMaterial({ color: 0x767c82, roughness: 0.65, metalness: 0.3 });
  const darkGrey = new THREE.MeshStandardMaterial({ color: 0x4a5056, roughness: 0.6, metalness: 0.4 });
  const blackMat = new THREE.MeshStandardMaterial({ color: 0x16181c, roughness: 0.5, metalness: 0.5 });
  const redMat = new THREE.MeshStandardMaterial({ color: 0x7e2a20, roughness: 0.8 });
  // 木甲板(戦艦の甲板は木張り)
  const deckTex = makePlankTexture(true);
  deckTex.repeat.set(0.6, 0.6);
  const deckMat = new THREE.MeshStandardMaterial({ map: deckTex, color: 0xb8a98c, roughness: 0.92 });

  const box = (w: number, h: number, d: number, x: number, y: number, z: number, mat?: THREE.Material) => {
    const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat || greyMat);
    m.position.set(x, y, z);
    boat.add(m);
    return m;
  };
  const cyl = (r1: number, r2: number, h: number, x: number, y: number, z: number, rx?: number, rz?: number, mat?: THREE.Material) => {
    const m = new THREE.Mesh(new THREE.CylinderGeometry(r1, r2, h, 8), mat || darkGrey);
    m.position.set(x, y, z);
    if (rx) m.rotation.x = rx;
    if (rz) m.rotation.z = rz;
    boat.add(m);
    return m;
  };

  /* --- 船体 --- */
  const hs = new THREE.Shape();
  hs.moveTo(0, -13.0);
  hs.quadraticCurveTo(1.9, -9.5, 2.5, -3.5);
  hs.lineTo(2.5, 8.5);
  hs.quadraticCurveTo(2.45, 11.6, 1.5, 12.6);
  hs.lineTo(-1.5, 12.6);
  hs.quadraticCurveTo(-2.45, 11.6, -2.5, 8.5);
  hs.lineTo(-2.5, -3.5);
  hs.quadraticCurveTo(-1.9, -9.5, 0, -13.0);
  const hullGeo = new THREE.ExtrudeGeometry(hs, { depth: 3.2, bevelEnabled: true, bevelThickness: 0.8, bevelSize: 0.45, bevelSegments: 2 });
  hullGeo.rotateX(Math.PI / 2);
  const hull = new THREE.Mesh(hullGeo, hullMat);
  hull.position.y = 2.4;
  boat.add(hull);

  // 喫水線の赤帯
  const wlGeo = new THREE.ExtrudeGeometry(hs, { depth: 0.5, bevelEnabled: false });
  wlGeo.rotateX(Math.PI / 2);
  const wl = new THREE.Mesh(wlGeo, redMat);
  wl.scale.set(1.06, 1, 1.02);
  wl.position.y = 0.35;
  boat.add(wl);

  // 舷窓列(両舷の細長い帯)
  const phTex = makeSteelTexture(true);
  phTex.repeat.set(1.6, 1);
  const phMat = new THREE.MeshStandardMaterial({ map: phTex, color: 0x9aa0a6, roughness: 0.62 });
  for (const side of [-1, 1]) {
    const ph = new THREE.Mesh(new THREE.PlaneGeometry(17, 1.5), phMat);
    ph.position.set(side * 2.53, 1.9, 1.8);
    ph.rotation.y = (side * Math.PI) / 2;
    boat.add(ph);
  }

  // 木甲板
  const deckGeo = new THREE.ExtrudeGeometry(hs, { depth: 0.12, bevelEnabled: false });
  deckGeo.rotateX(Math.PI / 2);
  const deck = new THREE.Mesh(deckGeo, deckMat);
  deck.scale.set(0.93, 1, 0.96);
  deck.position.y = 2.55;
  boat.add(deck);

  // 艦首:波切り・防波板・錨
  const stem = box(0.3, 2.8, 1.6, 0, 1.7, -12.6);
  stem.rotation.x = 0.35;
  const bw = box(3.2, 0.45, 0.14, 0, 2.9, -9.2); // 防波板(ハの字)
  bw.rotation.x = -0.4;
  for (const side of [-1, 1]) {
    const a = new THREE.Mesh(new THREE.BoxGeometry(0.45, 0.85, 0.14), blackMat);
    a.position.set(side * 1.45, 2.1, -11.2);
    a.rotation.z = side * 0.12;
    boat.add(a);
    // 錨鎖(甲板の上を走る)
    const chainPts: number[] = [];
    for (let i = 0; i < 6; i++)
      chainPts.push(side * (1.0 - i * 0.12), 2.66, -10.6 + i * 0.55, side * (1.0 - (i + 1) * 0.12), 2.66, -10.6 + (i + 1) * 0.55);
    const cg = new THREE.BufferGeometry();
    cg.setAttribute("position", new THREE.BufferAttribute(new Float32Array(chainPts), 3));
    boat.add(new THREE.LineSegments(cg, new THREE.LineBasicMaterial({ color: 0x202428 })));
  }

  /* --- 艦橋(段々の塔+ウイング+窓) --- */
  box(4.2, 1.5, 6.0, 0, 3.4, -1.0);
  box(3.4, 1.3, 4.0, 0, 4.8, -1.4);
  box(2.6, 1.2, 2.6, 0, 6.0, -1.8);
  const winMat = new THREE.MeshStandardMaterial({
    map: makeWindowStrip(8),
    emissive: 0xffb45e,
    emissiveMap: makeWindowStrip(8),
    emissiveIntensity: 0.25,
    roughness: 0.7,
  });
  G.boatLampMats.push(winMat);
  const bridge = new THREE.Mesh(new THREE.BoxGeometry(2.8, 0.9, 2.2), winMat);
  bridge.position.set(0, 7.1, -2.0);
  boat.add(bridge);
  box(3.2, 0.12, 2.6, 0, 7.65, -2.0, darkGrey);
  box(5.2, 0.5, 1.2, 0, 6.4, -2.4); // ウイング
  for (const side of [-1, 1]) {
    // ウイング支柱と信号灯
    cyl(0.04, 0.04, 1.1, side * 2.3, 5.8, -2.4);
    cyl(0.05, 0.05, 0.35, side * 2.45, 6.85, -2.4, 0, 0, blackMat);
  }
  // 羅針艦橋の探照灯
  const slMat = new THREE.MeshStandardMaterial({ color: 0xfff4d8, emissive: 0xffe9b0, emissiveIntensity: 0.25 });
  G.boatLampMats.push(slMat);
  for (const side of [-1, 1]) {
    const sl = new THREE.Mesh(new THREE.CylinderGeometry(0.24, 0.24, 0.36, 10), slMat);
    sl.rotation.z = Math.PI / 2;
    sl.position.set(side * 1.0, 8.0, -1.0);
    boat.add(sl);
  }

  /* --- 三脚檣・見張所・レーダー・無線檣 --- */
  cyl(0.1, 0.16, 6.5, 0, 10.4, -1.6);
  cyl(0.06, 0.09, 6.0, 0.85, 9.9, -1.0, 0, 0.2);
  cyl(0.06, 0.09, 6.0, -0.85, 9.9, -1.0, 0, -0.2);
  const top = new THREE.Mesh(new THREE.CylinderGeometry(0.55, 0.45, 0.7, 8), greyMat); // 見張所
  top.position.set(0, 11.6, -1.6);
  boat.add(top);
  cyl(0.16, 0.16, 2.6, 0, 8.2, -1.8, 0, Math.PI / 2); // 測距儀
  // 横桁と信号索
  cyl(0.04, 0.04, 3.6, 0, 12.4, -1.6, 0, Math.PI / 2);
  const sigPts: number[] = [];
  for (const sx of [-1.7, -0.9, 0.9, 1.7]) sigPts.push(sx, 12.4, -1.6, sx * 0.4, 8.6, 0.6);
  const sigGeo = new THREE.BufferGeometry();
  sigGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(sigPts), 3));
  boat.add(new THREE.LineSegments(sigGeo, new THREE.LineBasicMaterial({ color: 0x2a2e33 })));
  // レーダー格子
  const radarPts: number[] = [];
  for (let i = 0; i <= 4; i++) {
    radarPts.push(-0.8 + i * 0.4, 13.0, -1.6, -0.8 + i * 0.4, 13.6, -1.6);
    radarPts.push(-0.8, 13.0 + i * 0.15, -1.6, 0.8, 13.0 + i * 0.15, -1.6);
  }
  const radarGeo = new THREE.BufferGeometry();
  radarGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(radarPts), 3));
  boat.add(new THREE.LineSegments(radarGeo, new THREE.LineBasicMaterial({ color: 0x30343a })));
  // 後檣(無線アンテナ線が前檣へ渡る)
  cyl(0.07, 0.11, 5.5, 0, 7.0, 6.8, 0, 0);
  const wirePts = [0, 9.6, 6.8, 0, 12.8, -1.6, 0.3, 9.4, 6.8, 0.2, 12.6, -1.6];
  const wireGeo = new THREE.BufferGeometry();
  wireGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(wirePts), 3));
  boat.add(new THREE.LineSegments(wireGeo, new THREE.LineBasicMaterial({ color: 0x25292e })));

  /* --- 煙突(後傾・黒帯・蒸気管) --- */
  const funnel = new THREE.Mesh(new THREE.CylinderGeometry(0.85, 1.1, 3.4, 14), greyMat);
  funnel.scale.x = 0.72;
  funnel.position.set(0, 7.3, 1.4);
  funnel.rotation.x = -0.12;
  boat.add(funnel);
  const fcap = new THREE.Mesh(new THREE.CylinderGeometry(0.88, 0.88, 0.55, 14), blackMat);
  fcap.scale.x = 0.72;
  fcap.position.set(0, 8.95, 1.62);
  fcap.rotation.x = -0.12;
  boat.add(fcap);
  cyl(0.07, 0.07, 3.2, 0.64, 7.2, 2.1, -0.12, 0, blackMat);
  cyl(0.05, 0.05, 2.6, -0.58, 7.0, 2.0, -0.12, 0, blackMat);

  /* --- 主砲塔(連装×2:それぞれ独立射撃。userData.turretsに保持) --- */
  const turrets: THREE.Group[] = [];
  function makeTurret(z: number, aft: boolean) {
    const tg = new THREE.Group();
    const barbette = new THREE.Mesh(new THREE.CylinderGeometry(1.7, 1.8, 0.7, 14), greyMat);
    barbette.position.y = -0.1;
    tg.add(barbette);
    const housing = new THREE.Mesh(new THREE.BoxGeometry(2.5, 1.05, 3.0), greyMat);
    housing.position.set(0, 0.85, 0.25);
    tg.add(housing);
    const face = new THREE.Mesh(new THREE.BoxGeometry(2.5, 1.05, 0.6), darkGrey);
    face.position.set(0, 0.85, -1.3);
    face.rotation.x = 0.18;
    tg.add(face);
    const roofRf = new THREE.Mesh(new THREE.CylinderGeometry(0.09, 0.09, 2.9, 6), darkGrey); // 測距儀の耳
    roofRf.rotation.z = Math.PI / 2;
    roofRf.position.set(0, 1.48, 0.6);
    tg.add(roofRf);
    for (const bx of [-0.62, 0.62]) {
      const blast = new THREE.Mesh(new THREE.BoxGeometry(0.42, 0.42, 0.4), blackMat); // 防水布
      blast.position.set(bx, 0.92, -1.45);
      tg.add(blast);
      const barrel = new THREE.Mesh(new THREE.CylinderGeometry(0.1, 0.14, 4.4, 8), blackMat);
      barrel.rotation.x = Math.PI / 2 - 0.06;
      barrel.position.set(bx, 1.0, -3.4);
      tg.add(barrel);
    }
    tg.position.set(0, 3.1, z);
    if (aft) tg.rotation.y = Math.PI;
    tg.userData.baseRot = aft ? Math.PI : 0;
    tg.userData.z = z;
    boat.add(tg);
    turrets.push(tg);
  }
  makeTurret(-7.2, false);
  makeTurret(8.2, true);
  boat.userData.turrets = turrets;

  /* --- 副砲・高角砲(バスタブ式) --- */
  for (const [x, z] of [[-2.0, 2.8], [2.0, 2.8], [-2.0, 5.4], [2.0, 5.4]] as const) {
    const tub = new THREE.Mesh(new THREE.CylinderGeometry(0.45, 0.45, 0.4, 10), greyMat);
    tub.position.set(x, 3.0, z);
    boat.add(tub);
    const g2 = new THREE.Group();
    const mount = new THREE.Mesh(new THREE.CylinderGeometry(0.2, 0.26, 0.5, 8), darkGrey);
    g2.add(mount);
    const tube = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.06, 1.7, 6), blackMat);
    tube.rotation.x = Math.PI / 2 - 0.35;
    tube.rotation.y = x < 0 ? -1.2 : 1.2;
    tube.position.y = 0.45;
    g2.add(tube);
    g2.position.set(x, 3.25, z);
    boat.add(g2);
  }

  /* --- 救命艇×4とダビット --- */
  const lbMat = new THREE.MeshStandardMaterial({ color: 0xb8b4a6, roughness: 0.8 });
  for (const side of [-1, 1])
    for (const lz of [3.4, 5.6]) {
      const lbBody = new THREE.Mesh(new THREE.CylinderGeometry(0.3, 0.3, 2.2, 8), lbMat);
      lbBody.rotation.x = Math.PI / 2;
      lbBody.scale.y = 0.6;
      lbBody.position.set(side * 2.05, 4.5, lz);
      boat.add(lbBody);
      const cover = new THREE.Mesh(new THREE.CylinderGeometry(0.26, 0.26, 2.1, 8), darkGrey);
      cover.rotation.x = Math.PI / 2;
      cover.scale.y = 0.3;
      cover.position.set(side * 2.05, 4.68, lz);
      boat.add(cover);
      for (const dz of [-0.85, 0.85]) {
        cyl(0.05, 0.05, 1.5, side * 2.4, 4.6, lz + dz, 0, side * 0.5);
      }
    }
  // 艦尾クレーン
  cyl(0.09, 0.12, 2.6, 0, 4.6, 10.4);
  cyl(0.05, 0.07, 2.6, 0.8, 5.4, 10.0, 0, 0.9);

  /* --- 甲板の手すり(一周・二段) --- */
  const railPts: number[] = [];
  const outline = hs.getPoints(30);
  for (let i = 0; i < outline.length; i++) {
    const a = outline[i],
      b = outline[(i + 1) % outline.length];
    railPts.push(a.x * 0.93, 3.55, a.y * 0.96, b.x * 0.93, 3.55, b.y * 0.96);
    railPts.push(a.x * 0.93, 3.15, a.y * 0.96, b.x * 0.93, 3.15, b.y * 0.96);
    railPts.push(a.x * 0.93, 2.7, a.y * 0.96, a.x * 0.93, 3.55, a.y * 0.96);
  }
  const railGeo = new THREE.BufferGeometry();
  railGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(railPts), 3));
  boat.add(new THREE.LineSegments(railGeo, new THREE.LineBasicMaterial({ color: 0x3a4046 })));

  /* --- 甲板装備:キャプスタン・ボラード・通風筒 --- */
  cyl(0.3, 0.38, 0.5, 0, 2.9, -9.8, 0, 0, darkGrey);
  for (const [x, z] of [[-1.8, -8], [1.8, -8], [-1.3, 11.6], [1.3, 11.6]] as const) cyl(0.12, 0.12, 0.5, x, 2.9, z, 0, 0, blackMat);
  for (const [x, z] of [[-1.2, 0.4], [1.2, 0.4]] as const) {
    // キノコ型通風筒
    cyl(0.14, 0.14, 0.8, x, 3.0, z);
    const cap = new THREE.Mesh(new THREE.SphereGeometry(0.24, 8, 6, 0, Math.PI * 2, 0, Math.PI / 2), greyMat);
    cap.position.set(x, 3.42, z);
    boat.add(cap);
  }

  /* --- 航海灯・艦首旗竿・軍艦旗 --- */
  for (const [x, col] of [[-2.3, 0xff3b30], [2.3, 0x35d655]] as const) {
    const nm = new THREE.MeshStandardMaterial({ color: col, emissive: col, emissiveIntensity: 0.25 });
    G.boatLampMats.push(nm);
    const nl = new THREE.Mesh(new THREE.SphereGeometry(0.12, 6, 5), nm);
    nl.position.set(x, 4.2, -1.0);
    boat.add(nl);
  }
  cyl(0.03, 0.04, 1.6, 0, 3.6, -12.5); // 艦首旗竿
  const fcv = document.createElement("canvas");
  fcv.width = 128;
  fcv.height = 80;
  const fg = fcv.getContext("2d")!;
  fg.fillStyle = "#f2f0e8";
  fg.fillRect(0, 0, 128, 80);
  fg.fillStyle = "#b8312a";
  fg.fillRect(0, 30, 128, 20);
  fg.fillStyle = "#1a3a6e";
  fg.beginPath();
  fg.arc(34, 40, 16, 0, Math.PI * 2);
  fg.fill();
  const flagTex = new THREE.CanvasTexture(fcv);
  flagTex.colorSpace = THREE.SRGBColorSpace;
  const flag = new THREE.Mesh(new THREE.PlaneGeometry(1.7, 1.0), new THREE.MeshBasicMaterial({ map: flagTex, side: THREE.DoubleSide }));
  flag.position.set(0.85, 6.2, 12.4);
  flag.name = "flag";
  boat.add(flag);
  cyl(0.04, 0.05, 3.4, 0, 4.7, 12.4);

  G.lanternLight = new THREE.PointLight(0xffd9a0, 0, 24, 2);
  G.lanternLight.position.set(0, 7.8, -1.8);
  boat.add(G.lanternLight);

  enableShadows(boat);
  G.scene.add(boat);
}
