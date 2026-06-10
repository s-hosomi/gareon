/* 船の物理:帆走/機関・4点浮力・ヒール・損傷/浸水/沈没
   ※座標系の地雷:heading増加=画面左回り。舵入力は符号反転済み。
     右舷ベクトル = (-cos h, sin h)、左舷 = (cos h, -sin h)。 */
import { G, ship } from "../context";
import { DEG, clamp, lerp, wrapPi } from "../util";
import { wind } from "../wind";
import { seaHeight } from "../waves";
import { emitSpray } from "../fx/spray";
import { emitSmoke } from "../fx/smoke";

/* 帆走極性:風との角度→推進効率(0..1)
   横帆のガレオンは風上に弱く、追い風で本領を発揮する */
export function sailEfficiency(twa: number) {
  // twa: 真風角 0=真向かい風
  const a = Math.abs(twa);
  if (a < 38 * DEG) return 0; // 横帆のノーゴーゾーンは広い
  if (a < 100 * DEG) return Math.sin(((a - 38 * DEG) / (62 * DEG)) * (Math.PI / 2));
  if (a < 165 * DEG) return 1.0; // クォーター〜追風が最速
  return lerp(1.0, 0.85, (a - 165 * DEG) / (15 * DEG));
}

export function pointOfSailName(twa: number): [string, boolean] {
  const a = Math.abs(twa) / DEG;
  if (a < 38) return ["風位 — 帆が失速!", true];
  if (a < 70) return ["クローズホールド", false];
  if (a < 110) return ["アビーム(横風)", false];
  if (a < 155) return ["リーチング", false];
  return ["ランニング(追風)", false];
}

