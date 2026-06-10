# 沖つ波 — 帆船・戦艦・漁船セーリングゲーム

リアリティ重視の海洋ゲーム(ユーザーの好み:「手を抜くことなく徹底的に」)。コメント・UI文言は日本語。

## 3つの実装

1. **`okitsunami-bevy/`(本流・フルRust版)** — Bevy 0.16。最も新しい実装。
2. **`okitsunami/`(Web技術版)** — React + TypeScript + Three.js r184 + Tauri 2。Bevy版の移植元として参照実装の役割も持つ。
3. **`ocean-sailing.html`(旧モバイル版・凍結)** — 単一HTML+Three.js r128。iPhone Safariで開くだけで遊べる。**原則変更しない**。

## Bevy版の起動・開発

```bash
cd okitsunami-bevy
cargo run                # 起動(初回ビルドは数分)
cargo run -- --verify    # 自動スクリーンショット検証(/tmp/okb-*.png に3枚保存して自己終了)
cargo check              # 変更後は必ず
cargo build --release    # 配布ビルド
```

### Bevy版の構造(TS版と同じモジュール分割)

- `core.rs` = 契約(リソース・コンポーネント・イベント)。**変更は慎重に**
- `waves.rs` = 波の単一ソース(CPU `sea_height` + `wave_wgsl()` でWGSL文字列生成)
- `ocean.rs`/`sky.rs` = カスタムMaterial(固定ハンドル+`Shader::from_wgsl`、specializeでcull無効)
- `ships/common.rs` の `extrude_hull` は THREE.ExtrudeGeometry 準拠(外向きマイター拡張+両端ベベルテーパー)
- 音は `audio/`(rodio直接・専用スレッド・BedParams のAtomicでパラメータ共有)
- フォントはバイナリ埋め込み(`textures.rs::FONT_BYTES`)。assets/ディレクトリは実行時不要
- **フォントは静的OTF必須**。可変フォント(NotoSansJP[wght])はcosmic-textのシェーピングで数字・欧文の字送りが崩れる(実証済み)

### Bevy版の追加地雷

- GLSL→WGSL: `smoothstep(a,b,x)` で a>b は未定義 → `1.0 - smoothstep(b,a,x)` に書き換える
- 環境光換算: TS強度1 ↔ AmbientLight.brightness 32000/(2.4π)。HemisphereLight相当は環境光の色に畳み込み済み(world.rs)
- THREEとBevyのプリミティブの向き差: TorusはXY面→XZ面、CylinderGeometry(r1,r2)=ConicalFrustum{top,bottom}
- `Mut<Text>` への同値再代入は再シェーピングを誘発 → 比較してから書く(hud.rsのset_text!参照)

## Web技術版(okitsunami/)の起動・ビルド

```bash
cd okitsunami
npm run tauri dev    # ネイティブウィンドウで起動(開発)
npm run dev          # ブラウザのみで起動(http://localhost:1420)
npm run tauri build  # 配布用 .app / .dmg を生成
npx tsc --noEmit     # 型チェック(変更後は必ず)
node scripts/verify.mjs  # ヘッドレスChromeで起動検証(要: npm run dev 起動中)
```

## PC版アーキテクチャ

```
src/
  game/
    context.ts      … 共有可変状態 G と ship(旧グローバル群)。window.__OKITSU__ でデバッグ可
    waves.ts        … ★波スペクトラムの単一ソース。seaHeight()(CPU)と WAVE_GLSL(GPU)を同一定数から生成
    wind.ts world.ts sky.ts ocean.ts lightning.ts rain.ts wildlife.ts trail.ts camera.ts
    ships/          … defs.ts(SHIP_DEFS)・galleon.ts・battleship.ts・fishing.ts・textures.ts(Canvas生成)
    physics/ship.ts … 帆走/機関・4点浮力・ヒール・損傷/浸水
    combat/combat.ts… 砲弾プール・斉射・敵AI
    fx/ audio/      … 飛沫・煙 / WebAudio合成
    post.ts         … EffectComposer(MSAA + UnrealBloom + OutputPass=ACES/sRGB)・品質設定
    game.ts         … オーケストレーター(初期化・メインループ・UI公開API)
  ui/               … React HUD(Compass/Gauges/Controls/Combat/Intro/GameOver)
  state/store.ts    … zustand(ゲーム→HUDは store 更新、HUD→ゲームは game.ts のAPI呼び出し)
  state/persist.ts  … Tauri invoke(Rust)で設定・戦績を永続化。非Tauri時は localStorage
src-tauri/src/lib.rs … Rust: load/save_settings・load/save_save(app_data_dir のJSON)
```

## ⚠️ 地雷(必読)

1. **波の定義は `waves.ts` だけを触る**。JS関数とGLSLチャンクは同一定数から生成されるので個別修正は不要(旧版にあった二重実装の地雷は解消済み)。
2. **座標系: heading増加 = 画面では左回り**。カメラは船の後方から+Z方向を見るため +X が画面左。
   - 舵入力は物理側で符号反転済み(`turnRate = -ship.rudder * ...`)
   - コンパスの針と風矢印はSVG rotateを負値で表示
   - **右舷ベクトル = (-cos h, sin h)**、左舷 = (cos h, -sin h)。砲撃方向で間違えやすい。
3. **船モデルの向き**: 全船とも「ローカル -Z が船首」。ワールド配置は `rotateY(heading + π)`。ローカルz=+aの点のワールド位置は `pos - forward*a`(forward=(sin h, cos h))。
4. 砲塔のワールド照準方位 = `ship.heading + turret.rotation.y`(後部砲塔は baseRot=π)。
5. `G.boatLampMats` / `G.lanternLight` は**夜間点灯システムが毎フレーム参照**。`rebuildBoat()` が必ずクリアしてから各ビルダーが再登録する。新しい発光部品を作ったら必ずpushする。
6. **リニアカラーワークフロー**。カスタムシェーダー(空・海)では直書きvec3を `srgb()` ヘルパーでリニア化し、末尾に `#include <tonemapping_fragment>` `#include <colorspace_fragment>`。uniformの色は `THREE.Color.setHex` が自動でリニア変換する。トーンマップはOutputPass(ACES)で一括適用。
7. PointLightは物理減衰(decay=2)なので旧版より強い intensity が必要(ランタンは `world.ts` で `lampGlow*14`)。
8. Three.js r184: `PCFSoftShadowMap` は非推奨 → `PCFShadowMap` を使用。CapsuleGeometry等は使用可。

## ゲームバランスの要点(旧版から不変)

- ヒール20°超で損傷蓄積(嵐+全トリムで超える設計。縮帆=トリムを緩めるのが対処)
- 敵HP: ガレオン弾0.14×8発 / 戦艦砲塔弾0.30×2連装 / 漁船0.13
- 被弾: damage+0.055×armor, water+0.030×armor(戦艦armor=0.32、漁船=1.7)
- 機関加速: 戦艦は全速21ktまで約20秒(massK=0.12)、漁船は約5秒
- PC版: 1日=1800秒・開始13:30・夜は2.5倍速で経過(旧HTML版は1日=600秒・開始16:12)

## PC操作

A/D(←/→)=舵、W/S(↑/↓)=トリム/スロットル、Q/E=斉射、P=排水、M=ミュート。
マウス左ドラッグ=見回し(離すと復帰)、ホイール=ズーム。

## 今後の候補(ユーザーと合意済みのアイデア)

島と座礁・宝探し / 敵の拿捕(接舷戦) / 複数艦隊戦 / 帆の個別操作(縮帆) / 交易
