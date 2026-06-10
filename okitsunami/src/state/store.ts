/* React HUD とゲームループの橋渡し(zustand) */
import { create } from "zustand";
import type { ShipType } from "../game/ships/defs";

export type GamePhase = "intro" | "playing" | "gameover";

export interface HudState {
  phase: GamePhase;
  // 計器
  speedKt: number;
  windKt: number;
  heading: number; // rad
  windDir: number; // rad(吹いて行く方向)
  pointOfSail: string;
  luffing: boolean;
  timeText: string;
  weather: string;
  // 船体
  water: number;
  damage: number;
  trim: number;
  trimLabel: string;
  autoTrim: boolean;
  sail: boolean;
  rudder: number;
  // 戦闘
  reloadL: number;
  reloadR: number;
  gunLabels: string[];
  gunMode: "broadside" | "turret" | "bow";
  enemyVisible: boolean;
  enemyHp: number; // 0..1
  enemyDistText: string;
  kills: number;
  // 設定
  muted: boolean;
  shipType: ShipType;
  quality: "low" | "medium" | "high";
  // 戦績(Rustセーブ)
  totalKills: number;
  totalSinkings: number;
}

export const useHud = create<HudState>(() => ({
  phase: "intro",
  speedKt: 0,
  windKt: 0,
  heading: 0,
  windDir: 0,
  pointOfSail: "リーチング",
  luffing: false,
  timeText: "16:12",
  weather: "晴れ",
  water: 0,
  damage: 0,
  trim: 0.5,
  trimLabel: "帆の引き込み",
  autoTrim: true,
  sail: true,
  rudder: 0,
  reloadL: 0,
  reloadR: 0,
  gunLabels: ["左舷", "右舷"],
  gunMode: "broadside",
  enemyVisible: false,
  enemyHp: 1,
  enemyDistText: "---",
  kills: 0,
  muted: false,
  shipType: "galleon",
  quality: "high",
  totalKills: 0,
  totalSinkings: 0,
}));