export function updateShip(dt: number, t: number) {
  const def = ship.def;
  // --- 風と船の関係 ---
  const windFrom = wind.dir + Math.PI; // 風が「来る」方位
  let twa = ship.heading - windFrom; // 真風角
  twa = wrapPi(twa);

  let eff = 0,
    thrust: number;
  if (def.sail) {
    // 帆のトリム:最適は |twa|/2 を引き込み量に
    const optimalTrim = clamp(1 - Math.abs(twa) / Math.PI, 0.05, 0.98);
    if (ship.autoTrim) {
      ship.trim = lerp(ship.trim, optimalTrim, 1 - Math.exp(-dt * 2.0));
    }
    // トリム品質(最適から外れると推力低下)
    const trimQuality = clamp(1 - Math.abs(ship.trim - optimalTrim) * 2.2, 0.08, 1);
    eff = sailEfficiency(twa);
    thrust = eff * trimQuality * wind.speed * wind.speed * (def.thrustK ?? 0);
  } else {
    // 機関駆動:レバーがスロットル。最高速で抵抗と釣り合う出力
    const v = def.maxSpd;
    thrust = ship.trim * (v * v * 0.052 + v * 0.05) * (1 - ship.damage * 0.35);
  }
  const drag = ship.speed * ship.speed * (0.052 + ship.water * 0.05 + ship.damage * 0.03) + ship.speed * 0.05;
  ship.speed += (thrust - drag) * dt * def.massK; // 重い船は加減速が鈍い
  ship.speed = Math.max(0, ship.speed);

  // --- 操舵(船種で舵の重さが違う。速度がないと舵は効かない) ---
  // ※この座標系では heading増加=画面左回りなので、舵入力は符号を反転して画面と一致させる
  const turnRate = -ship.rudder * (0.1 + ship.speed * 0.07) * def.turnK;
  ship.heading += turnRate * dt;
  // 舵の抵抗
  ship.speed -= Math.abs(ship.rudder) * ship.speed * 0.12 * dt;

  // --- 移動(+ 波による表面流) ---
  const driftX = Math.sin(wind.dir) * wind.speed * 0.012;
  const driftZ = Math.cos(wind.dir) * wind.speed * 0.012;
  ship.x += (Math.sin(ship.heading) * ship.speed + driftX) * dt;
  ship.z += (Math.cos(ship.heading) * ship.speed + driftZ) * dt;

  // --- 浮力:船体4点サンプリングで姿勢を波に合わせる ---
  const s = Math.sin(ship.heading),
    c = Math.cos(ship.heading);
  const L = def.L,
    W = def.W; // 船種ごとの全長・全幅
  const hBow = seaHeight(ship.x + s * L, ship.z + c * L, t);
  const hStern = seaHeight(ship.x - s * L, ship.z - c * L, t);
  const hPort = seaHeight(ship.x - c * W, ship.z + s * W, t);
  const hStar = seaHeight(ship.x + c * W, ship.z - s * W, t);
  const targetY = (hBow + hStern + hPort + hStar) / 4;
  const targetPitch = Math.atan2(hBow - hStern, 2 * L); // 船首が波に沿って上下
  const waveRoll = Math.atan2(hPort - hStar, 2 * W);

  // ヒール:帆船は風の横圧(風速2乗)、機関船は旋回時のバンク
  let targetHeel: number;
  if (def.sail) {
    const lateral = Math.sin(twa) * eff * ship.trim;
    const heelMag = wind.speed * 1.1 + wind.speed * wind.speed * 0.07;
    targetHeel = clamp(lateral * heelMag * def.heelK, -30, 30) * DEG;
  } else {
    targetHeel = clamp(ship.rudder * ship.speed * 0.45 * def.bankK, -10, 10) * DEG;
  }
  ship.heel = lerp(ship.heel, targetHeel, 1 - Math.exp(-dt * 0.8));

  // --- 船首の波しぶき:船首が波に突っ込んだ量で発生 ---
  const bowY = ship.y + Math.sin(ship.pitch) * L + def.freeboard; // 船首乾舷の高さ
  const immersion = hBow - bowY;
  if (immersion > 0.15 && ship.speed > 1.2) {
    const power = clamp(immersion * 1.5, 0, 1.8) * clamp(ship.speed * 0.25, 0.3, 1.5);
    emitSpray(ship.x + s * (L + 1.5), hBow + 0.3, ship.z + c * (L + 1.5), Math.ceil((power * 26 * dt * 60) / 16), power, s, c);
  }

  // --- 煙突の煙(機関船) ---
  if (def.funnel && ship.trim > 0.12) {
    ship.funnelT = (ship.funnelT || 0) - dt;
    if (ship.funnelT <= 0) {
      ship.funnelT = 0.13 / (0.3 + ship.trim);
      const f = def.funnel;
      emitSmoke(
        ship.x - s * f.z + -c * f.x,
        ship.y + f.y,
        ship.z - c * f.z + s * f.x,
        1,
        -s * ship.speed * 0.4,
        2.6 + ship.trim * 1.5,
        -c * ship.speed * 0.4,
        0.7
      );
    }
  }

  // --- 損傷と浸水 ---
  const overHeel = Math.max(0, Math.abs(ship.heel) / DEG - 20); // 20°超は危険
  if (overHeel > 0) ship.damage = Math.min(1, ship.damage + overHeel * 0.004 * dt);
  if (immersion > 0.9) {
    // 青波を被ると浸水
    ship.water = Math.min(1, ship.water + (immersion - 0.9) * 0.05 * dt * (1 + ship.speed * 0.2) * def.ingress);
  }
  if (wind.speed > 13)
    // 嵐のしぶきでもじわじわ
    ship.water = Math.min(1, ship.water + (wind.speed - 13) * 0.0007 * dt * def.ingress);
  ship.water = Math.min(1, ship.water + ship.damage * 0.0025 * dt); // 損傷箇所から漏る
  if (ship.pumping) ship.water = Math.max(0, ship.water - 0.05 * dt);
  if (wind.speed < 8 && ship.water < 0.2)
    // 凪なら船員が修理
    ship.damage = Math.max(0, ship.damage - 0.005 * dt);
  if (ship.water >= 1) G.onSink();

  // 重量感:応答をゆっくりに(浸水すると船体が沈み込む)
  ship.y = lerp(ship.y, targetY - ship.water * 1.0, 1 - Math.exp(-dt * 2.6));
  ship.pitch = lerp(ship.pitch, targetPitch, 1 - Math.exp(-dt * 1.7));
  ship.roll = lerp(ship.roll, waveRoll + ship.heel, 1 - Math.exp(-dt * 1.5));

  if (def.sail && G.yardFore && G.yardMain && G.spanker && G.jibGroup) {
    // --- ヤード(帆桁)の向き:風に合わせてブレース ---
    const sailSide = twa >= 0 ? 1 : -1;
    const maxYard = lerp(52 * DEG, 8 * DEG, ship.trim); // 横帆の回転限界
    const desiredYard = sailSide * Math.min(Math.abs(twa) * 0.5, maxYard);
    ship.boomAngle = lerp(ship.boomAngle, desiredYard, 1 - Math.exp(-dt * 1.6));

    // 失速時は帆がはためく
    const luff = eff < 0.05 ? Math.sin(t * 16) * 0.05 + Math.sin(t * 29) * 0.03 : 0;
    G.yardFore.rotation.y = ship.boomAngle + luff;
    G.yardMain.rotation.y = ship.boomAngle * 0.92 + luff * 0.8;
    G.jibGroup.rotation.y = clamp(ship.boomAngle * 0.7, -0.45, 0.45) + luff * 1.6;
    const spankerMax = lerp(72 * DEG, 6 * DEG, ship.trim);
    G.spanker.rotation.y = sailSide * Math.min(Math.abs(twa) * 0.8, spankerMax) + luff * 1.2;

    // 帆の膨らみ:推力がないとしぼみ、失速時は波打つ
    const fill = clamp(0.3 + eff * 0.85, 0.25, 1.15);
    for (let i = 0; i < G.squareSails.length; i++) {
      const flutter = eff < 0.05 ? Math.sin(t * 21 + i * 2.4) * 0.12 : 0;
      const sl = G.squareSails[i];
      sl.scale.z = lerp(sl.scale.z, fill + flutter, 1 - Math.exp(-dt * 3.0));
    }
  }

  // --- 戦艦:主砲塔が敵を追って旋回 ---
  const enemy = G.enemy;
  if (G.boat.userData.turrets && enemy) {
    const tb = Math.atan2(enemy.x - ship.x, enemy.z - ship.z);
    const local = wrapPi(tb - ship.heading);
    for (const tg of G.boat.userData.turrets) {
      const want =
        enemy.dist < 320 && enemy.state === "fight"
          ? tg.userData.baseRot + clamp(wrapPi(local - tg.userData.baseRot), -1.45, 1.45)
          : tg.userData.baseRot;
      tg.rotation.y = lerp(tg.rotation.y, want, 1 - Math.exp(-dt * 2.2));
    }
  }

  // 旗は風下へなびく
  const flag = G.boat.getObjectByName("flag");
  if (flag) {
    flag.rotation.y = wind.dir - ship.heading + Math.PI / 2 + Math.sin(t * 9) * 0.16;
  }

  // --- モデルへ反映 ---
  G.boat.position.set(ship.x, ship.y, ship.z);
  G.boat.rotation.set(0, 0, 0);
  G.boat.rotateY(ship.heading + Math.PI); // モデルは-Z向きに作ったので反転
  G.boat.rotateX(ship.pitch);
  G.boat.rotateZ(ship.roll);

  return twa;
}
