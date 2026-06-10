# 沖つ波 — Okitsunami

昼夜と天候の移ろう外洋を、ガレオン船・戦艦・漁船で航海するセーリングゲーム。
リアリティ重視:ゲルストナー波の海面、帆走極性(ノーゴーゾーン・トリム品質)、4点浮力、ヒールによる損傷、浸水と排水、敵船との砲撃戦を実装しています。

| 昼のガレオン | 夜間航行(ランタン点灯) | 戦艦 |
|---|---|---|
| ![昼のガレオン](docs/screenshot-noon.png) | ![夜間航行](docs/screenshot-night.png) | ![戦艦](docs/screenshot-battleship.png) |

## 3つの実装

| | Bevy版(本流) | Web技術版 | モバイル版(凍結) |
|---|---|---|---|
| 場所 | [`okitsunami-bevy/`](okitsunami-bevy/) | [`okitsunami/`](okitsunami/) | [`ocean-sailing.html`](ocean-sailing.html) |
| 技術 | Rust + Bevy 0.16(フルRust) | React + TypeScript + Three.js + Tauri 2 | 単一HTML + Three.js r128 |
| 対象 | ネイティブアプリ | macOS ネイティブ / ブラウザ | iPhone Safari |

Bevy版はWeb技術版の全システム(ゲルストナー波・昼夜/天候・3船種・物理・戦闘・DSP合成音・HUD)をフルRustに移植したものです。テクスチャは手続き生成、音はリアルタイムDSP合成、フォントはバイナリ埋め込みで、**実行ファイル1個で動きます**。

## 起動方法

要件: Rust(stable)/ macOS

```bash
# Bevy版(本流)
cd okitsunami-bevy
cargo run            # 起動(初回ビルドは数分)
cargo build --release  # 配布ビルド → target/release/okitsunami-bevy

# Web技術版
cd okitsunami
npm install
npm run tauri dev    # ネイティブウィンドウで起動
npm run dev          # ブラウザのみ → http://localhost:1420
```

モバイル版は `ocean-sailing.html` をSafariで開くだけです(ビルド不要・依存はCDNのThree.jsのみ)。

## 遊び方

船を選んで出航し、赤い旗の敵船を撃沈しながら荒海を生き延びます。

- **帆船(ガレオン)**: 風上38°には進めません。風を読んでトリムを合わせる(自動トリムあり)。嵐ではトリムを緩めてヒールを20°以内に
- **戦艦**: 重く曲がりにくいが頑丈。主砲塔2基が敵を自動追尾し、前砲/後砲を個別射撃
- **漁船**: 俊敏だが脆い。船首砲は舵で狙う

### PC操作

| 操作 | キー |
|---|---|
| 舵 | A / D(または ← / →、下部スライダー) |
| 帆・機関 | W / S(または ↑ / ↓、右レバー) |
| 斉射 | Q(左舷/前砲)・E(右舷/後砲) |
| 排水ポンプ | P(長押し) |
| ミュート | M |
| 見回し / ズーム | マウス左ドラッグ / ホイール |

### 世界

- 1日=実時間30分(夜は2.5倍速)。時刻で空・光・海の色が変わり、夜はランタンと月明かり
- 天候は快晴〜嵐まで推移。嵐では風18m/s超・高波・雷。海鳥は去り、波を被ると浸水します
- 穏やかな昼にはイルカの群れが並走することがあります

## 開発

```bash
cd okitsunami
npx tsc --noEmit         # 型チェック
npm run build            # フロントエンドのプロダクションビルド
node scripts/verify.mjs  # ヘッドレスChromeでの起動検証(npm run dev 起動中に実行)
```

アーキテクチャと開発上の注意(座標系の癖・波定義の単一ソース等)は [`CLAUDE.md`](CLAUDE.md) を参照してください。

- テクスチャはすべてCanvasで生成、効果音はすべてWebAudioで合成(アセットファイルゼロ)
- 波の定義は `okitsunami/src/game/waves.ts` が単一ソース。CPU(浮力・着弾)とGPU(海面シェーダー)の式はここから生成されます
- 設定・戦績はTauri(Rust)経由でアプリデータディレクトリにJSON保存されます

## 今後の候補

島と座礁・宝探し / 敵の拿捕(接舷戦) / 複数艦隊戦 / 帆の個別操作(縮帆) / 交易

## ライセンス

コードは [MIT License](LICENSE)。同梱フォント(Noto Sans JP)は [SIL OFL 1.1](okitsunami-bevy/assets/fonts/OFL.txt)、`okitsunami-bevy/vendor/` の swash 修正版は MIT/Apache-2.0(原ライセンス同梱)です。
