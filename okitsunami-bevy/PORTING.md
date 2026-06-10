# Bevy移植 実装エージェント向け共通ガイド

## 大前提

- **Bevy 0.16 固定**。0.17+のAPI(`Text::new`の変更等)は使わない。不明なAPIは
  `~/.cargo/registry/src/*/bevy-0.16*/` 配下のソース、または docs.rs/bevy/0.16 を確認する。
- 担当ファイル(スタブの `todo!()` を実装)**以外は変更禁止**。core.rs / util.rs / waves.rs /
  ocean.rs / common.rs / main.rs のシグネチャ・型は契約。変更が必要だと思ったら notes で報告。
  ※システム関数の**引数(クエリ構成等)だけは実装の都合で変更してよい**(main.rsの登録と
  矛盾しない範囲で。リソース・コンポーネント型の定義変更は不可)
- コメント・文言は日本語。TS版のコメントもできるだけ移植する。
- TS版のロジック・係数は**忠実に移植**する(勝手なバランス調整をしない)。

## 原典(TS版)の場所

`okitsunami/src/game/` 配下。担当モジュールの欄に記載のファイルを必ず読むこと。
共通で `okitsunami/src/game/context.ts`(状態の形)も一読推奨。

## 座標系の地雷(必読)

1. heading増加=画面では左回り。forward = (sin h, 0, cos h)
2. **右舷ベクトル = (-cos h, 0, sin h)**、左舷 = (cos h, 0, -sin h)。砲撃方向で間違えやすい
3. 船モデルはローカル -Z が船首。姿勢は
   `Quat::from_rotation_y(h+π) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll)`
4. 砲塔のワールド照準方位 = ship.heading + turret.rot(後部砲塔は base_rot=π)

## WGSL移植の注意(sky担当)

- GLSL `smoothstep(a,b,x)` で a>b の箇所はWGSLでは未定義 → `1.0 - smoothstep(b,a,x)` に書き換え
- 直書き色は `srgb()`(pow 2.2)でリニア化。uniform色はRust側でリニア変換済み
- ocean.rs / waves.rs の wave_wgsl() がリファレンスパターン

## ビルド確認

```bash
cd okitsunami-bevy
CARGO_TARGET_DIR=/tmp/okb-target cargo check 2>&1 | tail -30
```

- 共有ターゲットディレクトリ(/tmp/okb-target)を必ず使う(依存の再コンパイル回避)
- 他モジュールは todo!() のままなので、自分のファイル起因のエラーのみ修正する
- `cargo run` は不可(全モジュール完成まで起動しない)

## 完了時

1. `cargo check` が通ること(警告は許容、エラー0)
2. 担当ファイルを `/tmp/okb-drop/` にコピーする
   (例: `cp src/sky.rs /tmp/okb-drop/sky.rs`、ships配下は `ships__galleon.rs` のように `__` 区切り)
3. 構造化出力で {files, notes} を返す
