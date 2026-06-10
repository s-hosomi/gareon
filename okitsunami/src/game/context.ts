/* ゲーム全体で共有する可変状態(旧単一HTML版のグローバル群に相当) */
import * as THREE from "three";
import type { ShipDef } from "./ships/defs";

export interface SprayPool {
  mesh: THREE.Points;
  pos: Float32Array;
  vel: Float32Array;
  life: Float32Array;
  next: number;
  N: number;
}

export interface Ball {
  mesh: THREE.Mesh;
  active: boolean;
  x: number; y: number; z: number;
  vx: number; vy: number; vz: number;
  from: "player" | "enemy";
  dmg: number;
  big: boolean;
}

export interface Enemy {
  mesh: THREE.Group;
  x: number; z: number; y: number;
  heading: number; speed: number;
  pitch: number; roll: number;
  damage: number; reload: number;
  state: "fight" | "sinking";
  sinkT: number;
  kills: number;
  dist: number;
}

export interface RainSystem {
  mesh: THREE.LineSegments;
  drops: Float32Array;
  N: number;
}

export interface Wildlife {
  birds: THREE.Group[];
  dolphins: THREE.Group[];
  dolphinActive: boolean;
  dolphinT: number;
  dolphinLife: number;
  dolphinSide: number;
  ships: THREE.Group[];
}

/* プレイヤー船の状態 */
export const ship = {
  x: 0,
  z: 0,
  heading: 20 * (Math.PI / 180), // 進行方位
  speed: 0, // m/s(前進)
  rudder: 0, // -1..1
  trim: 0.5, // 0..1 帆の引き込み / スロットル
  autoTrim: true,
  heel: 0, // ヒール角
  pitch: 0,
  roll: 0,
  y: 0,
  boomAngle: 0,
  damage: 0, // 損傷 0..1
  water: 0, // 浸水 0..1
  pumping: false, // 排水中
  funnelT: 0,
  type: "galleon" as string,
  def: null as unknown as ShipDef, // initGameで設定
};

/* シーン・描画・各サブシステムのハンドル */
export const G = {
  renderer: null as unknown as THREE.WebGLRenderer,
  scene: null as unknown as THREE.Scene,
  camera: null as unknown as THREE.PerspectiveCamera,

  ocean: null as unknown as THREE.Mesh,
  oceanMat: null as unknown as THREE.ShaderMaterial,
  skyMat: null as unknown as THREE.ShaderMaterial,

  sunLight: null as unknown as THREE.DirectionalLight,
  ambLight: null as unknown as THREE.AmbientLight,
  hemiLight: null as unknown as THREE.HemisphereLight,
  lanternLight: null as THREE.PointLight | null,
  boatLampMats: [] as Array<THREE.MeshStandardMaterial>,

  boat: null as unknown as THREE.Group,
  yardFore: null as THREE.Group | null,
  yardMain: null as THREE.Group | null,
  spanker: null as THREE.Group | null,
  jibGroup: null as THREE.Group | null,
  squareSails: [] as THREE.Mesh[],

  spray: null as SprayPool | null,
  smoke: null as {
    mesh: THREE.Points;
    pos: Float32Array;
    vel: Float32Array;
    life: Float32Array;
    next: number;
    N: number;
  } | null,
  balls: [] as Ball[],
  enemy: null as Enemy | null,
  bolt: null as THREE.LineSegments | null,
  rain: null as RainSystem | null,
  wildlife: null as Wildlife | null,

  running: false,
  camShake: 0,
  onSink: () => {}, // 沈没時のコールバック(game.tsが設定)
};
