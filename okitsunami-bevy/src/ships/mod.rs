//! 船種定義(TS版 ships/defs.ts に対応)と船ビルダーのモジュール
#![allow(dead_code)]

pub mod battleship;
pub mod common;
pub mod fishing;
pub mod galleon;
pub mod textures;

use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShipType {
    #[default]
    Galleon,
    Battleship,
    Fishing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GunMode {
    Broadside,
    Turret,
    Bow,
}

#[derive(Debug, Clone)]
pub struct GunDef {
    pub mode: GunMode,
    pub alongs: &'static [f32],
    pub reload: f32,
    pub dmg: f32,
    pub v: f32,
    pub gy: f32,
    pub gx: f32,
    pub big: bool,
    pub labels: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub struct ShipDef {
    pub name: &'static str,
    pub sail: bool,
    pub l: f32,
    pub w: f32,
    pub freeboard: f32,
    pub hit_along: f32,
    pub hit_lat: f32,
    pub turn_k: f32,
    pub heel_k: f32,
    pub bank_k: f32,
    pub armor: f32,
    pub ingress: f32,
    pub mass_k: f32,
    pub cam_back: f32,
    pub cam_up: f32,
    pub look_up: f32,
    pub thrust_k: f32,
    pub max_spd: f32,
    pub guns: GunDef,
    pub trim_label: &'static str,
    /// None=帆船, Some(true)=漁船ポンポン, Some(false)=戦艦タービン
    pub engine_putt: Option<bool>,
    /// 煙突のローカル位置 (x, y, z)。煙を出す機関船のみ
    pub funnel: Option<Vec3>,
}

pub fn ship_def(t: ShipType) -> ShipDef {
    match t {
        ShipType::Galleon => ShipDef {
            name: "ガレオン船",
            sail: true,
            l: 5.8, w: 2.0, freeboard: 1.0, hit_along: 8.5, hit_lat: 3.2,
            turn_k: 1.0, heel_k: 0.85, bank_k: 0.0, armor: 1.0, ingress: 1.0, mass_k: 1.0,
            cam_back: 28.0, cam_up: 11.5, look_up: 5.5,
            thrust_k: 0.024, max_spd: 0.0,
            guns: GunDef {
                mode: GunMode::Broadside,
                alongs: &[-4.5, -1.5, 1.5, 4.5],
                reload: 8.0, dmg: 0.14, v: 58.0, gy: 2.6, gx: 2.6, big: false,
                labels: &["左舷", "右舷"],
            },
            trim_label: "帆の引き込み",
            engine_putt: None,
            funnel: None,
        },
        ShipType::Battleship => ShipDef {
            name: "戦艦",
            sail: false,
            l: 10.5, w: 2.4, freeboard: 2.2, hit_along: 12.5, hit_lat: 3.6,
            turn_k: 0.38, heel_k: 0.0, bank_k: 0.6, armor: 0.32, ingress: 0.3, mass_k: 0.12,
            cam_back: 40.0, cam_up: 15.5, look_up: 7.5,
            thrust_k: 0.0, max_spd: 10.8,
            guns: GunDef {
                mode: GunMode::Turret,
                alongs: &[],
                reload: 10.0, dmg: 0.30, v: 80.0, gy: 4.4, gx: 0.0, big: true,
                labels: &["前砲", "後砲"],
            },
            trim_label: "機関出力",
            engine_putt: Some(false),
            funnel: Some(Vec3::new(0.0, 9.2, 1.4)),
        },
        ShipType::Fishing => ShipDef {
            name: "漁船",
            sail: false,
            l: 4.6, w: 1.5, freeboard: 0.65, hit_along: 6.0, hit_lat: 2.2,
            turn_k: 2.1, heel_k: 0.0, bank_k: 1.6, armor: 1.7, ingress: 1.8, mass_k: 0.65,
            cam_back: 19.0, cam_up: 8.0, look_up: 3.6,
            thrust_k: 0.0, max_spd: 8.6,
            guns: GunDef {
                mode: GunMode::Bow,
                alongs: &[],
                reload: 3.5, dmg: 0.13, v: 58.0, gy: 1.7, gx: 0.0, big: false,
                labels: &["砲撃"],
            },
            trim_label: "スロットル",
            engine_putt: Some(true),
            funnel: None,
        },
    }
}
