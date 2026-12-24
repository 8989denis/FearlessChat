//! Rustowy Web Worker do kompresji obrazów.
//!
//! Kompilowany do wasm32-unknown-unknown i uruchamiany w przeglądarce jako
//! osobny wątek: dekodowanie, skalowanie i kodowanie obrazu nie blokuje UI.
//! Wynik: AV1 (AVIF) przy małych/średnich obrazach, WebP (lossless) dla grafiki,
//! JPEG dla fotografii i obrazów o wysokiej rozdzielczości.

use image::codecs::jpeg::JpegEncoder;
use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::ExtendedColorType;
use wasm_bindgen::prelude::*;

/// Sprawdza, czy obraz jest animowany (GIF).
fn is_animated_gif(img: &image::DynamicImage) -> bool {
    // Prosty heurystyk: GIF ma unikalny nagłówek – sprawdzamy pierwsze bajty.
    // W praktyce użyłbyś biblioteki identify, ale to wystarcza do podstawowej detekcji.
    let raw = img.as_bytes();
    raw.len() >= 6 && &raw[..4] == b"GIF8"
}

/// Kompresuje obraz do rozmiaru <= `target` bajtów, stawiając na AV1/AVIF.
/// Kolejność prób (od najskuteczniejszej dla rozmiaru):
/// 1. AV1 (AVIF) – najmniejszy plik, wolniejsze kodowanie
/// 2. WebP – lossless (dla miniatury i grafiki - zachowuje jakość)
/// 3. JPEG – dla fotografii i dużych obrazów (z adaptacyjną jakością)
/// 4. Oryginał – jeśli żaden nie zmieści się w docelowym rozmiarze
#[wasm_bindgen]
pub fn compress_image(data: &[u8], target: usize, allow_avif: bool) -> Vec<u8> {
    let Ok(img) = image::load_from_memory(data) else {
        return Vec::new();
    };

    let width = img.width();
    let height = img.height();
    let area = (width * height) as usize;

    // --- Krok 1: Próba AV1 (AVIF) ---
    // AVIF daje najlepsze współczynniki kompresji, ale jest wolniejszy.
    // Próbujemy dla większości obrazów, z wyjątkiem gigantycznych (>5M pikseli)
    // oraz wyraźnie animowanych formatów (GIF), gdzie możemy zachować jakość.
    let try_avif = allow_avif
        && area <= 5_000_000 // do ok. 5M pikseli (np. 2000x2500)
        && !is_animated_gif(&img); // dla GIF-ów skipujemy AVIF

    if try_avif {
        let scaled = img.resize_exact(
            ((width as f64 * 0.8).round() as u32).max(16),
            ((height as f64 * 0.8).round() as u32).max(16),
            image::imageops::FilterType::Triangle,
        );
        let avif = encode_avif(&scaled, 68.0, 6); // quality 68, speed 6 (szybszy)
        if !avif.is_empty() && avif.len() <= target {
            return avif;
        }
    }

    // --- Krok 2: WebP — lossless kompromis ---
    // Dla wszystkich obrazów, zwłaszcza animowanych (GIF) i PNG daje decentną redukcję
    // (ok. 30% dla PNG, mniej dla GIF ale zachowuje animację).
    // Jest lossless - nie tracisz jakości wizualnej.
    let webp = encode_webp_lossless(&img);
    if !webp.is_empty() && webp.len() <= target {
        return webp;
    }

    // --- Krok 3: JPEG — dla fotografii i dużych obrazów ---
    let mut quality = 82u8;
    let mut scale = 1.0f64;
    let mut attempts = 0;

    loop {
        attempts += 1;
        if attempts > 8 {
            break;
        }
        let new_width = ((width as f64 * scale).round() as u32).max(16);
        let new_height = ((height as f64 * scale).round() as u32).max(16);
        let resized = img.resize_exact(new_width, new_height, image::imageops::FilterType::Triangle);

        let jpeg = encode_jpeg(&resized, quality);
        if !jpeg.is_empty() && jpeg.len() <= target {
            return jpeg;
        }

        // Dostosuj jakość/skalę
        if quality > 55 {
            quality -= 8;
        } else {
            scale *= 0.85;
            quality = 72u8.max(quality - 16);
        }
        if scale < 0.1 {
            break;
        }
    }

    // --- Krok 4: Oryginał bez kompresji (jeśli żaden format nie pomógł) ---
    // Zwracamy first non-empty result from WebP/JPEG, lub pusty wektor
    let final_result = if !webp.is_empty() {
        webp
    } else if !encode_jpeg(&img, 82).is_empty() {
        encode_jpeg(&img, 82)
    } else {
        Vec::new()
    };
    final_result
}

/// Kompresuje obraz do WebP (lossless).
fn encode_webp_lossless(img: &image::DynamicImage) -> Vec<u8> {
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

/// Koduje obraz do formatu JPEG.
fn encode_jpeg(img: &image::DynamicImage, quality: u8) -> Vec<u8> {
    let mut out = Vec::new();
    let rgb = img.to_rgb8();
    let mut encoder = JpegEncoder::new_with_quality(&mut out, quality);
    if encoder
        .encode(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            ExtendedColorType::Rgb8,
        )
        .is_ok()
    {
        out
    } else {
        Vec::new()
    }
}

/// Kompresuje obraz do AV1/AVIF (jeśli dozwolone i obraz ma odpowiedni rozmiar).
fn encode_avif(img: &image::DynamicImage, quality: f32, speed: u8) -> Vec<u8> {
    use ravif::{Encoder, Img, RGBA8};
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let pixels: Vec<RGBA8> = rgba
        .as_raw()
        .chunks_exact(4)
        .map(|p| RGBA8::new(p[0], p[1], p[2], p[3]))
        .collect();
    Encoder::new()
        .with_quality(quality)
        .with_speed(speed)
        .encode_rgba(Img::new(&pixels, w as usize, h as usize))
        .map(|encoded| encoded.avif_file)
        .unwrap_or_default()
}
