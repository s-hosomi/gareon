//! オープニング(船選択)とゲームオーバー画面 — TS版 ui/Intro.tsx, ui/GameOver.tsx の移植
//!
//! - OnEnter(Intro): タイトル「沖つ波」・説明・船カード3枚・出航ボタンをspawn
//!   (操作説明: A/Dで舵、W/Sで帆・機関、Q/Eで斉射、マウスドラッグで見回し)
//!   戦績(GameStats)があれば「通算撃沈 N ・ 喪失 M」を表示
//! - 船カードクリックで選択状態(枠が brass 色に)。出航(TS版 startVoyage)で:
//!   RebuildRequest(Some(type)) をセット → NextState(Playing)、PlayerShip.speed=1.2
//!   persist::save_stats で last_ship を保存
//! - OnEnter(GameOver): 「沈 没」+ 今回の撃沈数 + 再出航ボタン
//! - 再出航: TS版 resetGame の移植(ship/world/gunnery/enemyリセット・砲弾全消し)→ Playing
//! - PlayerSank イベントで Playing→GameOver(handle_sink)。GameStats.total_sinkings+1 と保存
//! - 配色はTS版 App.css(brass #c9a14e, foam #eaf6f4, glass rgba(13,31,40,.55))
#![allow(dead_code)]

use crate::persist::{self, ship_type_from_str, ship_type_to_str, GameStats};
use crate::core::*;
use crate::ships::ShipType;
use crate::world::WorldState;
use bevy::prelude::*;
use bevy::text::LineHeight;

#[derive(Component)]
pub struct IntroRoot;

#[derive(Component)]
pub struct GameOverRoot;

/// 船カード(クリック対象)
#[derive(Component)]
pub struct ShipCard(pub ShipType);

/// 船カードの船名テキスト(選択時に brass に変える)
#[derive(Component)]
pub struct ShipCardName(pub ShipType);

#[derive(Component)]
pub struct StartButton;

#[derive(Component)]
pub struct RetryButton;

/// 現在選択中の船(Introで使用)
#[derive(Resource, Default)]
pub struct SelectedShip(pub ShipType);

/* ===== App.css の配色 ===== */

/// --brass: #c9a14e
fn brass() -> Color {
    Color::srgb_u8(201, 161, 78)
}
/// --foam: #eaf6f4
fn foam() -> Color {
    Color::srgb_u8(234, 246, 244)
}
/// --glass: rgba(13,31,40,.55)
fn glass() -> Color {
    Color::srgba(13.0 / 255.0, 31.0 / 255.0, 40.0 / 255.0, 0.55)
}
/// brass のアルファ違い(枠線などで多用)
fn brass_a(a: f32) -> Color {
    Color::srgba(201.0 / 255.0, 161.0 / 255.0, 78.0 / 255.0, a)
}
/// foam のアルファ違い
fn foam_a(a: f32) -> Color {
    Color::srgba(234.0 / 255.0, 246.0 / 255.0, 244.0 / 255.0, a)
}

/// 共通フォント指定
fn tf(common: &CommonAssets, size: f32) -> TextFont {
    TextFont {
        font: common.font.clone(),
        font_size: size,
        ..default()
    }
}

/// TS版 Intro.tsx の SHIPS 配列
const SHIPS: [(ShipType, &str, &str, &str); 3] = [
    (
        ShipType::Galleon,
        "ガレオン船",
        "帆走 ・ 舷側砲 4×2門",
        "風を読む者の船。嵐では縮帆を。",
    ),
    (
        ShipType::Battleship,
        "戦艦",
        "機関 ・ 旋回砲塔 ×2(独立射撃)",
        "砲塔が敵を自動追尾。前砲/後砲で各個射撃。",
    ),
    (
        ShipType::Fishing,
        "漁船",
        "機関 ・ 船首砲 1門",
        "俊敏だが脆い。荒海と敵には注意。",
    ),
];

/// 船カードの見た目(選択/非選択)— App.css .shipCard / .shipCard.sel
fn card_colors(sel: bool) -> (BackgroundColor, BorderColor) {
    if sel {
        (BackgroundColor(brass_a(0.18)), BorderColor(brass()))
    } else {
        (
            BackgroundColor(glass()),
            BorderColor(brass_a(0.3)),
        )
    }
}

