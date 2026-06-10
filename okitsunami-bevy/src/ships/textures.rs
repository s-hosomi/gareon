//! Canvas生成テクスチャ群のRust移植(imageクレートで手続き生成)
//! TS版 ships/textures.ts に対応。
//!
//! 実装エージェントへ:
//! - 各関数は image::RgbaImage に描画して to_bevy_image() で Bevy Image(Rgba8UnormSrgb)に変換
//! - 矩形塗り・線・簡易グラデーションは下のヘルパーを使う(必要なら追加してよい)
//! - 文字描画(大漁旗の「大漁」、船名等)は FONT_BYTES(Noto Sans JP)+ ab_glyph + imageproc::drawing::draw_text_mut
//! - 乱数は rand::thread_rng
//! - 各テクスチャの描画内容(色・座標・本数)はTS版を忠実に再現する
//! - Repeat設定が必要なもの(鋼板・FRP・板張り・網)は sampler を ImageSamplerDescriptor で repeat に
#![allow(dead_code)]

use bevy::image::{Image, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::{Rgba, RgbaImage};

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

/* ---- 以下、TS版と同名のテクスチャ生成(戻り値はBevy Image) ---- */

/// 鋼板(戦艦):継ぎ目・リベット・舷窓・錆だれ。1024x512
pub fn make_steel_texture(_portholes: bool) -> Image {
    todo!()
}

/// FRP船体(漁船):白地に汚れと水垢。512x256
pub fn make_frp_texture() -> Image {
    todo!()
}

/// 窓列(夜に灯る)。128x32。dark: 下地色(省略時 #3a4046)
pub fn make_window_strip(_n: u32, _dark: Option<[u8; 3]>) -> Image {
    todo!()
}

/// 船名プレート(透明背景に紺色文字)。256x64
pub fn make_boat_name(_txt: &str) -> Image {
    todo!()
}

/// 大漁旗。256x160
pub fn make_tairyo_bata() -> Image {
    todo!()
}

/// 網。64x64
pub fn make_net_texture() -> Image {
    todo!()
}

/// 板張り(船体/甲板)。512x512
pub fn make_plank_texture(_is_deck: bool) -> Image {
    todo!()
}

/// ハッチの格子。128x128
pub fn make_grating_texture() -> Image {
    todo!()
}

/// 船名板「沖 つ 波」。256x52
pub fn make_name_plate() -> Image {
    todo!()
}

/// 帆布(縫い目・リーフバンド・継ぎ当て)。512x512
pub fn make_sail_texture() -> Image {
    todo!()
}

/// 海賊旗(骸骨)。256x160
pub fn make_flag_texture() -> Image {
    todo!()
}

/// 軍艦旗(戦艦用の白地+赤帯+紺丸)。128x80
pub fn make_ensign_texture() -> Image {
    todo!()
}

/// パーティクル用ソフト円(中心白→透明)。size px
pub fn soft_circle_image(_size: u32, _core: f32) -> Image {
    todo!()
}

/// コンパス文字盤(北東南西・目盛り・縁)。256x256(HUD用)
pub fn compass_rose_image() -> Image {
    todo!()
}

/// コンパスの船首針(金色)。256x256 透明背景
pub fn needle_image() -> Image {
    todo!()
}

/// 風向矢印(水色)。256x256 透明背景
pub fn wind_arrow_image() -> Image {
    todo!()
}
