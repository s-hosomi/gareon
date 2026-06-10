//! Canvas生成テクスチャ群のRust移植(imageクレートで手続き生成)
//! TS版 ships/textures.ts に対応(アセットファイルゼロの方針を維持)。
//! 軍艦旗はTS版では battleship.ts 内のインラインCanvas、ソフト円は fx/spray.ts・fx/smoke.ts、
//! コンパス文字盤・針・風矢印は ui/Compass.tsx のSVGデザインをここで画像化する。
#![allow(dead_code)]

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use bevy::image::{Image, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::{Rgba, RgbaImage};
use imageproc::drawing::{draw_text_mut, text_size};
use rand::Rng;

/// 日本語フォント(大漁旗・船名テクスチャ用)
pub const FONT_BYTES: &[u8] = include_bytes!("../../assets/fonts/NotoSansJP-Regular.ttf");

/// image::RgbaImage → Bevy Image(sRGB)。repeat=trueでリピートサンプラー
pub fn to_bevy_image(img: &RgbaImage, repeat: bool) -> Image {
    let mut bevy_img = Image::new(
        Extent3d {
            width: img.width(),
            height: img.height(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        img.as_raw().clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    if repeat {
        bevy_img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: bevy::image::ImageAddressMode::Repeat,
            address_mode_v: bevy::image::ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
    } else {
        bevy_img.sampler = ImageSampler::linear();
    }
    bevy_img
}

/// 矩形塗り(アルファ合成つき)
pub fn fill_rect(img: &mut RgbaImage, x: i32, y: i32, w: i32, h: i32, color: Rgba<u8>) {
    let (iw, ih) = (img.width() as i32, img.height() as i32);
    let a = color.0[3] as f32 / 255.0;
    for py in y.max(0)..(y + h).min(ih) {
        for px in x.max(0)..(x + w).min(iw) {
            let dst = img.get_pixel_mut(px as u32, py as u32);
            for c in 0..3 {
                dst.0[c] = (color.0[c] as f32 * a + dst.0[c] as f32 * (1.0 - a)) as u8;
            }
            dst.0[3] = 255;
        }
    }
}

/* ==== Canvas 2D 相当の描画ヘルパー(アンチエイリアス・straightアルファのsrc-over合成) ==== */

/// 描画色。rgb は 0-255、a は 0-1(Canvasの rgba() と同じ感覚で使う)
#[derive(Clone, Copy)]
struct Col {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

fn c8(r: u8, g: u8, b: u8, a: f32) -> Col {
    Col { r: r as f32, g: g as f32, b: b as f32, a }
}

fn hex(rgb: u32) -> Col {
    c8(((rgb >> 16) & 0xff) as u8, ((rgb >> 8) & 0xff) as u8, (rgb & 0xff) as u8, 1.0)
}

fn lerp_col(a: Col, b: Col, t: f32) -> Col {
    Col {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// 1ピクセルのsrc-over合成(cov=カバレッジ0-1)。透明背景でも正しいアルファになる
fn px_over(img: &mut RgbaImage, x: i32, y: i32, col: Col, cov: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
        return;
    }
    let sa = (col.a * cov).clamp(0.0, 1.0);
    if sa <= 0.0 {
        return;
    }
    let p = img.get_pixel_mut(x as u32, y as u32);
    let da = p.0[3] as f32 / 255.0;
    let oa = sa + da * (1.0 - sa);
    if oa <= 0.0 {
        return;
    }
    let blend = |sc: f32, dc: u8| -> u8 {
        ((sc * sa + dc as f32 * da * (1.0 - sa)) / oa).round().clamp(0.0, 255.0) as u8
    };
    p.0[0] = blend(col.r, p.0[0]);
    p.0[1] = blend(col.g, p.0[1]);
    p.0[2] = blend(col.b, p.0[2]);
    p.0[3] = (oa * 255.0).round().clamp(0.0, 255.0) as u8;
}

/// 矩形塗り(浮動小数座標可・端は被覆率でアンチエイリアス)
fn rect_over(img: &mut RgbaImage, x: f32, y: f32, w: f32, h: f32, col: Col) {
    let (x1, y1) = (x + w, y + h);
    for py in y.floor() as i32..y1.ceil() as i32 {
        let covy = ((py as f32 + 1.0).min(y1) - (py as f32).max(y)).clamp(0.0, 1.0);
        if covy <= 0.0 {
            continue;
        }
        for px in x.floor() as i32..x1.ceil() as i32 {
            let covx = ((px as f32 + 1.0).min(x1) - (px as f32).max(x)).clamp(0.0, 1.0);
            if covx > 0.0 {
                px_over(img, px, py, col, covx * covy);
            }
        }
    }
}

/// 縦方向リニアグラデーション矩形(CanvasのcreateLinearGradient(0,y,0,y+h)+fillRect相当)
fn v_grad_rect(img: &mut RgbaImage, x: f32, y: f32, w: f32, h: f32, stops: &[(f32, Col)]) {
    let x1 = x + w;
    for py in y.floor() as i32..(y + h).ceil() as i32 {
        let covy = ((py as f32 + 1.0).min(y + h) - (py as f32).max(y)).clamp(0.0, 1.0);
        if covy <= 0.0 {
            continue;
        }
        let t = (((py as f32 + 0.5) - y) / h).clamp(0.0, 1.0);
        // ストップ間を補間
        let mut col = stops[0].1;
        for i in 0..stops.len() - 1 {
            let (t0, c0) = stops[i];
            let (t1, c1) = stops[i + 1];
            if t >= t0 && t <= t1 {
                col = lerp_col(c0, c1, if t1 > t0 { (t - t0) / (t1 - t0) } else { 0.0 });
            }
        }
        if t >= stops[stops.len() - 1].0 {
            col = stops[stops.len() - 1].1;
        }
        for px in x.floor() as i32..x1.ceil() as i32 {
            let covx = ((px as f32 + 1.0).min(x1) - (px as f32).max(x)).clamp(0.0, 1.0);
            if covx > 0.0 {
                px_over(img, px, py, col, covx * covy);
            }
        }
    }
}

/// 円塗り(1pxスムーズ縁)
fn fill_circle(img: &mut RgbaImage, cx: f32, cy: f32, rad: f32, col: Col) {
    let (x0, x1) = ((cx - rad - 1.0).floor() as i32, (cx + rad + 1.0).ceil() as i32);
    let (y0, y1) = ((cy - rad - 1.0).floor() as i32, (cy + rad + 1.0).ceil() as i32);
    for py in y0..y1 {
        for px in x0..x1 {
            let d = ((px as f32 + 0.5 - cx).powi(2) + (py as f32 + 0.5 - cy).powi(2)).sqrt();
            let cov = (rad + 0.5 - d).clamp(0.0, 1.0);
            if cov > 0.0 {
                px_over(img, px, py, col, cov);
            }
        }
    }
}

/// 円ストローク(線幅lw、1pxスムーズ縁)
fn stroke_circle(img: &mut RgbaImage, cx: f32, cy: f32, rad: f32, lw: f32, col: Col) {
    let r_out = rad + lw / 2.0 + 1.0;
    let (x0, x1) = ((cx - r_out).floor() as i32, (cx + r_out).ceil() as i32);
    let (y0, y1) = ((cy - r_out).floor() as i32, (cy + r_out).ceil() as i32);
    for py in y0..y1 {
        for px in x0..x1 {
            let d = ((px as f32 + 0.5 - cx).powi(2) + (py as f32 + 0.5 - cy).powi(2)).sqrt();
            let cov = (lw / 2.0 + 0.5 - (d - rad).abs()).clamp(0.0, 1.0);
            if cov > 0.0 {
                px_over(img, px, py, col, cov);
            }
        }
    }
}

/// 回転つき楕円塗り(Canvasのellipse+fill相当)
fn fill_ellipse(img: &mut RgbaImage, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, col: Col) {
    let ext = rx.max(ry) + 1.0;
    let (s, c) = rot.sin_cos();
    let edge = rx.min(ry); // 縁の勾配近似用
    for py in (cy - ext).floor() as i32..(cy + ext).ceil() as i32 {
        for px in (cx - ext).floor() as i32..(cx + ext).ceil() as i32 {
            let dx = px as f32 + 0.5 - cx;
            let dy = py as f32 + 0.5 - cy;
            // 楕円ローカル座標へ逆回転
            let u = dx * c + dy * s;
            let v = -dx * s + dy * c;
            let q = ((u / rx).powi(2) + (v / ry).powi(2)).sqrt();
            let cov = ((1.0 - q) * edge + 0.5).clamp(0.0, 1.0);
            if cov > 0.0 {
                px_over(img, px, py, col, cov);
            }
        }
    }
}

/// 太い線分。round_cap=trueでlineCap:"round"、falseでbutt
fn thick_line(img: &mut RgbaImage, x1: f32, y1: f32, x2: f32, y2: f32, lw: f32, col: Col, round_cap: bool) {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let pad = lw / 2.0 + 1.0;
    let (bx0, bx1) = (x1.min(x2) - pad, x1.max(x2) + pad);
    let (by0, by1) = (y1.min(y2) - pad, y1.max(y2) + pad);
    for py in by0.floor() as i32..by1.ceil() as i32 {
        for px in bx0.floor() as i32..bx1.ceil() as i32 {
            let cx = px as f32 + 0.5;
            let cy = py as f32 + 0.5;
            let t = ((cx - x1) * dx + (cy - y1) * dy) / (len * len);
            let cov = if round_cap {
                let tc = t.clamp(0.0, 1.0);
                let d = ((cx - (x1 + dx * tc)).powi(2) + (cy - (y1 + dy * tc)).powi(2)).sqrt();
                (lw / 2.0 + 0.5 - d).clamp(0.0, 1.0)
            } else {
                let d_perp = ((cx - x1) * (-dy) + (cy - y1) * dx).abs() / len;
                let along = t.min(1.0 - t) * len; // 端からの距離(負=外)
                (lw / 2.0 + 0.5 - d_perp).clamp(0.0, 1.0) * (along + 0.5).clamp(0.0, 1.0)
            };
            if cov > 0.0 {
                px_over(img, px, py, col, cov);
            }
        }
    }
}

/// 折れ線(各セグメントroundキャップで接合)
fn polyline(img: &mut RgbaImage, pts: &[(f32, f32)], lw: f32, col: Col) {
    for w in pts.windows(2) {
        thick_line(img, w[0].0, w[0].1, w[1].0, w[1].1, lw, col, true);
    }
}

/// 矩形ストローク(Canvas strokeRect相当:パス中心に線幅lw)
fn stroke_rect(img: &mut RgbaImage, x: f32, y: f32, w: f32, h: f32, lw: f32, col: Col) {
    let hw = lw / 2.0;
    rect_over(img, x - hw, y - hw, w + lw, lw, col); // 上
    rect_over(img, x - hw, y + h - hw, w + lw, lw, col); // 下
    rect_over(img, x - hw, y + hw, lw, h - lw, col); // 左
    rect_over(img, x + w - hw, y + hw, lw, h - lw, col); // 右
}

/// 多角形塗り(偶奇規則、4x4スーパーサンプリング)
fn fill_polygon(img: &mut RgbaImage, pts: &[(f32, f32)], col: Col) {
    let bx0 = pts.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let bx1 = pts.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let by0 = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let by1 = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    let inside = |sx: f32, sy: f32| -> bool {
        let mut odd = false;
        let n = pts.len();
        for i in 0..n {
            let (x1, y1) = pts[i];
            let (x2, y2) = pts[(i + 1) % n];
            if (y1 > sy) != (y2 > sy) {
                let xt = x1 + (sy - y1) / (y2 - y1) * (x2 - x1);
                if sx < xt {
                    odd = !odd;
                }
            }
        }
        odd
    };
    for py in by0.floor() as i32..by1.ceil() as i32 {
        for px in bx0.floor() as i32..bx1.ceil() as i32 {
            let mut hit = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    if inside(px as f32 + (sx as f32 + 0.5) / 4.0, py as f32 + (sy as f32 + 0.5) / 4.0) {
                        hit += 1;
                    }
                }
            }
            if hit > 0 {
                px_over(img, px, py, col, hit as f32 / 16.0);
            }
        }
    }
}

/// 多角形の輪郭ストローク(閉路、roundジョイン)
fn stroke_polygon(img: &mut RgbaImage, pts: &[(f32, f32)], lw: f32, col: Col) {
    let n = pts.len();
    for i in 0..n {
        let (x1, y1) = pts[i];
        let (x2, y2) = pts[(i + 1) % n];
        thick_line(img, x1, y1, x2, y2, lw, col, true);
    }
}

/* ==== 文字描画ヘルパー(Canvasのfont px = em高さに合わせる) ==== */

fn load_font() -> FontRef<'static> {
    FontRef::try_from_slice(FONT_BYTES).expect("NotoSansJPフォントの読み込みに失敗")
}

/// Canvasの「NNpx」(em高さ)に相当するab_glyphのPxScaleへ変換
/// (ab_glyphのPxScaleは ascent-descent 高さ基準なので units_per_em で補正)
fn px_scale(font: &FontRef, size_px: f32) -> PxScale {
    let upm = font.units_per_em().unwrap_or(1000.0);
    PxScale::from(size_px * font.height_unscaled() / upm)
}

/// textBaseline:"alphabetic"(Canvas既定)相当。baseline_y にベースラインを置く
fn draw_text_baseline(img: &mut RgbaImage, col: Rgba<u8>, x: f32, baseline_y: f32, size_px: f32, font: &FontRef, text: &str) {
    let scale = px_scale(font, size_px);
    let ascent = font.as_scaled(scale).ascent();
    draw_text_mut(img, col, x.round() as i32, (baseline_y - ascent).round() as i32, scale, font, text);
}

/// textBaseline:"middle" 相当。em矩形の中心を center_y に置く
fn draw_text_middle(img: &mut RgbaImage, col: Rgba<u8>, x: f32, center_y: f32, size_px: f32, font: &FontRef, text: &str) {
    let scale = px_scale(font, size_px);
    let sf = font.as_scaled(scale);
    // 中心 = ベースライン + (descent + ascent)/2 の逆算(descentは負)
    let baseline = center_y + (sf.ascent() + sf.descent()) / 2.0;
    draw_text_mut(img, col, x.round() as i32, (baseline - sf.ascent()).round() as i32, scale, font, text);
}

/// textAlign:"center" + textBaseline:"middle" 相当
fn draw_text_centered(img: &mut RgbaImage, col: Rgba<u8>, cx: f32, center_y: f32, size_px: f32, font: &FontRef, text: &str) {
    let scale = px_scale(font, size_px);
    let (w, _) = text_size(scale, font, text);
    draw_text_middle(img, col, cx - w as f32 / 2.0, center_y, size_px, font, text);
}

/* ---- 以下、TS版と同名のテクスチャ生成(戻り値はBevy Image) ---- */

/// 鋼板(戦艦):継ぎ目・リベット・舷窓・錆だれ。1024x512(論理512x256をscale2で高解像度化)
pub fn make_steel_texture(portholes: bool) -> Image {
    const S: f32 = 2.0;
    let mut img = RgbaImage::new(1024, 512);
    let mut rng = rand::thread_rng();
    // 下地の縦グラデーション
    v_grad_rect(
        &mut img,
        0.0, 0.0, 512.0 * S, 256.0 * S,
        &[
            (0.0, hex(0x878d93)),
            (0.6, hex(0x7c8288)),
            (1.0, hex(0x6e747a)),
        ],
    );
    // 横の継ぎ目とリベット
    let mut y = 0.0;
    while y < 256.0 {
        rect_over(&mut img, 0.0, y * S, 512.0 * S, 2.0 * S, c8(38, 42, 47, 0.32));
        let mut x = 6.0;
        while x < 512.0 {
            rect_over(&mut img, x * S, (y + 5.0) * S, 2.0 * S, 2.0 * S, c8(46, 50, 55, 0.55));
            x += 16.0;
        }
        y += 30.0;
    }
    // 縦の継ぎ目
    let mut x = 0.0;
    while x < 512.0 {
        rect_over(&mut img, x * S, 0.0, 2.0 * S, 256.0 * S, c8(40, 44, 49, 0.22));
        x += 86.0;
    }
    if portholes {
        // 舷窓列
        let mut x = 18.0;
        while x < 512.0 {
            fill_circle(&mut img, x * S, 70.0 * S, 5.5 * S, hex(0x23282d));
            stroke_circle(&mut img, x * S, 70.0 * S, 6.5 * S, 1.6 * S, c8(180, 186, 192, 0.7));
            x += 34.0;
        }
    }
    for _ in 0..26 {
        // 錆だれ
        let x = rng.gen::<f32>() * 512.0;
        let y = rng.gen::<f32>() * 180.0;
        let h = 14.0 + rng.gen::<f32>() * 46.0;
        let w = 2.5 + rng.gen::<f32>() * 3.0;
        v_grad_rect(
            &mut img,
            x * S, y * S, w * S, h * S,
            &[(0.0, c8(112, 76, 48, 0.25)), (1.0, c8(112, 76, 48, 0.0))],
        );
    }
    to_bevy_image(&img, true)
}

/// FRP船体(漁船):白地に汚れと水垢。512x256(論理256x128をscale2)
pub fn make_frp_texture() -> Image {
    const S: f32 = 2.0;
    let mut img = RgbaImage::from_pixel(512, 256, Rgba([0xec, 0xea, 0xe2, 255]));
    let mut rng = rand::thread_rng();
    for _ in 0..30 {
        // 水垢の縦だれ
        let x = rng.gen::<f32>() * 256.0;
        let y = 40.0 + rng.gen::<f32>() * 80.0;
        let h = 8.0 + rng.gen::<f32>() * 36.0;
        let w = 1.5 + rng.gen::<f32>() * 2.5;
        v_grad_rect(
            &mut img,
            x * S, y * S, w * S, h * S,
            &[(0.0, c8(120, 116, 100, 0.16)), (1.0, c8(120, 116, 100, 0.0))],
        );
    }
    // 喫水線付近のうっすらした汚れ帯
    rect_over(&mut img, 0.0, 100.0 * S, 256.0 * S, 28.0 * S, c8(90, 110, 100, 0.10));
    to_bevy_image(&img, true)
}

/// 窓列(夜に灯る)。128x32。dark: 下地色(省略時 #3a4046)
pub fn make_window_strip(n: u32, dark: Option<[u8; 3]>) -> Image {
    let bg = dark.unwrap_or([0x3a, 0x40, 0x46]);
    let mut img = RgbaImage::from_pixel(128, 32, Rgba([bg[0], bg[1], bg[2], 255]));
    let mut rng = rand::thread_rng();
    let w = 128.0 / n as f32;
    for i in 0..n {
        // 85%は灯り、残りは消灯した窓
        let col = if rng.gen::<f32>() < 0.85 { hex(0xffd98a) } else { hex(0x5a4a2a) };
        rect_over(&mut img, i as f32 * w + 3.0, 7.0, w - 6.0, 18.0, col);
        stroke_rect(&mut img, i as f32 * w + 3.0, 7.0, w - 6.0, 18.0, 2.0, hex(0x22262a));
    }
    to_bevy_image(&img, false)
}

/// 船名プレート(透明背景に紺色文字)。256x64
pub fn make_boat_name(txt: &str) -> Image {
    // 透明背景でも縁のAAが黒ずまないよう、文字色RGB+α0で下塗りしておく
    let mut img = RgbaImage::from_pixel(256, 64, Rgba([0x1a, 0x3a, 0x6e, 0]));
    let font = load_font();
    // TS版: font "900 36px serif", textBaseline middle, fillText(txt, 8, 26)
    draw_text_middle(&mut img, Rgba([0x1a, 0x3a, 0x6e, 255]), 8.0, 26.0, 36.0, &font, txt);
    to_bevy_image(&img, false)
}

/// 大漁旗。256x160
pub fn make_tairyo_bata() -> Image {
    let mut img = RgbaImage::from_pixel(256, 160, Rgba([0xe8, 0x44, 0x3a, 255]));
    // 左下隅(0,160)から放射する黄色い旭光(9本、扇形)
    let ray = hex(0xffd23e);
    for py in 0..160i32 {
        for px in 0..256i32 {
            // 2x2スーパーサンプリングで扇の縁を滑らかに
            let mut hit = 0;
            for sy in 0..2 {
                for sx in 0..2 {
                    let dx = px as f32 + (sx as f32 + 0.5) / 2.0;
                    let dy = (py as f32 + (sy as f32 + 0.5) / 2.0) - 160.0;
                    if (dx * dx + dy * dy).sqrt() > 300.0 {
                        continue;
                    }
                    let ang = dy.atan2(dx); // Canvas座標系(y下向き)の角度
                    for i in 0..9 {
                        let a1 = -std::f32::consts::FRAC_PI_2 + i as f32 * 0.34;
                        let a2 = a1 + 0.17;
                        if ang >= a1 && ang <= a2 {
                            hit += 1;
                            break;
                        }
                    }
                }
            }
            if hit > 0 {
                px_over(&mut img, px, py, ray, hit as f32 / 4.0);
            }
        }
    }
    // 下部の青い波(折れ線の下を塗りつぶし)
    let wave_y = |x: f32| -> f32 {
        // TS版は16px間隔のlineToなので線形補間で再現
        let x = x.clamp(0.0, 256.0);
        let i = (x / 16.0).floor().min(15.0);
        let x0 = i * 16.0;
        let y0 = 130.0 + (x0 * 0.1).sin() * 10.0;
        let y1 = 130.0 + ((x0 + 16.0) * 0.1).sin() * 10.0;
        y0 + (y1 - y0) * ((x - x0) / 16.0)
    };
    let blue = hex(0x1a5fa8);
    for px in 0..256i32 {
        let yb = wave_y(px as f32 + 0.5);
        for py in 0..160i32 {
            let cov = ((py as f32 + 1.0) - yb).clamp(0.0, 1.0);
            if cov > 0.0 {
                px_over(&mut img, px, py, blue, cov);
            }
        }
    }
    // 波頭の白い線(8px間隔の折れ線)
    let mut pts = Vec::new();
    let mut x = 0.0f32;
    while x <= 256.0 {
        pts.push((x, 132.0 + (x * 0.1).sin() * 10.0));
        x += 8.0;
    }
    polyline(&mut img, &pts, 3.0, hex(0xffffff));
    // 鯛(白フチ+赤身+尾びれ+目)
    fill_ellipse(&mut img, 190.0, 70.0, 38.0, 22.0, -0.2, hex(0xffffff));
    fill_polygon(&mut img, &[(222.0, 60.0), (244.0, 46.0), (244.0, 88.0), (220.0, 80.0)], hex(0xffffff));
    fill_ellipse(&mut img, 190.0, 70.0, 32.0, 17.0, -0.2, hex(0xe8443a));
    fill_circle(&mut img, 165.0, 64.0, 3.5, hex(0x1a1a1a));
    // 「大漁」の文字(白フチ取り=8方向+16方向オフセット描画で再現)
    let font = load_font();
    let white = Rgba([255u8, 255, 255, 255]);
    for r in [4.0f32, 3.0, 2.0, 1.0] {
        let n = (r as usize) * 4;
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            draw_text_baseline(&mut img, white, 18.0 + a.cos() * r, 86.0 + a.sin() * r, 64.0, &font, "大漁");
        }
    }
    draw_text_baseline(&mut img, Rgba([0x1a, 0x1a, 0x1a, 255]), 18.0, 86.0, 64.0, &font, "大漁");
    to_bevy_image(&img, false)
}

/// 網。64x64
pub fn make_net_texture() -> Image {
    let mut img = RgbaImage::from_pixel(64, 64, Rgba([0x3f, 0x5a, 0x3a, 255]));
    let dark = c8(20, 30, 18, 0.8);
    let mut i = -64.0f32;
    while i < 64.0 {
        thick_line(&mut img, i, 0.0, i + 64.0, 64.0, 1.5, dark, false);
        thick_line(&mut img, i + 64.0, 0.0, i, 64.0, 1.5, dark, false);
        i += 8.0;
    }
    to_bevy_image(&img, true)
}

/// 板張り(船体/甲板)。512x512(論理256x256をscale2で高解像度化)
pub fn make_plank_texture(is_deck: bool) -> Image {
    const S: f32 = 2.0;
    let base = if is_deck { 0xa88a64 } else { 0x7d5f3e };
    let bc = hex(base);
    let mut img = RgbaImage::from_pixel(512, 512, Rgba([bc.r as u8, bc.g as u8, bc.b as u8, 255]));
    let mut rng = rand::thread_rng();
    let plank_h = 22.0f32;
    let mut y = 0.0f32;
    while y < 256.0 {
        // 板ごとの色むら
        let tone = (rng.gen::<f32>() - 0.5) * 26.0;
        let overlay = if tone > 0.0 {
            c8(255, 230, 180, tone.abs() / 255.0)
        } else {
            c8(0, 0, 0, tone.abs() / 255.0)
        };
        rect_over(&mut img, 0.0, y * S, 256.0 * S, plank_h * S, overlay);
        // 板の継ぎ目
        rect_over(&mut img, 0.0, y * S, 256.0 * S, 2.0 * S, c8(30, 18, 8, 0.55));
        // 木目(ベジェ曲線を折れ線サンプリング)
        for _ in 0..3 {
            let gy = y + 4.0 + rng.gen::<f32>() * (plank_h - 6.0);
            let c1 = gy + (rng.gen::<f32>() - 0.5) * 5.0;
            let c2 = gy + (rng.gen::<f32>() - 0.5) * 5.0;
            let mut pts = Vec::with_capacity(33);
            for k in 0..=32 {
                let t = k as f32 / 32.0;
                let mt = 1.0 - t;
                // 3次ベジェ (0,gy) (64,c1) (192,c2) (256,gy)
                let bx = 3.0 * mt * mt * t * 64.0 + 3.0 * mt * t * t * 192.0 + t * t * t * 256.0;
                let by = mt * mt * mt * gy + 3.0 * mt * mt * t * c1 + 3.0 * mt * t * t * c2 + t * t * t * gy;
                pts.push((bx * S, by * S));
            }
            polyline(&mut img, &pts, 1.0 * S, c8(60, 40, 20, 0.25));
        }
        // 板の端と釘
        let seam = rng.gen::<f32>() * 256.0;
        rect_over(&mut img, seam * S, y * S, 2.0 * S, plank_h * S, c8(30, 18, 8, 0.5));
        rect_over(&mut img, (seam + 6.0) * S, (y + plank_h / 2.0 - 1.0) * S, 2.0 * S, 2.0 * S, c8(20, 20, 24, 0.7));
        rect_over(&mut img, (seam - 8.0) * S, (y + plank_h / 2.0 - 1.0) * S, 2.0 * S, 2.0 * S, c8(20, 20, 24, 0.7));
        y += plank_h;
    }
    to_bevy_image(&img, true)
}

/// ハッチの格子。128x128
pub fn make_grating_texture() -> Image {
    let mut img = RgbaImage::from_pixel(128, 128, Rgba([0x0c, 0x08, 0x05, 255]));
    let bar = hex(0x6b5132);
    let mut x = 2.0f32;
    while x < 128.0 {
        rect_over(&mut img, x, 0.0, 7.0, 128.0, bar);
        x += 16.0;
    }
    let mut y = 2.0f32;
    while y < 128.0 {
        rect_over(&mut img, 0.0, y, 128.0, 7.0, bar);
        y += 16.0;
    }
    to_bevy_image(&img, false)
}

/// 船名板「沖 つ 波」。256x52
pub fn make_name_plate() -> Image {
    let mut img = RgbaImage::from_pixel(256, 52, Rgba([0x1a, 0x0f, 0x06, 255]));
    stroke_rect(&mut img, 3.0, 3.0, 250.0, 46.0, 3.0, hex(0xc9a14e));
    let font = load_font();
    // TS版: font "bold 30px serif", center/middle, (128, 28)
    draw_text_centered(&mut img, Rgba([0xc9, 0xa1, 0x4e, 255]), 128.0, 28.0, 30.0, &font, "沖 つ 波");
    to_bevy_image(&img, false)
}

/// 帆布(縫い目・リーフバンド・継ぎ当て)。512x512(論理256x256をscale2)
pub fn make_sail_texture() -> Image {
    const S: f32 = 2.0;
    let mut img = RgbaImage::from_pixel(512, 512, Rgba([0xd9, 0xcb, 0xaa, 255]));
    let mut rng = rand::thread_rng();
    // 縦の縫い目
    let seam = c8(110, 92, 62, 0.4);
    let mut x = 18.0f32;
    while x < 256.0 {
        rect_over(&mut img, (x - 1.0) * S, 0.0, 2.0 * S, 256.0 * S, seam);
        x += 34.0;
    }
    // リーフバンド(縮帆用の横帯)
    rect_over(&mut img, 0.0, 62.0 * S, 256.0 * S, 7.0 * S, c8(120, 100, 68, 0.35));
    rect_over(&mut img, 0.0, 128.0 * S, 256.0 * S, 7.0 * S, c8(120, 100, 68, 0.35));
    // 継ぎ当て
    let patch = c8(150, 128, 92, 0.5);
    rect_over(&mut img, 170.0 * S, 168.0 * S, 38.0 * S, 30.0 * S, patch);
    rect_over(&mut img, 48.0 * S, 84.0 * S, 30.0 * S, 26.0 * S, patch);
    let patch_edge = c8(90, 72, 48, 0.5);
    stroke_rect(&mut img, 170.0 * S, 168.0 * S, 38.0 * S, 30.0 * S, 1.0 * S, patch_edge);
    stroke_rect(&mut img, 48.0 * S, 84.0 * S, 30.0 * S, 26.0 * S, 1.0 * S, patch_edge);
    // 日焼け汚れ
    for _ in 0..650 {
        let a = rng.gen::<f32>() * 0.08;
        let x = rng.gen::<f32>() * 256.0;
        let y = rng.gen::<f32>() * 256.0;
        let w = rng.gen::<f32>() * 7.0 + 1.0;
        let h = rng.gen::<f32>() * 7.0 + 1.0;
        rect_over(&mut img, x * S, y * S, w * S, h * S, c8(90, 70, 45, a));
    }
    // 上下の縁帯
    rect_over(&mut img, 0.0, 0.0, 256.0 * S, 10.0 * S, c8(120, 100, 68, 0.3));
    rect_over(&mut img, 0.0, 246.0 * S, 256.0 * S, 10.0 * S, c8(120, 100, 68, 0.3));
    to_bevy_image(&img, false)
}

/// 海賊旗(骸骨と交差した骨)。256x160
pub fn make_flag_texture() -> Image {
    let mut img = RgbaImage::from_pixel(256, 160, Rgba([0x15, 0x15, 0x1a, 255]));
    let bone = hex(0xefeee8);
    let dark = hex(0x15151a);
    // 縁取り
    stroke_rect(&mut img, 4.0, 4.0, 248.0, 152.0, 3.0, c8(255, 255, 255, 0.12));
    // 頭蓋骨
    fill_ellipse(&mut img, 128.0, 60.0, 30.0, 26.0, 0.0, bone);
    rect_over(&mut img, 112.0, 76.0, 32.0, 16.0, bone);
    // 眼窩と鼻
    fill_ellipse(&mut img, 117.0, 58.0, 7.0, 9.0, 0.0, dark);
    fill_ellipse(&mut img, 139.0, 58.0, 7.0, 9.0, 0.0, dark);
    fill_polygon(&mut img, &[(128.0, 66.0), (123.0, 76.0), (133.0, 76.0)], dark);
    // 歯の隙間
    let mut x = 116.0f32;
    while x <= 140.0 {
        thick_line(&mut img, x, 78.0, x, 92.0, 2.0, dark, false);
        x += 6.0;
    }
    // 交差した骨(lineCap round)
    thick_line(&mut img, 78.0, 106.0, 178.0, 140.0, 11.0, bone, true);
    thick_line(&mut img, 178.0, 106.0, 78.0, 140.0, 11.0, bone, true);
    to_bevy_image(&img, false)
}

/// 軍艦旗(戦艦用の白地+赤帯+紺丸)。128x80(TS版はbattleship.ts内のインラインCanvas)
pub fn make_ensign_texture() -> Image {
    let mut img = RgbaImage::from_pixel(128, 80, Rgba([0xf2, 0xf0, 0xe8, 255]));
    rect_over(&mut img, 0.0, 30.0, 128.0, 20.0, hex(0xb8312a));
    fill_circle(&mut img, 34.0, 40.0, 16.0, hex(0x1a3a6e));
    to_bevy_image(&img, false)
}

/// パーティクル用ソフト円(中心白→外周透明)。size px
/// core: 不透明を保つ中心半径の割合(0-1)。飛沫=小さめ、煙=大きめに使う
pub fn soft_circle_image(size: u32, core: f32) -> Image {
    let mut img = RgbaImage::new(size, size);
    let c = size as f32 / 2.0;
    let r = c - 1.0;
    for py in 0..size {
        for px in 0..size {
            let d = ((px as f32 + 0.5 - c).powi(2) + (py as f32 + 0.5 - c).powi(2)).sqrt();
            let t = (d / r).clamp(0.0, 1.0);
            // core..1 でスムーズに減衰(createRadialGradient相当)
            let u = ((t - core) / (1.0 - core).max(1e-4)).clamp(0.0, 1.0);
            let a = 1.0 - u * u * (3.0 - 2.0 * u);
            img.put_pixel(px, py, Rgba([255, 255, 255, (a * 255.0).round() as u8]));
        }
    }
    to_bevy_image(&img, false)
}

/* ==== コンパス(ui/Compass.tsx のSVGデザインを画像化。viewBox 120 → 256px) ==== */

const COMPASS_S: f32 = 256.0 / 120.0;

/// コンパス文字盤(北東南西・目盛り・縁)。256x256(HUD用)
pub fn compass_rose_image() -> Image {
    let s = COMPASS_S;
    let mut img = RgbaImage::new(256, 256);
    // 外周円: fill rgba(13,31,40,.6) / stroke #c9a14e width2
    fill_circle(&mut img, 60.0 * s, 60.0 * s, 56.0 * s, c8(13, 31, 40, 0.6));
    stroke_circle(&mut img, 60.0 * s, 60.0 * s, 56.0 * s, 2.0 * s, hex(0xc9a14e));
    // 内周円: stroke rgba(201,161,78,.35) width1
    stroke_circle(&mut img, 60.0 * s, 60.0 * s, 46.0 * s, 1.0 * s, c8(201, 161, 78, 0.35));
    // 30°毎の目盛り(90°の倍数=方位文字の位置は除く)
    for d in (0..360).step_by(30) {
        if d % 90 == 0 {
            continue;
        }
        let rad = (d as f32 - 90.0).to_radians();
        thick_line(
            &mut img,
            (60.0 + rad.cos() * 42.0) * s,
            (60.0 + rad.sin() * 42.0) * s,
            (60.0 + rad.cos() * 48.0) * s,
            (60.0 + rad.sin() * 48.0) * s,
            1.2 * s,
            c8(234, 246, 244, 0.5),
            false,
        );
    }
    // 方位文字(北は赤橙、他は白緑)。SVGのtext yはベースライン
    let font = load_font();
    for (label, deg) in [("北", 0.0f32), ("東", 90.0), ("南", 180.0), ("西", 270.0)] {
        let rad = (deg - 90.0).to_radians();
        let x = (60.0 + rad.cos() * 38.0) * s;
        let y = (60.0 + rad.sin() * 38.0 + 4.0) * s;
        let col = if deg == 0.0 { Rgba([0xff, 0x88, 0x66, 255]) } else { Rgba([0xea, 0xf6, 0xf4, 255]) };
        let scale = px_scale(&font, 11.0 * s);
        let (w, _) = text_size(scale, &font, label);
        draw_text_baseline(&mut img, col, x - w as f32 / 2.0, y, 11.0 * s, &font, label);
    }
    to_bevy_image(&img, false)
}

/// コンパスの船首針(金色)。256x256 透明背景・中心から上向き基準
/// 中心ハブ(SVGで最後に描かれる金色の丸)もこの画像に含める(針の上に重なる)
pub fn needle_image() -> Image {
    let s = COMPASS_S;
    let mut img = RgbaImage::new(256, 256);
    // path "M60 24 L65 64 L60 58 L55 64 Z" fill #e8cf94 stroke #3a2c10 width1
    let pts: Vec<(f32, f32)> = [(60.0, 24.0), (65.0, 64.0), (60.0, 58.0), (55.0, 64.0)]
        .iter()
        .map(|p: &(f32, f32)| (p.0 * s, p.1 * s))
        .collect();
    fill_polygon(&mut img, &pts, hex(0xe8cf94));
    stroke_polygon(&mut img, &pts, 1.0 * s, hex(0x3a2c10));
    // 中心ハブ: circle r4.5 fill #c9a14e stroke #3a2c10(SVG既定width1)
    fill_circle(&mut img, 60.0 * s, 60.0 * s, 4.5 * s, hex(0xc9a14e));
    stroke_circle(&mut img, 60.0 * s, 60.0 * s, 4.5 * s, 1.0 * s, hex(0x3a2c10));
    to_bevy_image(&img, false)
}

/// 風向矢印(水色)。256x256 透明背景・中心から上向き基準
pub fn wind_arrow_image() -> Image {
    let s = COMPASS_S;
    let mut img = RgbaImage::new(256, 256);
    // path "M60 14 L66 30 L60 26 L54 30 Z" fill #7ad0ff stroke #0d1f28 width0.8
    let pts: Vec<(f32, f32)> = [(60.0, 14.0), (66.0, 30.0), (60.0, 26.0), (54.0, 30.0)]
        .iter()
        .map(|p: &(f32, f32)| (p.0 * s, p.1 * s))
        .collect();
    fill_polygon(&mut img, &pts, hex(0x7ad0ff));
    stroke_polygon(&mut img, &pts, 0.8 * s, hex(0x0d1f28));
    to_bevy_image(&img, false)
}

