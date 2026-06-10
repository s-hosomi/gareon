/* 船の組み替え
   ※boatLampMatsは夜間点灯システムが毎フレーム参照するため、
     必ずクリアしてから各ビルダーが再登録する */
import { G, ship } from "../context";
import { SHIP_DEFS, type ShipType } from "./defs";
import { buildGalleon } from "./galleon";
import { buildBattleship } from "./battleship";
import { buildFishing } from "./fishing";

export function rebuildBoat(type: ShipType) {
  if (G.boat) G.scene.remove(G.boat);
  G.boatLampMats.length = 0;
  G.lanternLight = null;
  ship.type = type;
  ship.def = SHIP_DEFS[type];
  if (type === "galleon") buildGalleon();
  else if (type === "battleship") buildBattleship();
  else buildFishing();

  if (!ship.def.sail) {
    ship.autoTrim = false;
    ship.trim = 0.6;
  } else {
    ship.autoTrim = true;
    ship.trim = 0.5;
  }
}