pub fn spawn_intro(
    mut commands: Commands,
    common: Res<CommonAssets>,
    stats: Res<GameStats>,
    mut selected: ResMut<SelectedShip>,
) {
    // TS版: sel = selected ?? savedShip(保存された last_ship を初期選択にする)
    if let Some(last) = &stats.settings.last_ship {
        selected.0 = ship_type_from_str(last);
    }
    let sel_type = selected.0;

    commands
        .spawn((
            IntroRoot,
            GlobalZIndex(50),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(18.0),
                padding: UiRect::all(Val::Px(24.0)),
                ..default()
            },
            // radial-gradient(rgba(14,58,74,.92), rgba(6,20,27,.96)) の近似(中間色の単色)
            BackgroundColor(Color::srgba(10.0 / 255.0, 39.0 / 255.0, 50.0 / 255.0, 0.94)),
        ))
        .with_children(|p| {
            // .sub — PIRATE SAILING(letter-spacing 0.35em をスペースで近似)
            p.spawn((
                Text::new("P I R A T E   S A I L I N G"),
                tf(&common, 13.0),
                TextColor(brass()),
            ));
            // h1 — 沖つ波(letter-spacing 0.3em をスペースで近似)
            p.spawn((
                Text::new("沖 つ 波"),
                tf(&common, 56.0),
                TextColor(foam()),
            ));
            // .rule — 真鍮色の罫線
            p.spawn((
                Node {
                    width: Val::Px(54.0),
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(brass_a(0.6)),
            ));
            // 説明文(「斉射」だけ #ffd98a で強調 — TS版に忠実)
            let mut para = tf(&common, 14.0);
            para.line_height = LineHeight::RelativeToFont(2.0);
            p.spawn((
                Text::new(
                    "昼夜と天候の移ろう海へ。船を選んで出航せよ。\nA/Dで舵、W/Sで帆・機関、Q/Eで斉射。マウスドラッグで見回し、ホイールでズーム。\n赤い旗の敵船には",
                ),
                para.clone(),
                TextColor(foam_a(0.85)),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    max_width: Val::Px(620.0),
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn((
                    TextSpan::new("斉射"),
                    para.clone(),
                    TextColor(Color::srgb_u8(255, 217, 138)),
                ));
                t.spawn((
                    TextSpan::new("で応戦、浸水したら「排水」(P)。"),
                    para.clone(),
                    TextColor(foam_a(0.85)),
                ));
            });
            // #shipSelect — 船カード3枚
            p.spawn(Node {
                column_gap: Val::Px(12.0),
                justify_content: JustifyContent::Center,
                flex_wrap: FlexWrap::Wrap,
                max_width: Val::Px(640.0),
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|row| {
                for (t, name, spec, desc) in SHIPS {
                    let is_sel = t == sel_type;
                    let (bg, border) = card_colors(is_sel);
                    row.spawn((
                        ShipCard(t),
                        Button,
                        Node {
                            width: Val::Px(190.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(6.0),
                            padding: UiRect::axes(Val::Px(11.0), Val::Px(15.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        bg,
                        border,
                        BorderRadius::all(Val::Px(14.0)),
                    ))
                    .with_children(|c| {
                        // 船名(選択時 brass)
                        c.spawn((
                            ShipCardName(t),
                            Text::new(name),
                            tf(&common, 16.0),
                            TextColor(if is_sel { brass() } else { foam() }),
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                        // .sc1 — 武装スペック
                        c.spawn((
                            Text::new(spec),
                            tf(&common, 11.0),
                            TextColor(brass()),
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                        // .sc2 — 解説
                        let mut f2 = tf(&common, 11.0);
                        f2.line_height = LineHeight::RelativeToFont(1.6);
                        c.spawn((
                            Text::new(desc),
                            f2,
                            TextColor(foam_a(0.6)),
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                    });
                }
            });
            // #statsChip — 戦績(あるときのみ)
            if stats.data.total_kills > 0 || stats.data.total_sinkings > 0 {
                p.spawn((
                    Text::new("通算撃沈 "),
                    tf(&common, 12.0),
                    TextColor(foam_a(0.65)),
                ))
                .with_children(|t| {
                    t.spawn((
                        TextSpan::new(format!("{}", stats.data.total_kills)),
                        tf(&common, 13.0),
                        TextColor(brass()),
                    ));
                    t.spawn((
                        TextSpan::new(" ・ 喪失 "),
                        tf(&common, 12.0),
                        TextColor(foam_a(0.65)),
                    ));
                    t.spawn((
                        TextSpan::new(format!("{}", stats.data.total_sinkings)),
                        tf(&common, 13.0),
                        TextColor(brass()),
                    ));
                });
            }
            // #startBtn — 出航
            p.spawn((
                StartButton,
                Button,
                Node {
                    margin: UiRect::top(Val::Px(8.0)),
                    padding: UiRect::axes(Val::Px(52.0), Val::Px(15.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(brass_a(0.12)),
                BorderColor(brass()),
                BorderRadius::all(Val::Px(99.0)),
            ))
            .with_children(|c| {
                c.spawn((
                    Text::new("出 航"),
                    tf(&common, 16.0),
                    TextColor(brass()),
                ));
            });
        });
}

pub fn despawn_intro(mut commands: Commands, query: Query<Entity, With<IntroRoot>>) {
    for e in query.iter() {
        commands.entity(e).despawn();
    }
}

/// イントロのインタラクション:カード選択(枠色変更)・出航(TS版 startVoyage)
#[allow(clippy::too_many_arguments)]
pub fn intro_interaction(
    cards: Query<(&Interaction, &ShipCard), Changed<Interaction>>,
    start: Query<&Interaction, (With<StartButton>, Changed<Interaction>)>,
    mut card_vis: Query<(&ShipCard, &mut BackgroundColor, &mut BorderColor)>,
    mut card_names: Query<(&ShipCardName, &mut TextColor)>,
    mut selected: ResMut<SelectedShip>,
    mut rebuild: ResMut<RebuildRequest>,
    mut ship: ResMut<PlayerShip>,
    mut gunnery: ResMut<Gunnery>,
    mut next: ResMut<NextState<GamePhase>>,
    mut stats: ResMut<GameStats>,
) {
    // --- カードのクリック・ホバー ---
    let mut selection_changed = false;
    let mut hover: Option<(ShipType, bool)> = None; // (対象, ホバー中か)
    for (interaction, card) in cards.iter() {
        match *interaction {
            Interaction::Pressed => {
                if selected.0 != card.0 {
                    selected.0 = card.0;
                }
                selection_changed = true;
            }
            Interaction::Hovered => hover = Some((card.0, true)),
            Interaction::None => hover = Some((card.0, false)),
        }
    }
    if selection_changed {
        // 選択枠の付け替え(App.css .shipCard.sel)
        for (card, mut bg, mut border) in card_vis.iter_mut() {
            let (b, bc) = card_colors(card.0 == selected.0);
            *bg = b;
            *border = bc;
        }
        for (name, mut color) in card_names.iter_mut() {
            *color = TextColor(if name.0 == selected.0 { brass() } else { foam() });
        }
    } else if let Some((t, hovered)) = hover {
        // 非選択カードのホバー(.shipCard:hover { border-color: rgba(brass,.6) })
        if t != selected.0 {
            for (card, _, mut border) in card_vis.iter_mut() {
                if card.0 == t {
                    *border = BorderColor(brass_a(if hovered { 0.6 } else { 0.3 }));
                }
            }
        }
    }

    // --- 出航(TS版 startVoyage) ---
    for interaction in start.iter() {
        if *interaction == Interaction::Pressed {
            let t = selected.0;
            // 船種が変わるときだけ組み替え(TS版: if (type !== ship.type) rebuildBoat(type))
            if t != ship.ship_type {
                rebuild.0 = Some(t);
            }
            gunnery.reload_l = 0.0;
            gunnery.reload_r = 0.0;
            ship.speed = 1.2; // 出航の初速
            // 設定の保存(last_ship)
            stats.settings.last_ship = Some(ship_type_to_str(t).to_string());
            persist::save_stats(&stats);
            next.set(GamePhase::Playing);
        }
    }
}

pub fn spawn_gameover(mut commands: Commands, common: Res<CommonAssets>, enemy: Res<Enemy>) {
    commands
        .spawn((
            GameOverRoot,
            GlobalZIndex(60),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(18.0),
                padding: UiRect::all(Val::Px(24.0)),
                ..default()
            },
            // radial-gradient(rgba(20,30,44,.94), rgba(4,8,14,.97)) の近似
            BackgroundColor(Color::srgba(12.0 / 255.0, 19.0 / 255.0, 29.0 / 255.0, 0.96)),
        ))
        .with_children(|p| {
            // .sub
            p.spawn((
                Text::new("T H E   S H I P   I S   L O S T"),
                tf(&common, 13.0),
                TextColor(brass()),
            ));
            // h1 — #ff9d7a
            p.spawn((
                Text::new("沈 没"),
                tf(&common, 56.0),
                TextColor(Color::srgb_u8(255, 157, 122)),
            ));
            // .rule
            p.spawn((
                Node {
                    width: Val::Px(54.0),
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(brass_a(0.6)),
            ));
            // 本文(今回の撃沈数)
            let mut para = tf(&common, 14.0);
            para.line_height = LineHeight::RelativeToFont(2.0);
            p.spawn((
                Text::new(format!(
                    "船は波に呑まれた——。今回の撃沈数:{}\n嵐ではヒールを20°以内に抑え、浸水したら排水を。",
                    enemy.kills
                )),
                para,
                TextColor(foam_a(0.85)),
                TextLayout::new_with_justify(JustifyText::Center),
                Node {
                    max_width: Val::Px(620.0),
                    ..default()
                },
            ));
            // #retryBtn — 再出航
            p.spawn((
                RetryButton,
                Button,
                Node {
                    margin: UiRect::top(Val::Px(8.0)),
                    padding: UiRect::axes(Val::Px(52.0), Val::Px(15.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(brass_a(0.12)),
                BorderColor(brass()),
                BorderRadius::all(Val::Px(99.0)),
            ))
            .with_children(|c| {
                c.spawn((
                    Text::new("再 出 航"),
                    tf(&common, 16.0),
                    TextColor(brass()),
                ));
            });
        });
}

pub fn despawn_gameover(mut commands: Commands, query: Query<Entity, With<GameOverRoot>>) {
    for e in query.iter() {
        commands.entity(e).despawn();
    }
}

/// 沈没イベント → GameOver遷移 + 戦績保存(TS版 sink())
pub fn handle_sink(
    mut events: EventReader<PlayerSank>,
    mut next: ResMut<NextState<GamePhase>>,
    mut stats: ResMut<GameStats>,
) {
    if events.is_empty() {
        return;
    }
    events.clear();
    stats.data.total_sinkings += 1;
    persist::save_stats(&stats);
    next.set(GamePhase::GameOver);
}

/// 再出航(TS版 resetGame)
#[allow(clippy::too_many_arguments)]
pub fn retry_interaction(
    retry: Query<&Interaction, (With<RetryButton>, Changed<Interaction>)>,
    mut ship: ResMut<PlayerShip>,
    mut world: ResMut<WorldState>,
    mut gunnery: ResMut<Gunnery>,
    mut enemy: ResMut<Enemy>,
    mut stats: ResMut<GameStats>,
    mut balls: Query<(&mut CannonBall, &mut Visibility), Without<EnemyRoot>>,
    mut enemy_vis: Query<&mut Visibility, (With<EnemyRoot>, Without<CannonBall>)>,
    mut next: ResMut<NextState<GamePhase>>,
) {
    for interaction in retry.iter() {
        if *interaction != Interaction::Pressed {
            continue;
        }
        // --- 船のリセット ---
        ship.speed = 1.2;
        ship.water = 0.0;
        ship.damage = 0.0;
        ship.heel = 0.0;
        ship.pitch = 0.0;
        ship.roll = 0.0;
        ship.pumping = false;
        if ship.def.sail {
            ship.trim = 0.5;
            ship.auto_trim = true;
        } else {
            ship.trim = 0.6;
            ship.auto_trim = false;
        }
        // --- 天候のリセット ---
        world.storminess = 0.2;
        world.target_storm = 0.18;
        world.storm_timer = 150.0;
        // --- 砲のリセット ---
        gunnery.reload_l = 0.0;
        gunnery.reload_r = 0.0;
        // --- 敵のリスポーン(TS版 respawnEnemy) ---
        let sign = if rand::random::<f32>() < 0.5 { 1.0 } else { -1.0 };
        let bearing = ship.heading + sign * (0.7 + rand::random::<f32>() * 0.9);
        let dist = 260.0 + rand::random::<f32>() * 80.0;
        enemy.x = ship.x + bearing.sin() * dist;
        enemy.z = ship.z + bearing.cos() * dist;
        enemy.heading = (ship.x - enemy.x).atan2(ship.z - enemy.z);
        enemy.damage = 0.0;
        enemy.speed = 3.0;
        enemy.reload = 7.0;
        enemy.state = EnemyState::Fight;
        enemy.sink_t = 0.0;
        enemy.kills = 0;
        stats.last_kills_seen = 0; // TS版 lastKills = 0
        for mut vis in enemy_vis.iter_mut() {
            *vis = Visibility::Inherited; // enemy.mesh.visible = true
        }
        // --- 砲弾の全消去 ---
        for (mut ball, mut vis) in balls.iter_mut() {
            ball.active = false;
            *vis = Visibility::Hidden;
        }
        next.set(GamePhase::Playing);
    }
}
