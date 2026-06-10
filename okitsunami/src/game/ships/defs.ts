/* 船種定義:物理・武装・カメラの全パラメータ */
export interface GunDef {
  mode: "broadside" | "turret" | "bow";
  alongs?: number[];
  reload: number;
  dmg: number;
  v: number;
  gy: number;
  gx?: number;
  big: boolean;
  labels: string[];
}

export interface ShipDef {
  name: string;
  sail: boolean;
  L: number;
  W: number;
  freeboard: number;
  hitAlong: number;
  hitLat: number;
  turnK: number;
  heelK: number;
  bankK: number;
  armor: number;
  ingress: number;
  massK: number;
  camBack: number;
  camUp: number;
  lookUp: number;
  thrustK?: number;
  maxSpd: number;
  guns: GunDef;
  trimLabel: string;
  engine: "deep" | "putt" | null;
  funnel?: { x: number; y: number; z: number };
}

export type ShipType = "galleon" | "battleship" | "fishing";

export const SHIP_DEFS: Record<ShipType, ShipDef> = {
  galleon: {
    name: "ガレオン船",
    sail: true,
    L: 5.8, W: 2.0, freeboard: 1.0, hitAlong: 8.5, hitLat: 3.2,
    turnK: 1.0, heelK: 0.85, bankK: 0, armor: 1.0, ingress: 1.0, massK: 1.0,
    camBack: 28, camUp: 11.5, lookUp: 5.5,
    thrustK: 0.024, maxSpd: 0,
    guns: { mode: "broadside", alongs: [-4.5, -1.5, 1.5, 4.5], reload: 8, dmg: 0.14, v: 58, gy: 2.6, gx: 2.6, big: false, labels: ["左舷", "右舷"] },
    trimLabel: "帆の引き込み",
    engine: null,
  },
  battleship: {
    name: "戦艦",
    sail: false,
    L: 10.5, W: 2.4, freeboard: 2.2, hitAlong: 12.5, hitLat: 3.6,
    turnK: 0.38, heelK: 0, bankK: 0.6, armor: 0.32, ingress: 0.3, massK: 0.12,
    camBack: 40, camUp: 15.5, lookUp: 7.5,
    maxSpd: 10.8,
    guns: { mode: "turret", reload: 10, dmg: 0.3, v: 80, gy: 4.4, big: true, labels: ["前砲", "後砲"] },
    trimLabel: "機関出力",
    engine: "deep",
    funnel: { x: 0, y: 9.2, z: 1.4 },
  },
  fishing: {
    name: "漁船",
    sail: false,
    L: 4.6, W: 1.5, freeboard: 0.65, hitAlong: 6.0, hitLat: 2.2,
    turnK: 2.1, heelK: 0, bankK: 1.6, armor: 1.7, ingress: 1.8, massK: 0.65,
    camBack: 19, camUp: 8.0, lookUp: 3.6,
    maxSpd: 8.6,
    guns: { mode: "bow", reload: 3.5, dmg: 0.13, v: 58, gy: 1.7, big: false, labels: ["砲撃"] },
    trimLabel: "スロットル",
    engine: "putt",
  },
};
