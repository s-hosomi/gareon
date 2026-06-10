# 沖つ波 — Okitsunami

昼夜と天候の移ろう外洋を、ガレオン船・戦艦・漁船で航海するセーリングゲーム。

リアリティ重視の海洋シミュレーション:ゲルストナー波の海面、帆走極性(ノーゴーゾーン・トリム品質)、4点浮力による波乗り、ヒールによる損傷、浸水と排水、黒い私掠船との砲撃戦・体当たり戦を実装しています。テクスチャは全て手続き生成、効果音は全てリアルタイムDSP合成 — 画像・音声アセットはひとつもありません。

| 昼のガレオン | 夜間航行 | 黒い私掠船との遭遇 |
|---|---|---|
| ![昼のガレオン](docs/screenshot-bevy-noon.png) | ![夜間航行](docs/screenshot-bevy-night.png) | ![私掠船](docs/screenshot-bevy-enemy.png) |

| 戦艦 | 漁船 |
|---|---|
| ![戦艦](docs/screenshot-bevy-battleship.png) | ![漁船](docs/screenshot-bevy-fishing.png) |

## 遊び方

船を選んで出航し、赤い旗の敵船を撃沈しながら荒海を生き延びます。

| 船 | 特徴 |
|---|---|
| **ガレオン船** | 帆走。風上38°には進めない。風を読んでトリムを合わせる(自動トリムあり)。嵐ではトリムを緩めてヒールを20°以内に抑えること |
| **戦艦** | 機関。重く曲がりにくいが頑丈。主砲塔2基が敵を自動追尾し、前砲/後砲を個別射撃。体当たりも強い |
| **漁船** | 機関。俊敏だが脆い。船首砲は舵で狙う |

### 操作

| 操作 | キー |
|---|---|
| 舵 | A / D(または ← / →、下部スライダー) |
| 帆・機関 | W / S(または ↑ / ↓、右レバー) |
| 斉射 | Q(左舷/前砲)・E(右舷/後砲) |
| 排水ポンプ | P(長押し) |
| ミュート | M |
| 見回し / ズーム | マウス左ドラッグ / ホイール |

### 世界

- 1日=実時間30分(夜は2.5倍速)。時刻で空・光・海の色が変わり、夜はランタンと月明かりが灯る
- 天候は快晴〜嵐まで推移。嵐では風18m/s超・高波・雷。波を被ると浸水する
- 敵船は風位を読んで並走し、舷側を向けて斉射してくる。ぶつかれば双方に衝角ダメージ
- 穏やかな昼にはイルカの群れが並走することがある

## 起動方法

### Bevy版(本流・フルRust)

要件: [Rust](https://rustup.rs/)(stable)。macOSで動作確認済み。

```bash
cd okitsunami-bevy
cargo run                # 起動(初回ビルドは数分)
cargo build --release    # 配布ビルド → target/release/okitsunami-bevy
```

フォントもバイナリに埋め込まれるため、**実行ファイル1個で動きます**。

### その他の実装

| | 場所 | 技術 | 起動 |
|---|---|---|---|
| Web技術版 | [`okitsunami/`](okitsunami/) | React + TypeScript + Three.js + Tauri 2 | `npm install && npm run tauri dev`(ブラウザのみは `npm run dev`) |
| モバイル版(凍結) | [`ocean-sailing.html`](ocean-sailing.html) | 単一HTML + Three.js r128 | SafariでHTMLを開くだけ |

Bevy版はWeb技術版の全システムをフルRustに移植した最新実装です。Web技術版は移植元の参照実装として、モバイル版は原点の単一ファイル版として残しています。

## 技術ハイライト

- **波のCPU/GPU単一ソース** — 波スペクトラム(8成分+高調波)の定数定義から、浮力計算用のRust関数と海面シェーダーのWGSLを同時生成。船が波に埋まらない
- **手続き生成テクスチャ** — 板張り・鋼板・帆布・大漁旗・船名・コンパス文字盤まで全て実行時にコードで描画
- **DSP合成サウンド** — 風(バンドパスノイズ)・波・雨・船のきしみ・雷・砲声・機関音(漁船はポンポン船)をrodio上で直接合成
- **帆走物理** — 真風角→推進効率のポーラー、トリム品質、ヒールの風速2乗則、ノーゴーゾーン38°
- 開発の詳細・座標系の注意点は [`CLAUDE.md`](CLAUDE.md) を参照

### 開発コマンド

```bash
# Bevy版
cd okitsunami-bevy
cargo check                # 型チェック
cargo test                 # ユニットテスト(衝突など)
cargo run -- --verify      # 自動スクリーンショット検証(/tmp/okb-*.png に6枚保存して終了)

# Web技術版
cd okitsunami
npx tsc --noEmit           # 型チェック
node scripts/verify.mjs    # ヘッドレスChrome検証(npm run dev 起動中に実行)
```

## 今後の候補

島と座礁・宝探し / 敵の拿捕(接舷戦) / 複数艦隊戦 / 帆の個別操作(縮帆) / 交易

## ライセンス

- コード: [MIT License](LICENSE)
- 同梱フォント Noto Sans JP: [SIL Open Font License 1.1](okitsunami-bevy/assets/fonts/OFL.txt)(© Adobe, Noto is a trademark of Google LLC)
- [`okitsunami-bevy/vendor/`](okitsunami-bevy/vendor/) の swash 修正版: MIT OR Apache-2.0(原ライセンス同梱。フォントラスタライザのキャッシュバグ修正のためのベンダリング)
