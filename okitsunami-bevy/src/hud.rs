//! ゲーム中HUD:コンパス・計器・舵/トリムスライダー・斉射・損傷/排水・敵船情報
//! TS版 ui/ 以下のReactコンポーネント群(Compass/Gauges/StatusPanel/Combat/Controls)を
//! bevy_ui で再現する。配色・座標値は App.css に忠実。
//!
//! - コンパス: ships::textures の文字盤/針/風矢印を ImageNode で重ね、
//!   針は Transform::rotation(UIノードの回転は0.16で描画に反映される)。
//!   ★針の角度は -heading、風矢印は -(wind.dir+π)(画面回転方向に合わせ負値)
//! - 舵(ティラー)・トリムレバーは Interaction + RelativeCursorPosition でドラッグ
//! - 数値テキストは TS版 syncHud と同じく0.2秒間引き、針・レバー・リロードは毎フレーム
#![allow(dead_code)]

use crate::core::*;
use crate::physics::point_of_sail_name;
use crate::ships::{textures, GunMode};
use crate::util::{clamp, DEG};
use crate::wind::Wind;
use crate::world::{weather_name, WorldState};
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

/* ===== 配色(App.css の :root 変数) ===== */

/// --ink: #0d1f28
const INK: Color = Color::srgb(13.0 / 255.0, 31.0 / 255.0, 40.0 / 255.0);
/// --brass: #c9a14e
const BRASS: Color = Color::srgb(201.0 / 255.0, 161.0 / 255.0, 78.0 / 255.0);
/// --foam: #eaf6f4
const FOAM: Color = Color::srgb(234.0 / 255.0, 246.0 / 255.0, 244.0 / 255.0);
/// --glass: rgba(13,31,40,.55)
const GLASS: Color = Color::srgba(13.0 / 255.0, 31.0 / 255.0, 40.0 / 255.0, 0.55);

/// rgba()ヘルパー(CSSの rgba(r,g,b,a) と同じ感覚で書く)
fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::srgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

/// 警告色 #ff9d7a(luffing / 敵船ラベル)
fn warn_color() -> Color {
    rgba(0xff, 0x9d, 0x7a, 1.0)
}

/* ===== マーカー ===== */

/// HUDルートのマーカー
#[derive(Component)]
pub struct HudRoot;

/// UI排水ボタンの押下状態(TS版 uiPumpHeld 相当)。
/// hud_interaction が毎フレーム書き、camera::keyboard_input が P キーとORで合成する。
#[derive(Resource, Default)]
pub struct UiPumpHeld(pub bool);

/// HUD更新対象を識別するマーカー群
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudItem {
    SpeedText,
    WindText,
    PosChip,
    WorldChip,
    CompassNeedle,
    WindArrow,
    WaterBar,
    DamageBar,
    StatusBox,
    PumpButton,
    FireL,
    FireR,
    /// 斉射ボタン内のラベル(リロード中は残秒)
    FireLText,
    FireRText,
    EnemyBox,
    EnemyHpBar,
    EnemyDistText,
    KillText,
    TillerKnob,
    TrimFill,
    TrimValue,
    /// トリムレバーの見出し(帆の引き込み/機関出力/スロットル)
    TrimLabel,
    AutoTrimButton,
    AutoTrimText,
    /// 舵ドラッグゾーン
    TillerZone,
    /// トリムドラッグゾーン
    TrimZone,
}

/* =========================================================
   spawn / despawn
========================================================= */

