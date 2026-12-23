use crate::assets_embed::FAVICON_BYTES;
use crate::clipboard::copy_text;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use dioxus_i18n::tid;
use qrcode::{Color, EcLevel, QrCode};

/// Kod QR z gradientem marki. `payload` to pełna treść (np. `souls://chat/<adres>`).
/// Kliknięcie kopiuje `payload` do schowka.
#[component]
pub fn QRCode(
    payload: String,
    #[props(default = 220)] size_px: u32,
    #[props(default = "Skopiuj zaproszenie".to_string())] hint: String,
) -> Element {
    let Ok(code) = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::H) else {
        return rsx! { div { class: "qr-error", {tid!("qr-error")} } };
    };

    let w = code.width();
    let quiet = 2usize;
    let total = w + quiet * 2;

    // Łączymy sąsiednie ciemne moduły w poziomie w jeden zaokrąglony pasek.
    let mut segments: Vec<(usize, usize, usize)> = Vec::new();
    for y in 0..w {
        let mut x = 0;
        while x < w {
            if code[(x, y)] == Color::Dark {
                let start_x = x;
                while x < w && code[(x, y)] == Color::Dark {
                    x += 1;
                }
                segments.push((start_x + quiet, y + quiet, x - start_x));
            } else {
                x += 1;
            }
        }
    }

    let mut hovered = use_signal(|| false);
    let mut copied = use_signal(|| false);
    let mut saved = use_signal(|| Option::<String>::None);

    let copy_value = payload.clone();
    let handle_click = move |_| {
        let val = copy_value.clone();
        copy_text(&val);
        copied.set(true);
    };

    let icon_src = format!(
        "data:image/x-icon;base64,{}",
        STANDARD.encode(FAVICON_BYTES)
    );
    let icon_px = (size_px as f32 * 0.22) as u32;
    let show_overlay = hovered() || copied();

    rsx! {
        div { class: "qr-wrap",
            div {
                class: "qr-box",
                style: "width: {size_px}px; height: {size_px}px;",
                onmouseenter: move |_| hovered.set(true),
                onmouseleave: move |_| {
                    hovered.set(false);
                    copied.set(false);
                },
                onclick: handle_click,

                svg {
                    view_box: "0 0 {total} {total}",
                    width: "{size_px}",
                    height: "{size_px}",
                    style: "display: block; width: 100%; height: 100%;",

                    defs {
                        linearGradient {
                            id: "qr-grad",
                            x1: "0%",
                            y1: "0%",
                            x2: "100%",
                            y2: "100%",
                            stop { offset: "0%", stop_color: "#0084ff" }
                            stop { offset: "55%", stop_color: "#7638fa" }
                            stop { offset: "100%", stop_color: "#e91e63" }
                        }
                    }

                    rect { x: "0", y: "0", width: "{total}", height: "{total}", fill: "#ffffff" }

                    for (x, y, span) in segments {
                        rect {
                            x: "{x as f32 + 0.08}",
                            y: "{y as f32 + 0.08}",
                            width: "{span as f32 - 0.16}",
                            height: "0.84",
                            rx: "0.42",
                            fill: "url(#qr-grad)",
                        }
                    }
                }

                img {
                    class: "qr-logo",
                    src: "{icon_src}",
                    alt: "",
                    style: "width: {icon_px}px; height: {icon_px}px;",
                }

                if show_overlay {
                    div { class: "qr-overlay",
                        if copied() {
                            span { {tid!("copied")} }
                        } else {
                            svg {
                                xmlns: "http://www.w3.org/2000/svg",
                                view_box: "0 0 24 24",
                                height: "28px",
                                width: "28px",
                                fill: "#ffffff",
                                path { d: "M9,18q-0.82,0-1.41-0.59T7,16V4Q7,3.17 7.59,2.59T9,2h9q0.82,0 1.41,0.59T20,4V16q0,0.82-0.59,1.41T18,18H9Zm0-2h9V4H9V16ZM5,22q-0.83,0-1.41-0.59T3,20V6H5V20H16v2H5Zm4-6V4V16Z" }
                            }
                            span { "{hint}" }
                        }
                    }
                }
            }
            button {
                class: "btn btn-ghost btn-sm",
                r#type: "button",
                onclick: {
                    let payload = payload.clone();
                    move |_| {
                        if let Some(path) = save_qr_png(&payload) {
                            saved.set(Some(path));
                        }
                    }
                },
                {tid!("qr-save")}
            }
            if let Some(path) = saved() {
                p { class: "hint", {tid!("qr-saved", path: path)} }
            }
        }
    }
}

/// Zapisuje kod QR jako PNG. Komputer: katalog Obrazy. Android: systemowe
/// okno „zapisz jako” przez most. Przeglądarka: pobieranie pliku.
/// Zwraca ścieżkę, gdy plik zapisano od razu (desktop).
fn save_qr_png(payload: &str) -> Option<String> {
    let code = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::H).ok()?;
    let image = code
        .render::<image::Luma<u8>>()
        .module_dimensions(8, 8)
        .quiet_zone(true)
        .build();
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageLuma8(image)
        .write_to(&mut png, image::ImageFormat::Png)
        .ok()?;
    let bytes = png.into_inner();

    #[cfg(target_os = "android")]
    {
        let base64 = STANDARD.encode(&bytes);
        let _ = document::eval(&format!(
            "window.FearlessAndroid && window.FearlessAndroid.saveFile(\"fearlesschat-qr.png\", \"image/png\", \"{base64}\");"
        ));
        None
    }
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    {
        let dir = directories::UserDirs::new()
            .and_then(|dirs| dirs.picture_dir().map(|path| path.to_path_buf()))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let file = dir.join("FearlessChat").join("fearlesschat-qr.png");
        let _ = std::fs::create_dir_all(file.parent()?);
        std::fs::write(&file, &bytes).ok()?;
        Some(file.to_string_lossy().to_string())
    }
    #[cfg(all(not(target_os = "android"), target_arch = "wasm32"))]
    {
        let base64 = STANDARD.encode(&bytes);
        let _ = document::eval(&format!(
            "const a = document.createElement('a'); a.href = 'data:image/png;base64,{base64}'; a.download = 'fearlesschat-qr.png'; a.click();"
        ));
        None
    }
}
