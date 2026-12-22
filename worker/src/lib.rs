//! Rustowy Web Worker do kompresji obrazów.
//!
//! Kompilowany do wasm32-unknown-unknown i uruchamiany w przeglądarce jako
//! osobny wątek: dekodowanie, skalowanie i kodowanie obrazu nie blokuje UI.
//! Wynik: WebP bezstratny (mały dla grafiki), a gdy się nie mieści - JPEG
//! o malejącej jakości i rozmiarze.

use image::codecs::jpeg::JpegEncoder;
use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::ExtendedColorType;
use wasm_bindgen::prelude::*;

fn encode_avif(img: &image::DynamicImage, quality: f32, speed: u8) -> Vec<u8> {
    use ravif::{Encoder, Img, RGBA8};
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    let pixels: Vec<RGBA8> = rgba
        .as_raw()
        .chunks_exact(4)
        .map(|p| RGBA8::new(p[0], p[1], p[2], p[3]))
        .collect();
    Encoder::new()
        .with_quality(quality)
        .with_speed(speed)
        .encode_rgba(Img::new(&pixels, width as usize, height as usize))
        .map(|encoded| encoded.avif_file)
        .unwrap_or_default()
}

fn encode_jpeg(img: &image::DynamicImage, quality: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let rgb = img.to_rgb8();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, quality);
    if encoder
        .encode(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
        .is_ok()
    {
        out
    } else {
        Vec::new()
    }
}

fn encode_webp(img: &image::DynamicImage) -> Vec<u8> {
    let mut out = Vec::new();
    let rgba = img.to_rgba8();
    let encoder = WebPEncoder::new_lossless(&mut out);
    if encoder
        .encode(
            rgba.as_raw(),
            rgba.width(),
            rgba.height(),
            ExtendedColorType::Rgba8,
        )
        .is_ok()
    {
        out
    } else {
        Vec::new()
    }
}

/// Kompresuje obraz do rozmiaru <= `target` bajtów.
/// Zwraca zakodowane bajty (WebP, AVIF lub JPEG - typ poznaje się po nagłówku)
/// albo pusty wektor, jeśli się nie uda.
#[wasm_bindgen]
pub fn compress_image(data: &[u8], target: usize, allow_avif: bool) -> Vec<u8> {
    let Ok(img) = image::load_from_memory(data) else {
        return Vec::new();
    };
    let mut scale = 1.0f64;
    let mut quality = 82u8;
    // AVIF jest najmniejszy, ale wolny – próbujemy go tylko kilka razy
    // i tylko dla obrazów o rozsądnej liczbie pikseli (worker i tak liczy
    // to poza wątkiem UI, ale wysyłka nie może czekać minut).
    let mut avif_attempts = 0;
    for _ in 0..12 {
        let width = ((img.width() as f64 * scale).round() as u32).max(16);
        let height = ((img.height() as f64 * scale).round() as u32).max(16);
        let resized = img.resize_exact(width, height, FilterType::Triangle);

        let webp = encode_webp(&resized);
        if !webp.is_empty() && webp.len() <= target {
            return webp;
        }
        if allow_avif && (width as usize) * (height as usize) <= 1_500_000 && avif_attempts < 3 {
            avif_attempts += 1;
            let avif = encode_avif(&resized, 68.0, 9);
            if !avif.is_empty() && avif.len() <= target {
                return avif;
            }
        }
        let jpeg = encode_jpeg(&resized, quality);
        if !jpeg.is_empty() && jpeg.len() <= target {
            return jpeg;
        }
        let measured = if jpeg.is_empty() { webp.len() } else { jpeg.len() };
        if quality > 55 {
            quality -= 9;
        } else {
            let ratio = (target as f64 / measured.max(1) as f64).sqrt() * 0.9;
            scale = (scale * ratio.clamp(0.5, 0.9)).max(0.05);
            quality = 72;
        }
    }
    Vec::new()
}
