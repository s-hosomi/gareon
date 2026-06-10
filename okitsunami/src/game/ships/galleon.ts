/* ガレオン船(板張り・ラットライン・船尾ギャラリー等のディテール版)
   ※全船共通の規約:ローカル -Z が船首。ワールド配置は rotateY(heading + π) */
import * as THREE from "three";
import { G } from "../context";
import { enableShadows, lineCyl, makeSquareSail } from "./helpers";
import { makeFlagTexture, makeGratingTexture, makeNamePlate, makePlankTexture, makeSailTexture } from "./textures";

export function buildGalleon() {
  const boat = new THREE.Group();
  G.boat = boat;
  G.squareSails.length = 0;

  const plankTex = makePlankTexture();
  plankTex.repeat.set(0.16, 0.45);
  const hullMat = new THREE.MeshStandardMaterial({ map: plankTex, color: 0x8a6a4a, roughness: 0.82 });
  const darkMat = new THREE.MeshStandardMaterial({ color: 0x231408, roughness: 0.85 });
  const deckTex = makePlankTexture(true);
  deckTex.repeat.set(0.5, 0.5);
  const deckMat = new THREE.MeshStandardMaterial({ map: deckTex, color: 0xb59470, roughness: 0.9 });
  const goldMat = new THREE.MeshStandardMaterial({ color: 0xc9a14e, roughness: 0.35, metalness: 0.55 });
  const mastMat = new THREE.MeshStandardMaterial({ color: 0x4f3319, roughness: 0.8 });
  const ropeMat = new THREE.MeshStandardMaterial({ color: 0x2a1d10, roughness: 1.0 });
  const ironMat = new THREE.MeshStandardMaterial({ color: 0x1d1d22, roughness: 0.5, metalness: 0.6 });
  const sailMat = new THREE.MeshStandardMaterial({ map: makeSailTexture(), color: 0xf2e8d0, roughness: 0.95, side: THREE.DoubleSide });

  /* --- 船体:ガレオン型 --- */
  const hullShape = new THREE.Shape();
  hullShape.moveTo(0, -8.2);
  hullShape.quadraticCurveTo(2.4, -4.5, 2.35, 0);
  hullShape.quadraticCurveTo(2.3, 4.0, 1.7, 6.6);
  hullShape.lineTo(-1.7, 6.6);
  hullShape.quadraticCurveTo(-2.3, 4.0, -2.35, 0);
  hullShape.quadraticCurveTo(-2.4, -4.5, 0.0, -8.2);
  const hullGeo = new THREE.ExtrudeGeometry(hullShape, { depth: 3.0, bevelEnabled: true, bevelThickness: 0.9, bevelSize: 0.55, bevelSegments: 3 });
  hullGeo.rotateX(Math.PI / 2);
  const hull = new THREE.Mesh(hullGeo, hullMat);
  hull.position.y = 2.2;
  boat.add(hull);

  // 甲板(板張り)
  const deckGeo = new THREE.ExtrudeGeometry(hullShape, { depth: 0.12, bevelEnabled: false });
  deckGeo.rotateX(Math.PI / 2);
  const deck = new THREE.Mesh(deckGeo, deckMat);
  deck.scale.set(0.9, 1, 0.94);
  deck.position.y = 2.26;
  boat.add(deck);

  // ブルワーク(舷側の壁)とウェール(横通し板)・金帯
  const bulwark = new THREE.Mesh(new THREE.TorusGeometry(1, 0.09, 6, 48), darkMat);
  bulwark.rotation.x = Math.PI / 2;
  bulwark.scale.set(2.25, 7.5, 1);
  bulwark.position.set(0, 2.6, -0.8);
  boat.add(bulwark);
  const strakes: Array<[number, number, THREE.Material]> = [
    [1.95, 0.07, darkMat], [1.55, 0.05, goldMat], [1.05, 0.07, darkMat], [0.45, 0.07, darkMat],
  ];
  for (const [y, r, mt] of strakes) {
    const stripe = new THREE.Mesh(new THREE.TorusGeometry(1, r, 5, 48), mt);
    stripe.rotation.x = Math.PI / 2;
    stripe.scale.set(2.92, 7.7, 1);
    stripe.position.set(0, y, -0.8);
    boat.add(stripe);
  }

  /* --- 船首楼と船尾楼 --- */
  const fc = new THREE.Mesh(new THREE.BoxGeometry(3.4, 1.0, 3.0), hullMat);
  fc.position.set(0, 2.7, -6.0);
  boat.add(fc);
  const fcDeck = new THREE.Mesh(new THREE.BoxGeometry(3.5, 0.12, 3.1), deckMat);
  fcDeck.position.set(0, 3.26, -6.0);
  boat.add(fcDeck);

  const qd = new THREE.Mesh(new THREE.BoxGeometry(4.2, 1.3, 4.2), hullMat);
  qd.position.set(0, 2.85, 4.8);
  boat.add(qd);
  const qdDeck = new THREE.Mesh(new THREE.BoxGeometry(4.3, 0.12, 4.3), deckMat);
  qdDeck.position.set(0, 3.56, 4.8);
  boat.add(qdDeck);
  const poop = new THREE.Mesh(new THREE.BoxGeometry(3.6, 1.0, 2.4), hullMat);
  poop.position.set(0, 4.0, 5.9);
  boat.add(poop);
  const poopDeck = new THREE.Mesh(new THREE.BoxGeometry(3.7, 0.1, 2.5), deckMat);
  poopDeck.position.set(0, 4.55, 5.9);
  boat.add(poopDeck);

  // 手すり(船首楼の後縁・船尾楼の前縁)
  for (const [ry, rz, rw] of [[3.85, -4.55, 3.4], [4.15, 2.72, 4.2]] as const) {
    const rail = new THREE.Mesh(new THREE.BoxGeometry(rw, 0.06, 0.09), mastMat);
    rail.position.set(0, ry, rz);
    boat.add(rail);
    for (let i = 0; i < 5; i++) {
      const px = -rw / 2 + 0.2 + (i * (rw - 0.4)) / 4;
      boat.add(lineCyl(px, ry - 0.55, rz, px, ry, rz, 0.025, mastMat));
    }
  }

  /* --- 船尾ギャラリー(二段の窓・金装飾・船名板) --- */
  const gallery = new THREE.Mesh(new THREE.BoxGeometry(3.5, 2.6, 0.5), darkMat);
  gallery.position.set(0, 3.1, 6.95);
  boat.add(gallery);
  for (const gy of [4.45, 3.05, 1.85]) {
    const trim = new THREE.Mesh(new THREE.BoxGeometry(3.7, 0.13, 0.6), goldMat);
    trim.position.set(0, gy, 6.95);
    boat.add(trim);
  }
  const winMat = new THREE.MeshBasicMaterial({ color: 0xffc46a });
  for (const wx of [-1.3, -0.65, 0, 0.65, 1.3]) {
    // 上段5窓
    const win = new THREE.Mesh(new THREE.PlaneGeometry(0.42, 0.55), winMat);
    win.position.set(wx, 3.75, 7.22);
    boat.add(win);
  }
  for (const wx of [-0.95, 0, 0.95]) {
    // 下段3窓
    const win = new THREE.Mesh(new THREE.PlaneGeometry(0.55, 0.62), winMat);
    win.position.set(wx, 2.45, 7.22);
    boat.add(win);
  }
  // 金の彫刻飾り
  for (const wx of [-1.6, -0.8, 0, 0.8, 1.6]) {
    const orn = new THREE.Mesh(new THREE.SphereGeometry(0.075, 6, 5), goldMat);
    orn.position.set(wx, 4.45, 7.24);
    boat.add(orn);
  }
  // 船名板
  const plate = new THREE.Mesh(new THREE.PlaneGeometry(2.1, 0.42), new THREE.MeshBasicMaterial({ map: makeNamePlate() }));
  plate.position.set(0, 1.5, 7.28);
  boat.add(plate);
  // 船尾灯(夜に灯る)
  for (const lx of [-1.25, 1.25]) {
    boat.add(lineCyl(lx, 4.6, 6.9, lx, 5.2, 6.9, 0.04, ironMat));
    const lampMat = new THREE.MeshStandardMaterial({ color: 0xffd27a, emissive: 0xff9a33, emissiveIntensity: 0.25 });
    G.boatLampMats.push(lampMat);
    const lamp = new THREE.Mesh(new THREE.SphereGeometry(0.2, 8, 6), lampMat);
    lamp.position.set(lx, 5.35, 6.9);
    boat.add(lamp);
  }
  G.lanternLight = new THREE.PointLight(0xffa54a, 0, 26, 2);
  G.lanternLight.position.set(0, 5.4, 6.4);
  boat.add(G.lanternLight);

  /* --- 船首:バウスプリット・船首飾り・ヘッドレール --- */
  boat.add(lineCyl(0, 2.9, -7.3, 0, 4.5, -12.6, 0.1, mastMat));
  boat.add(lineCyl(0, 4.5, -12.6, 0, 0.6, -8.0, 0.03, ropeMat)); // ボブステー
  for (const gz of [-7.8, -8.6]) {
    // ガモニング(縛り)
    const wrap = new THREE.Mesh(new THREE.TorusGeometry(0.16, 0.035, 5, 10), ropeMat);
    wrap.position.set(0, 2.9 + (gz + 7.3) * -0.3, gz);
    wrap.rotation.y = Math.PI / 2;
    boat.add(wrap);
  }
  // 金の船首像(前へ突き出す)
  const fig = new THREE.Mesh(new THREE.ConeGeometry(0.22, 1.1, 7), goldMat);
  fig.rotation.x = -Math.PI / 2;
  fig.position.set(0, 2.55, -8.6);
  boat.add(fig);
  const figHead = new THREE.Mesh(new THREE.SphereGeometry(0.2, 8, 6), goldMat);
  figHead.position.set(0, 2.75, -9.1);
  boat.add(figHead);
  // ヘッドレール
  for (const side of [-1, 1]) {
    boat.add(lineCyl(side * 0.25, 2.6, -8.9, side * 1.4, 3.2, -6.6, 0.04, mastMat));
  }

  /* --- マスト3本(下檣+トップマストの二段継ぎ) --- */
  const masts = [
    { z: -4.6, base: 2.2, lower: 7.5, rLow: 0.17, top: 5.6, topAt: 6.6, topY: 0 }, // フォア
    { z: -0.2, base: 2.2, lower: 9.0, rLow: 0.19, top: 6.4, topAt: 8.0, topY: 0 }, // メイン
    { z: 3.8, base: 3.62, lower: 6.2, rLow: 0.14, top: 4.4, topAt: 5.3, topY: 0 }, // ミズン
  ];
  for (const m of masts) {
    const lowerM = new THREE.Mesh(new THREE.CylinderGeometry(m.rLow * 0.8, m.rLow, m.lower, 8), mastMat);
    lowerM.position.set(0, m.base + m.lower / 2, m.z);
    boat.add(lowerM);
    const topM = new THREE.Mesh(new THREE.CylinderGeometry(0.07, 0.1, m.top, 7), mastMat);
    topM.position.set(0.09, m.base + m.topAt + m.top / 2, m.z); // 継ぎ目を少しずらす
    boat.add(topM);
    m.topY = m.base + m.topAt + m.top; // マスト頂
    const cap = new THREE.Mesh(new THREE.BoxGeometry(0.34, 0.22, 0.26), darkMat);
    cap.position.set(0.05, m.base + m.topAt + 0.4, m.z);
    boat.add(cap);
    const ball = new THREE.Mesh(new THREE.SphereGeometry(0.13, 7, 5), goldMat);
    ball.position.set(0.09, m.topY, m.z);
    boat.add(ball);
    // トップ(見張り用の踊り場)
    const platform = new THREE.Mesh(new THREE.CylinderGeometry(0.56, 0.42, 0.12, 9), darkMat);
    platform.position.set(0, m.base + m.topAt - 0.2, m.z);
    boat.add(platform);
  }
  // 見張り台(メイントップマスト上部)
  const nest = new THREE.Mesh(
    new THREE.CylinderGeometry(0.55, 0.4, 0.55, 10, 1, true),
    new THREE.MeshStandardMaterial({ color: 0x4f3319, roughness: 0.85, side: THREE.DoubleSide })
  );
  nest.position.set(0.09, 13.4, -0.2);
  boat.add(nest);
  const nestFloor = new THREE.Mesh(new THREE.CylinderGeometry(0.4, 0.4, 0.06, 10), deckMat);
  nestFloor.position.set(0.09, 13.15, -0.2);
  boat.add(nestFloor);

  /* --- 横帆(ヤードごと回転+リフト・ブレースのロープ) --- */
  function addSquareRig(zMast: number, defs: Array<{ w: number; h: number; yTop: number; bulge: number; brace?: boolean }>) {
    const g = new THREE.Group();
    g.position.set(0, 0, zMast);
    for (const d of defs) {
      const yard = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.06, d.w + 0.5, 6), mastMat);
      yard.rotation.z = Math.PI / 2;
      yard.position.y = d.yTop;
      g.add(yard);
      const sail = makeSquareSail(d.w, d.h, d.bulge);
      sail.position.set(0, d.yTop - d.h / 2 - 0.1, -0.14);
      G.squareSails.push(sail);
      g.add(sail);
      // リフト(ヤード端からマスト上方へ)
      g.add(lineCyl(-d.w / 2, d.yTop, 0, 0, d.yTop + 2.0, 0, 0.016, ropeMat));
      g.add(lineCyl(d.w / 2, d.yTop, 0, 0, d.yTop + 2.0, 0, 0.016, ropeMat));
      // ブレース(ヤード端から後下方へ)
      if (d.brace) {
        g.add(lineCyl(-d.w / 2, d.yTop, 0, -1.4, 3.0, 3.2, 0.016, ropeMat));
        g.add(lineCyl(d.w / 2, d.yTop, 0, 1.4, 3.0, 3.2, 0.016, ropeMat));
      }
    }
    boat.add(g);
    return g;
  }
  G.yardFore = addSquareRig(-4.6, [
    { w: 5.4, h: 3.4, yTop: 8.3, bulge: 0.85, brace: true },
    { w: 4.0, h: 2.6, yTop: 12.1, bulge: 0.6 },
  ]);
  G.yardMain = addSquareRig(-0.2, [
    { w: 6.4, h: 4.0, yTop: 9.3, bulge: 1.0, brace: true },
    { w: 4.6, h: 2.8, yTop: 14.1, bulge: 0.65 },
  ]);

  /* --- スパンカー(ミズンの縦帆) --- */
  const spanker = new THREE.Group();
  G.spanker = spanker;
  spanker.position.set(0, 0, 3.8);
  const spGeo = new THREE.BufferGeometry();
  spGeo.setAttribute(
    "position",
    new THREE.BufferAttribute(new Float32Array([0, 10.6, 0.25, 0, 4.3, 0.25, 0, 4.3, 4.5, 0, 9.4, 3.3]), 3)
  );
  spGeo.setIndex([0, 1, 2, 0, 2, 3]);
  spGeo.computeVertexNormals();
  spanker.add(new THREE.Mesh(spGeo, sailMat));
  spanker.add(lineCyl(0, 10.7, 0.2, 0, 9.5, 3.4, 0.05, mastMat)); // ガフ
  spanker.add(lineCyl(0, 4.2, 0.2, 0, 4.2, 4.7, 0.06, mastMat)); // ブーム
  boat.add(spanker);

  /* --- ジブ(船首の三角帆×2) --- */
  const jibGroup = new THREE.Group();
  G.jibGroup = jibGroup;
  jibGroup.position.set(0, 0, -7.5);
  const jibDefs = [
    [0, 13.0, 2.9, 0, 4.3, -4.9, 0, 3.0, 0.3],
    [0, 11.0, 2.9, 0, 3.8, -2.6, 0, 2.9, 0.5],
  ];
  for (const v of jibDefs) {
    const jg = new THREE.BufferGeometry();
    jg.setAttribute("position", new THREE.BufferAttribute(new Float32Array(v), 3));
    jg.setIndex([0, 1, 2]);
    jg.computeVertexNormals();
    jibGroup.add(new THREE.Mesh(jg, sailMat));
  }
  boat.add(jibGroup);

  /* --- 索具:チャネル(支持棚)+シュラウド+ラットライン(縄ばしご) --- */
  const linePts: number[] = []; // 細いロープは1つのLineSegmentsにまとめて軽量化
  for (const m of masts) {
    // チャネル(シュラウドを留める舷側の棚)
    for (const side of [-1, 1]) {
      const ch = new THREE.Mesh(new THREE.BoxGeometry(0.5, 0.07, 1.6), darkMat);
      ch.position.set(side * 2.5, 2.3, m.z);
      boat.add(ch);
    }
    const topY = m.base + m.topAt - 0.3;
    for (const side of [-1, 1]) {
      const anchors: THREE.Vector3[] = [],
        tops: THREE.Vector3[] = [];
      for (const dz of [-0.65, 0, 0.65]) {
        anchors.push(new THREE.Vector3(side * 2.6, 2.34, m.z + dz));
        tops.push(new THREE.Vector3(side * 0.14, topY, m.z + dz * 0.12));
      }
      // シュラウド本体(細い円柱で立体感)
      for (let i = 0; i < 3; i++) {
        boat.add(lineCyl(anchors[i].x, anchors[i].y, anchors[i].z, tops[i].x, tops[i].y, tops[i].z, 0.022, ropeMat));
      }
      // ラットライン(横桟)はラインで
      for (let fr = 0.07; fr < 0.72; fr += 0.075) {
        for (let i = 0; i < 2; i++) {
          const a = anchors[i].clone().lerp(tops[i], fr);
          const b = anchors[i + 1].clone().lerp(tops[i + 1], fr);
          linePts.push(a.x, a.y, a.z, b.x, b.y, b.z);
        }
      }
    }
  }
  const ratGeo = new THREE.BufferGeometry();
  ratGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(linePts), 3));
  boat.add(new THREE.LineSegments(ratGeo, new THREE.LineBasicMaterial({ color: 0x1d1410 })));

  // ステー(マスト間・船首)
  boat.add(lineCyl(0, masts[0].topY, -4.6, 0, 4.5, -12.5, 0.03, ropeMat));
  boat.add(lineCyl(0, masts[1].topY, -0.2, 0, masts[0].topY - 0.6, -4.6, 0.03, ropeMat));
  boat.add(lineCyl(0, masts[2].topY, 3.8, 0, masts[1].topY - 2.0, -0.2, 0.03, ropeMat));

  /* --- 大砲(砲門の蓋板付き・片舷5門) --- */
  for (const side of [-1, 1]) {
    for (const cz of [-3.4, -1.7, 0, 1.7, 3.4]) {
      const hx = 2.55 - 0.012 * cz * cz;
      const port = new THREE.Mesh(new THREE.BoxGeometry(0.06, 0.62, 0.62), darkMat);
      port.position.set(side * (hx + 0.16), 1.45, cz);
      boat.add(port);
      const barrel = new THREE.Mesh(new THREE.CylinderGeometry(0.12, 0.16, 1.5, 7), ironMat);
      barrel.rotation.z = Math.PI / 2;
      barrel.position.set(side * hx, 1.45, cz);
      boat.add(barrel);
      const muzzle = new THREE.Mesh(new THREE.TorusGeometry(0.13, 0.03, 5, 8), ironMat);
      muzzle.rotation.y = Math.PI / 2;
      muzzle.position.set(side * (hx + 0.72), 1.45, cz);
      boat.add(muzzle);
    }
  }

  /* --- 甲板の小物:操舵輪・キャプスタン・ハッチ・樽・錨 --- */
  // 操舵輪(クォーターデッキ)
  const wheel = new THREE.Group();
  const rim = new THREE.Mesh(new THREE.TorusGeometry(0.48, 0.045, 6, 14), mastMat);
  wheel.add(rim);
  for (const a of [0, Math.PI / 3, (2 * Math.PI) / 3]) {
    const spoke = new THREE.Mesh(new THREE.CylinderGeometry(0.028, 0.028, 1.3, 5), mastMat);
    spoke.rotation.z = a;
    wheel.add(spoke);
  }
  const hub = new THREE.Mesh(new THREE.SphereGeometry(0.09, 7, 5), goldMat);
  wheel.add(hub);
  wheel.position.set(0, 4.3, 2.4);
  boat.add(wheel);
  const pedestal = new THREE.Mesh(new THREE.BoxGeometry(0.2, 0.7, 0.34), darkMat);
  pedestal.position.set(0, 3.95, 2.55);
  boat.add(pedestal);

  // キャプスタン(主甲板の巻き上げ機)
  const capstan = new THREE.Mesh(new THREE.CylinderGeometry(0.26, 0.4, 0.6, 9), mastMat);
  capstan.position.set(0, 2.62, 1.6);
  boat.add(capstan);
  for (const a of [0, Math.PI / 2]) {
    const bar = new THREE.Mesh(new THREE.CylinderGeometry(0.03, 0.03, 1.5, 5), mastMat);
    bar.rotation.z = Math.PI / 2;
    bar.rotation.y = a;
    bar.position.set(0, 2.88, 1.6);
    boat.add(bar);
  }

  // ハッチ(格子蓋)
  const hatchBase = new THREE.Mesh(new THREE.BoxGeometry(1.5, 0.18, 2.0), darkMat);
  hatchBase.position.set(0, 2.4, -2.4);
  boat.add(hatchBase);
  const grate = new THREE.Mesh(new THREE.PlaneGeometry(1.4, 1.9), new THREE.MeshStandardMaterial({ map: makeGratingTexture(), roughness: 0.9 }));
  grate.rotation.x = -Math.PI / 2;
  grate.position.set(0, 2.5, -2.4);
  boat.add(grate);

  // 樽
  for (const [bx, bz] of [[1.25, 0.5], [1.55, 1.25], [-1.35, -3.1]] as const) {
    const barrel = new THREE.Mesh(new THREE.CylinderGeometry(0.3, 0.25, 0.62, 9), mastMat);
    barrel.position.set(bx, 2.63, bz);
    boat.add(barrel);
    for (const ry of [0.18, -0.16]) {
      const ring = new THREE.Mesh(new THREE.TorusGeometry(0.295, 0.018, 4, 10), ironMat);
      ring.rotation.x = Math.PI / 2;
      ring.position.set(bx, 2.63 + ry, bz);
      boat.add(ring);
    }
  }

  // 錨(両舷の船首)
  for (const side of [-1, 1]) {
    const anc = new THREE.Group();
    anc.add(lineCyl(0, 0, 0, 0, -1.3, 0, 0.05, ironMat)); // シャンク
    const stock = new THREE.Mesh(new THREE.BoxGeometry(0.75, 0.07, 0.07), ironMat);
    stock.position.y = -0.1;
    anc.add(stock);
    anc.add(lineCyl(0, -1.3, 0, 0.42, -0.85, 0, 0.045, ironMat)); // 腕
    anc.add(lineCyl(0, -1.3, 0, -0.42, -0.85, 0, 0.045, ironMat));
    const fl1 = new THREE.Mesh(new THREE.ConeGeometry(0.12, 0.3, 4), ironMat);
    fl1.position.set(0.42, -0.78, 0);
    anc.add(fl1);
    const fl2 = fl1.clone();
    fl2.position.x = -0.42;
    anc.add(fl2);
    anc.position.set(side * 2.5, 2.1, -5.4);
    anc.rotation.z = side * 0.16;
    boat.add(anc);
  }

  /* --- 舵 --- */
  const rudder = new THREE.Mesh(new THREE.BoxGeometry(0.14, 1.8, 0.8), darkMat);
  rudder.position.set(0, 0.2, 7.0);
  boat.add(rudder);

  /* --- 骸骨旗(メインマスト頂) --- */
  boat.add(lineCyl(0.09, 16.6, -0.2, 0.09, 17.8, -0.2, 0.035, mastMat));
  const flagGeo = new THREE.PlaneGeometry(1.8, 1.1);
  flagGeo.translate(0.9, 0, 0);
  const flag = new THREE.Mesh(flagGeo, new THREE.MeshBasicMaterial({ map: makeFlagTexture(), side: THREE.DoubleSide }));
  flag.position.set(0.09, 17.3, -0.2);
  flag.name = "flag";
  boat.add(flag);

  enableShadows(boat);
  G.scene.add(boat);
}
