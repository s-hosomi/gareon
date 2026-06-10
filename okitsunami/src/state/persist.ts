/* 永続化:Tauri(Rust)経由でアプリデータに保存。
   ブラウザ実行時(vite dev単体)は localStorage にフォールバック */
import type { ShipType } from "../game/ships/defs";

export interface Settings {
  quality?: "low" | "medium" | "high";
  muted?: boolean;
  last_ship?: ShipType;
}

export interface SaveData {
  total_kills: number;
  total_sinkings: number;
  best_speed_kt: number;
  total_play_seconds: number;
}

const isTauri = () => "__TAURI_INTERNALS__" in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export async function loadSettings(): Promise<Settings> {
  try {
    if (isTauri()) return await invoke<Settings>("load_settings");
    return JSON.parse(localStorage.getItem("okitsunami.settings") || "{}");
  } catch {
    return {};
  }
}

export async function saveSettings(settings: Settings) {
  try {
    if (isTauri()) await invoke("save_settings", { settings });
    else localStorage.setItem("okitsunami.settings", JSON.stringify(settings));
  } catch {
    /* 保存失敗は無視(ゲーム進行を妨げない) */
  }
}

export async function loadSave(): Promise<SaveData> {
  try {
    if (isTauri()) return await invoke<SaveData>("load_save");
    return JSON.parse(
      localStorage.getItem("okitsunami.save") ||
        '{"total_kills":0,"total_sinkings":0,"best_speed_kt":0,"total_play_seconds":0}'
    );
  } catch {
    return { total_kills: 0, total_sinkings: 0, best_speed_kt: 0, total_play_seconds: 0 };
  }
}

export async function saveSave(save: SaveData) {
  try {
    if (isTauri()) await invoke("save_save", { save });
    else localStorage.setItem("okitsunami.save", JSON.stringify(save));
  } catch {
    /* 保存失敗は無視 */
  }
}