pub fn spawn_hud(
    mut commands: Commands,
    common: Res<CommonAssets>,
    ship: Res<PlayerShip>,
    mut images: ResMut<Assets<Image>>,
) {
    // コンパス用テクスチャ(Canvas相当の手続き生成)
    let rose = images.add(textures::compass_rose_image());
    let needle = images.add(textures::needle_image());
    let arrow = images.add(textures::wind_arrow_image());

    let font = |size: f32| TextFont {
        font: common.font.clone(),
        font_size: size,
        ..default()
    };

    let trim_label_txt = format!("{} — W・S", ship.def.trim_label);
    let gun_labels = ship.def.guns.labels;
    let fire_l_label = gun_labels.first().copied().unwrap_or("").to_string();
    let fire_r_label = gun_labels.get(1).copied().unwrap_or("").to_string();

    commands
        .spawn((
            HudRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            FocusPolicy::Pass,
        ))
        .with_children(|root| {
            /* ===== コンパス(#compassWrap: top 14px 中央 128x128) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(14.0),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-64.0)),
                    width: Val::Px(128.0),
                    height: Val::Px(128.0),
                    ..default()
                },
                FocusPolicy::Pass,
            ))
            .with_children(|wrap| {
                let full = || Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(128.0),
                    height: Val::Px(128.0),
                    ..default()
                };
                // 文字盤(北東南西・目盛り・縁)
                wrap.spawn((ImageNode::new(rose), full()));
                // 風矢印(水色)— 回転は update_hud が毎フレーム書く
                wrap.spawn((
                    ImageNode::new(arrow),
                    full(),
                    Transform::default(),
                    HudItem::WindArrow,
                ));
                // 船首針(金色)
                wrap.spawn((
                    ImageNode::new(needle),
                    full(),
                    Transform::default(),
                    HudItem::CompassNeedle,
                ));
                // 中心キャップ(SVGの r4.5 brass 円)
                wrap.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(50.0),
                        top: Val::Percent(50.0),
                        margin: UiRect::axes(Val::Px(-5.0), Val::Px(-5.0)),
                        width: Val::Px(10.0),
                        height: Val::Px(10.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(BRASS),
                    BorderColor(rgba(0x3a, 0x2c, 0x10, 1.0)),
                    BorderRadius::all(Val::Percent(50.0)),
                ));
            });

            /* ===== 船速(#speedBox: top 22, left calc(50%+80px)) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(22.0),
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(80.0)),
                    min_width: Val::Px(96.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor(rgba(201, 161, 78, 0.5)),
                BorderRadius::all(Val::Px(10.0)),
                FocusPolicy::Pass,
            ))
            .with_children(|b| {
                b.spawn((Text::new("船速"), font(10.0), TextColor(BRASS)));
                b.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("0.0"),
                        font(23.0),
                        TextColor(FOAM),
                        HudItem::SpeedText,
                    ));
                    row.spawn((
                        Text::new("kt"),
                        font(11.0),
                        TextColor(rgba(234, 246, 244, 0.75)),
                        Node {
                            margin: UiRect::new(Val::Px(2.0), Val::Px(0.0), Val::Px(0.0), Val::Px(4.0)),
                            ..default()
                        },
                    ));
                });
            });

            /* ===== 風速(#windBox: top 22, right calc(50%+80px)) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(22.0),
                    right: Val::Percent(50.0),
                    margin: UiRect::right(Val::Px(80.0)),
                    min_width: Val::Px(96.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor(rgba(201, 161, 78, 0.5)),
                BorderRadius::all(Val::Px(10.0)),
                FocusPolicy::Pass,
            ))
            .with_children(|b| {
                b.spawn((Text::new("風速"), font(10.0), TextColor(BRASS)));
                b.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::FlexEnd,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("0.0"),
                        font(23.0),
                        TextColor(FOAM),
                        HudItem::WindText,
                    ));
                    row.spawn((
                        Text::new("kt"),
                        font(11.0),
                        TextColor(rgba(234, 246, 244, 0.75)),
                        Node {
                            margin: UiRect::new(Val::Px(2.0), Val::Px(0.0), Val::Px(0.0), Val::Px(4.0)),
                            ..default()
                        },
                    ));
                });
            });

            /* ===== 帆走状態チップ(#pointOfSail: top 148 中央) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(148.0),
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Row,
                    ..default()
                },
                FocusPolicy::Pass,
            ))
            .with_children(|wrap| {
                wrap.spawn((
                    Text::new(""),
                    font(12.0),
                    TextColor(FOAM),
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(4.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(GLASS),
                    BorderColor(rgba(201, 161, 78, 0.35)),
                    BorderRadius::all(Val::Px(99.0)),
                    HudItem::PosChip,
                ));
            });

            /* ===== 時刻・天候チップ(#worldChip: top 60, left 14) ===== */
            root.spawn((
                Text::new("00:00 ・ 快晴"),
                font(11.0),
                TextColor(rgba(234, 246, 244, 0.85)),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(60.0),
                    left: Val::Px(14.0),
                    padding: UiRect::axes(Val::Px(13.0), Val::Px(5.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor(rgba(201, 161, 78, 0.3)),
                BorderRadius::all(Val::Px(99.0)),
                HudItem::WorldChip,
            ));

            /* ===== 損傷・浸水(#statusBox: top 98, left 14) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(98.0),
                    left: Val::Px(14.0),
                    min_width: Val::Px(130.0),
                    padding: UiRect::axes(Val::Px(11.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor(rgba(201, 161, 78, 0.4)),
                BorderRadius::all(Val::Px(10.0)),
                Visibility::Hidden,
                FocusPolicy::Pass,
                HudItem::StatusBox,
            ))
            .with_children(|sbox| {
                // .sRow(浸水 → 青バー、損傷 → 赤バー)
                let mut row = |label: &str, item: HudItem, fill: Color| {
                    sbox.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        margin: UiRect::vertical(Val::Px(3.0)),
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            Text::new(label),
                            font(10.0),
                            TextColor(FOAM),
                            Node {
                                width: Val::Px(28.0),
                                ..default()
                            },
                        ));
                        r.spawn((
                            Node {
                                flex_grow: 1.0,
                                height: Val::Px(8.0),
                                ..default()
                            },
                            BackgroundColor(rgba(234, 246, 244, 0.15)),
                            BorderRadius::all(Val::Px(4.0)),
                        ))
                        .with_children(|bar| {
                            bar.spawn((
                                Node {
                                    width: Val::Percent(0.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(fill),
                                BorderRadius::all(Val::Px(4.0)),
                                item,
                            ));
                        });
                    });
                };
                // 浸水: linear-gradient(#4aa3d8,#7ad0ff) → 中間色
                row("浸水", HudItem::WaterBar, rgba(0x62, 0xba, 0xec, 1.0));
                // 損傷: linear-gradient(#c9573a,#ff8866) → 中間色
                row("損傷", HudItem::DamageBar, rgba(0xe4, 0x70, 0x50, 1.0));
            });

            /* ===== 排水(#pumpBtn: left 14, bottom 110) ===== */
            root.spawn((
                Button,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(14.0),
                    bottom: Val::Px(110.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                // linear-gradient(#7ad0ff,#4aa3d8) → 中間色
                BackgroundColor(rgba(0x62, 0xba, 0xec, 1.0)),
                BorderColor(rgba(255, 255, 255, 0.4)),
                BorderRadius::all(Val::Px(99.0)),
                Visibility::Hidden,
                HudItem::PumpButton,
            ))
            .with_children(|b| {
                b.spawn((Text::new("排水(長押し / P)"), font(13.0), TextColor(INK)));
            });

            /* ===== 斉射(#fireRow: left 14, bottom 190) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(14.0),
                    bottom: Val::Px(190.0),
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                FocusPolicy::Pass,
            ))
            .with_children(|frow| {
                let mut fire_btn =
                    |btn_item: HudItem, txt_item: HudItem, label: &str, kbd: &str| {
                        frow.spawn((
                            Button,
                            Node {
                                width: Val::Px(62.0),
                                height: Val::Px(62.0),
                                border: UiRect::all(Val::Px(2.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            // radial-gradient(#ffd98a,#c9a14e,#8a6a2e) → brass
                            BackgroundColor(BRASS),
                            BorderColor(rgba(255, 235, 190, 0.55)),
                            BorderRadius::all(Val::Percent(50.0)),
                            btn_item,
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(label),
                                font(13.0),
                                TextColor(rgba(0x1a, 0x0f, 0x08, 1.0)),
                                txt_item,
                            ));
                            // kbd ラベル(ボタンの下 -18px)
                            b.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    bottom: Val::Px(-18.0),
                                    left: Val::Px(0.0),
                                    right: Val::Px(0.0),
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                FocusPolicy::Pass,
                            ))
                            .with_children(|kw| {
                                kw.spawn((
                                    Text::new(kbd),
                                    font(9.0),
                                    TextColor(rgba(234, 246, 244, 0.55)),
                                    Node {
                                        padding: UiRect::axes(Val::Px(4.0), Val::Px(0.0)),
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BorderColor(rgba(234, 246, 244, 0.25)),
                                    BorderRadius::all(Val::Px(4.0)),
                                ));
                            });
                        });
                    };
                fire_btn(HudItem::FireL, HudItem::FireLText, &fire_l_label, "Q");
                fire_btn(HudItem::FireR, HudItem::FireRText, &fire_r_label, "E");
            });

            /* ===== 敵船情報(#enemyBox: top 184 中央) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(184.0),
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Row,
                    ..default()
                },
                FocusPolicy::Pass,
            ))
            .with_children(|wrap| {
                wrap.spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(9.0),
                        padding: UiRect::axes(Val::Px(15.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(GLASS),
                    BorderColor(rgba(201, 90, 60, 0.5)),
                    BorderRadius::all(Val::Px(99.0)),
                    Visibility::Hidden,
                    HudItem::EnemyBox,
                ))
                .with_children(|eb| {
                    eb.spawn((Text::new("敵船"), font(11.0), TextColor(warn_color())));
                    eb.spawn((
                        Node {
                            width: Val::Px(74.0),
                            height: Val::Px(8.0),
                            ..default()
                        },
                        BackgroundColor(rgba(234, 246, 244, 0.15)),
                        BorderRadius::all(Val::Px(4.0)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            // linear-gradient(#c9573a,#ff8866) → 中間色
                            BackgroundColor(rgba(0xe4, 0x70, 0x50, 1.0)),
                            BorderRadius::all(Val::Px(4.0)),
                            HudItem::EnemyHpBar,
                        ));
                    });
                    eb.spawn((
                        Text::new("---m"),
                        font(11.0),
                        TextColor(FOAM),
                        Node {
                            min_width: Val::Px(42.0),
                            ..default()
                        },
                        HudItem::EnemyDistText,
                    ));
                    eb.spawn((
                        Text::new("撃沈 0"),
                        font(11.0),
                        TextColor(BRASS),
                        HudItem::KillText,
                    ));
                });
            });

            /* ===== 舵(#tillerZone: bottom 18 中央 480x66) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.0),
                    margin: UiRect::left(Val::Px(-240.0)),
                    bottom: Val::Px(18.0),
                    width: Val::Px(480.0),
                    height: Val::Px(66.0),
                    ..default()
                },
                Interaction::default(),
                RelativeCursorPosition::default(),
                FocusPolicy::Block,
                HudItem::TillerZone,
            ))
            .with_children(|zone| {
                // トラック
                zone.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(rgba(13, 31, 40, 0.55)),
                    BorderColor(rgba(201, 161, 78, 0.45)),
                    BorderRadius::all(Val::Px(33.0)),
                    FocusPolicy::Pass,
                ))
                .with_children(|track| {
                    // 中央線(::before)
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(50.0),
                            margin: UiRect::left(Val::Px(-1.0)),
                            top: Val::Px(10.0),
                            bottom: Val::Px(10.0),
                            width: Val::Px(2.0),
                            ..default()
                        },
                        BackgroundColor(rgba(201, 161, 78, 0.55)),
                        BorderRadius::all(Val::Px(2.0)),
                    ));
                    // 左右の目盛りラベル
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(18.0),
                            top: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ))
                    .with_children(|w| {
                        w.spawn((
                            Text::new("取舵 ←A"),
                            font(10.0),
                            TextColor(rgba(234, 246, 244, 0.55)),
                        ));
                    });
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(18.0),
                            top: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        FocusPolicy::Pass,
                    ))
                    .with_children(|w| {
                        w.spawn((
                            Text::new("D→ 面舵"),
                            font(10.0),
                            TextColor(rgba(234, 246, 244, 0.55)),
                        ));
                    });
                });
                // 見出し(zone上 -19px)
                zone.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(-19.0),
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    FocusPolicy::Pass,
                ))
                .with_children(|w| {
                    w.spawn((
                        Text::new("舵 — ドラッグ / A・D"),
                        font(10.0),
                        TextColor(BRASS),
                    ));
                });
                // ノブ(left = 50% + rudder*38%)
                zone.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Percent(50.0),
                        left: Val::Percent(50.0),
                        margin: UiRect::axes(Val::Px(-27.0), Val::Px(-27.0)),
                        width: Val::Px(54.0),
                        height: Val::Px(54.0),
                        border: UiRect::all(Val::Px(2.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    // radial-gradient(#e8cf94,#c9a14e,#7d5f25) → brass
                    BackgroundColor(BRASS),
                    BorderColor(rgba(255, 255, 255, 0.35)),
                    BorderRadius::all(Val::Percent(50.0)),
                    FocusPolicy::Pass,
                    HudItem::TillerKnob,
                ))
                .with_children(|k| {
                    k.spawn((
                        Text::new("舵"),
                        font(13.0),
                        TextColor(rgba(0x3a, 0x2c, 0x10, 1.0)),
                    ));
                });
            });

            /* ===== 帆トリム(#trimZone: right 18, bottom 110, 60x260) ===== */
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(18.0),
                    bottom: Val::Px(110.0),
                    width: Val::Px(60.0),
                    height: Val::Px(260.0),
                    ..default()
                },
                Interaction::default(),
                RelativeCursorPosition::default(),
                FocusPolicy::Block,
                HudItem::TrimZone,
            ))
            .with_children(|zone| {
                // トラック
                zone.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        top: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(rgba(13, 31, 40, 0.55)),
                    BorderColor(rgba(201, 161, 78, 0.45)),
                    BorderRadius::all(Val::Px(30.0)),
                    FocusPolicy::Pass,
                ))
                .with_children(|track| {
                    // フィル(下から trim*100%)
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(6.0),
                            right: Val::Px(6.0),
                            bottom: Val::Px(6.0),
                            height: Val::Percent(50.0),
                            ..default()
                        },
                        // linear-gradient(rgba(201,161,78,.85), rgba(201,161,78,.45)) → 中間
                        BackgroundColor(rgba(201, 161, 78, 0.65)),
                        BorderRadius::all(Val::Px(24.0)),
                        HudItem::TrimFill,
                    ));
                });
                // 見出し(トリムラベルは船種で変わる)
                zone.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(-19.0),
                        left: Val::Px(-60.0),
                        right: Val::Px(-60.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    FocusPolicy::Pass,
                ))
                .with_children(|w| {
                    w.spawn((
                        Text::new(trim_label_txt),
                        font(10.0),
                        TextColor(BRASS),
                        HudItem::TrimLabel,
                    ));
                });
                // 数値(zone下 -22px)
                zone.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(-22.0),
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    FocusPolicy::Pass,
                ))
                .with_children(|w| {
                    w.spawn((
                        Text::new("50%"),
                        font(12.0),
                        TextColor(FOAM),
                        HudItem::TrimValue,
                    ));
                });
            });

            /* ===== 自動トリム(#autoTrim: right 12, bottom 110+260+34) ===== */
            root.spawn((
                Button,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(12.0),
                    bottom: Val::Px(404.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor(rgba(201, 161, 78, 0.5)),
                BorderRadius::all(Val::Px(99.0)),
                HudItem::AutoTrimButton,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("自動トリム ON"),
                    font(11.0),
                    TextColor(FOAM),
                    HudItem::AutoTrimText,
                ));
            });
        });
}

