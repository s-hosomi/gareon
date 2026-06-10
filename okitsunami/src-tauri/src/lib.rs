// 沖つ波 — Rustバックエンド
// 設定・セーブデータ(撃沈数などの戦績)をアプリデータディレクトリにJSONで永続化する。
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Settings {
    /// 品質: "low" | "medium" | "high"
    pub quality: Option<String>,
    pub muted: Option<bool>,
    /// 最後に選んだ船種: "galleon" | "battleship" | "fishing"
    pub last_ship: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SaveData {
    pub total_kills: u32,
    pub total_sinkings: u32,
    pub best_speed_kt: f32,
    pub total_play_seconds: f64,
}

fn data_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: PathBuf) -> Result<T, String> {
    match fs::read_to_string(&path) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| e.to_string()),
        Err(_) => Ok(T::default()), // 初回起動はデフォルト
    }
}

fn write_json<T: Serialize>(path: PathBuf, value: &T) -> Result<(), String> {
    let s = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    fs::write(&path, s).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_settings(app: tauri::AppHandle) -> Result<Settings, String> {
    read_json(data_dir(&app)?.join("settings.json"))
}

#[tauri::command]
fn save_settings(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    write_json(data_dir(&app)?.join("settings.json"), &settings)
}

#[tauri::command]
fn load_save(app: tauri::AppHandle) -> Result<SaveData, String> {
    read_json(data_dir(&app)?.join("save.json"))
}

#[tauri::command]
fn save_save(app: tauri::AppHandle, save: SaveData) -> Result<(), String> {
    write_json(data_dir(&app)?.join("save.json"), &save)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            load_save,
            save_save
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