pub fn despawn_hud(
    mut commands: Commands,
    query: Query<Entity, With<HudRoot>>,
    mut ui_pump: ResMut<UiPumpHeld>,
) {
    for e in &query {
        commands.entity(e).despawn();
    }
    // 排水ボタンを押したまま沈没した場合の残留フラグを掃除
    ui_pump.0 = false;
}

/* =========================================================
   毎フレーム更新(TS版 syncHud の移植)
========================================================= */

/// 毎フレームのHUD更新(テキスト・バー・針の回転・表示切替)
/// 針・レバー・リロードは毎フレーム、数値テキストは0.2秒間引き(TS版 hudTimer と同じ)
#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    time: Res<Time>,
    ship: Res<PlayerShip>,
    wind: Res<Wind>,
    world: Res<WorldState>,
    enemy: Res<Enemy>,
    gunnery: Res<Gunnery>,
    mut hud_timer: Local<f32>,
    mut texts: Query<(&HudItem, &mut Text)>,
    mut nodes: Query<(&HudItem, &mut Node)>,
    mut transforms: Query<(&HudItem, &mut Transform)>,
    mut vis: Query<(&HudItem, &mut Visibility)>,
    mut bgs: Query<(&HudItem, &mut BackgroundColor)>,
    mut text_colors: Query<(&HudItem, &mut TextColor)>,
    mut borders: Query<(&HudItem, &mut BorderColor)>,
) {
    let dt = time.delta_secs().min(0.05);
    *hud_timer += dt;
    let slow = *hud_timer > 0.2;
    if slow {
        *hud_timer = 0.0;
    }

    // リロード残秒(ceil。0なら通常ラベル)
    let rl = gunnery.reload_l.ceil().max(0.0) as i32;
    let rr = gunnery.reload_r.ceil().max(0.0) as i32;
    let labels = ship.def.guns.labels;
    let cool_bg = rgba(0x3a, 0x40, 0x48, 1.0); // radial #5a6068→#3a4048→#272c32 の中間
    let cool_border = rgba(160, 170, 180, 0.3);
    let cool_text = rgba(234, 246, 244, 0.7);
    let hot_border = rgba(255, 235, 190, 0.55);
    let hot_text = rgba(0x1a, 0x0f, 0x08, 1.0);

    // 帆走状態チップ(game.ts syncHud と同一の優先順位:ヒール警告 > 機関 > 帆走名)
    let heel_deg = ship.heel.abs() / DEG;
    let (pos_name, luffing): (String, bool) = if heel_deg > 18.0 {
        ("ヒール過大!帆を緩めろ".into(), true)
    } else if !ship.def.sail {
        let th = ship.trim;
        let s = if th < 0.05 {
            "機関停止"
        } else if th < 0.4 {
            "微速前進"
        } else if th < 0.78 {
            "半速前進"
        } else {
            "全速前進"
        };
        (s.into(), false)
    } else {
        let (s, l) = point_of_sail_name(ship.twa);
        (s.into(), l)
    };

    /* --- 針の回転(毎フレーム) --- */
    for (item, mut tr) in &mut transforms {
        match item {
            // ★針の角度は -heading(heading増加=画面左回りのため負値)
            HudItem::CompassNeedle => {
                tr.rotation = Quat::from_rotation_z(-ship.heading);
            }
            // 風矢印は -(wind.dir+π)
            HudItem::WindArrow => {
                tr.rotation = Quat::from_rotation_z(-(wind.dir + std::f32::consts::PI));
            }
            _ => {}
        }
    }

    /* --- レイアウト値(ノブ位置・バー幅) --- */
    for (item, mut node) in &mut nodes {
        match item {
            // ノブ: left = 50% + rudder*38%(毎フレーム)
            HudItem::TillerKnob => {
                node.left = Val::Percent(50.0 + ship.rudder * 38.0);
            }
            // トリムフィル: height = trim*100%(毎フレーム)
            HudItem::TrimFill => {
                node.height = Val::Percent(ship.trim * 100.0);
            }
            HudItem::WaterBar if slow => {
                node.width = Val::Percent(clamp(ship.water, 0.0, 1.0) * 100.0);
            }
            HudItem::DamageBar if slow => {
                node.width = Val::Percent(clamp(ship.damage, 0.0, 1.0) * 100.0);
            }
            HudItem::EnemyHpBar if slow => {
                node.width = Val::Percent((1.0 - enemy.damage).max(0.0) * 100.0);
            }
            _ => {}
        }
    }

    /* --- テキスト --- */
    for (item, mut text) in &mut texts {
        // 同値の再代入を避ける(Changed<Text>が立つと毎フレーム再シェーピングが走るため、
        // 比較は不変参照で行い、異なるときだけ可変アクセスする)
        macro_rules! set_text {
            ($want:expr) => {{
                let want = $want;
                if text.0 != want {
                    text.0 = want;
                }
            }};
        }
        match item {
            // リロード中は残秒、撃てるときは砲のラベル(値が変わったときのみ)
            HudItem::FireLText => {
                set_text!(if rl > 0 {
                    rl.to_string()
                } else {
                    labels.first().copied().unwrap_or("").to_string()
                });
            }
            HudItem::FireRText => {
                set_text!(if rr > 0 {
                    rr.to_string()
                } else {
                    labels.get(1).copied().unwrap_or("").to_string()
                });
            }
            HudItem::TrimValue => {
                set_text!(format!("{}%", (ship.trim * 100.0).round() as i32));
            }
            HudItem::AutoTrimText => {
                set_text!(format!("自動トリム {}", if ship.auto_trim { "ON" } else { "OFF" }));
            }
            /* ---- 以下0.2秒間引き ---- */
            HudItem::SpeedText if slow => {
                text.0 = format!("{:.1}", ship.speed * 1.944);
            }
            HudItem::WindText if slow => {
                text.0 = format!("{:.1}", wind.speed * 1.944);
            }
            HudItem::PosChip if slow => {
                text.0 = pos_name.clone();
            }
            HudItem::WorldChip if slow => {
                let hh = world.time_h.floor() as i32;
                let mm = ((world.time_h % 1.0) * 60.0).floor() as i32;
                text.0 = format!("{:02}:{:02} ・ {}", hh, mm, weather_name(&world));
            }
            HudItem::EnemyDistText if slow => {
                text.0 = if enemy.state == EnemyState::Sinking {
                    "撃沈!".into()
                } else {
                    format!("{}m", enemy.dist.round() as i32)
                };
            }
            HudItem::KillText if slow => {
                text.0 = format!("撃沈 {}", enemy.kills);
            }
            HudItem::TrimLabel if slow => {
                text.0 = format!("{} — W・S", ship.def.trim_label);
            }
            _ => {}
        }
    }

    /* --- 表示切替 --- */
    for (item, mut v) in &mut vis {
        let show = match item {
            // 船首砲モードは右ボタンなし
            HudItem::FireR => ship.def.guns.mode != GunMode::Bow,
            // 自動トリムは帆船のみ
            HudItem::AutoTrimButton => ship.def.sail,
            HudItem::StatusBox => ship.water > 0.01 || ship.damage > 0.01,
            HudItem::PumpButton => ship.water > 0.02,
            HudItem::EnemyBox => enemy.dist < 320.0 || enemy.state == EnemyState::Sinking,
            _ => continue,
        };
        *v = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    /* --- 背景色(リロード中の灰色化・自動トリムON) --- */
    for (item, mut bg) in &mut bgs {
        match item {
            HudItem::FireL => {
                bg.0 = if rl > 0 { cool_bg } else { BRASS };
            }
            HudItem::FireR => {
                bg.0 = if rr > 0 { cool_bg } else { BRASS };
            }
            HudItem::AutoTrimButton => {
                bg.0 = if ship.auto_trim {
                    rgba(201, 161, 78, 0.85)
                } else {
                    GLASS
                };
            }
            _ => {}
        }
    }

    /* --- 文字色 --- */
    for (item, mut tc) in &mut text_colors {
        match item {
            HudItem::FireLText => {
                tc.0 = if rl > 0 { cool_text } else { hot_text };
            }
            HudItem::FireRText => {
                tc.0 = if rr > 0 { cool_text } else { hot_text };
            }
            HudItem::AutoTrimText => {
                tc.0 = if ship.auto_trim {
                    rgba(0x1c, 0x15, 0x05, 1.0)
                } else {
                    FOAM
                };
            }
            HudItem::PosChip => {
                tc.0 = if luffing { warn_color() } else { FOAM };
            }
            _ => {}
        }
    }

    /* --- 枠色 --- */
    for (item, mut bc) in &mut borders {
        match item {
            HudItem::FireL => {
                bc.0 = if rl > 0 { cool_border } else { hot_border };
            }
            HudItem::FireR => {
                bc.0 = if rr > 0 { cool_border } else { hot_border };
            }
            HudItem::PosChip => {
                bc.0 = if luffing {
                    rgba(255, 157, 122, 0.6)
                } else {
                    rgba(201, 161, 78, 0.35)
                };
            }
            _ => {}
        }
    }
}

/* =========================================================
   UIインタラクション(ボタン押下・スライダードラッグ)
========================================================= */

/// 斉射/排水/自動トリム/舵・トリムドラッグ。
/// ドラッグは Interaction::Pressed が押下ノードに保持される(カーソルが外れても
/// 離すまで維持される)性質と RelativeCursorPosition を利用する。
pub fn hud_interaction(
    clicked: Query<(&Interaction, &HudItem), Changed<Interaction>>,
    held: Query<(
        &Interaction,
        &HudItem,
        Option<&RelativeCursorPosition>,
        Option<&ComputedNode>,
    )>,
    mut ship: ResMut<PlayerShip>,
    mut fire: EventWriter<FireBroadside>,
    mut ui_pump: ResMut<UiPumpHeld>,
) {
    // 排水ボタンの押下状態を毎フレーム評価(TS版 uiPumpHeld 相当。
    // camera::keyboard_input が次フレームに pumping = P || ui_pump で合成する)
    ui_pump.0 = held
        .iter()
        .any(|(i, item, _, _)| matches!(item, HudItem::PumpButton) && *i == Interaction::Pressed);
    /* --- 押した瞬間に反応するボタン --- */
    for (interaction, item) in &clicked {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match item {
            // 左舷(戦艦は前砲)= side -1
            HudItem::FireL => {
                fire.write(FireBroadside(-1));
            }
            // 右舷(戦艦は後砲)= side +1
            HudItem::FireR => {
                fire.write(FireBroadside(1));
            }
            HudItem::AutoTrimButton => {
                ship.auto_trim = !ship.auto_trim;
            }
            _ => {}
        }
    }

    /* --- 押している間 / ドラッグ --- */
    for (interaction, item, rel, computed) in &held {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match item {
            // 排水: 押している間 pumping=true(即時反映。
            // 離した後のfalse復帰は UiPumpHeld 経由で keyboard_input が行う)
            HudItem::PumpButton => {
                ship.pumping = true;
            }
            // 舵ドラッグ: TS版 Tiller.apply の移植
            //   half = width/2 - 30; v = clamp(offsetX / half, -1, 1)
            HudItem::TillerZone => {
                let (Some(rel), Some(cn)) = (rel, computed) else {
                    continue;
                };
                let Some(n) = rel.normalized else { continue };
                let w = cn.size().x * cn.inverse_scale_factor();
                if w <= 0.0 {
                    continue;
                }
                let half = w / 2.0 - 30.0;
                let v = clamp((n.x - 0.5) * w / half, -1.0, 1.0);
                ship.rudder = v;
            }
            // トリムドラッグ: TS版 TrimLever.apply の移植
            //   v = clamp(1 - offsetY/height, 0, 1)、手動操作で自動トリム解除
            HudItem::TrimZone => {
                let Some(rel) = rel else { continue };
                let Some(n) = rel.normalized else { continue };
                ship.trim = clamp(1.0 - n.y, 0.0, 1.0);
                ship.auto_trim = false;
            }
            _ => {}
        }
    }
}
