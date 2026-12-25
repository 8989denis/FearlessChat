use crate::assets_embed::FAVICON_BYTES;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use dioxus_i18n::tid;
use qrcode::{Color, EcLevel, QrCode};

/// Kod QR z gradientem marki. `payload` to pełna treść (np. `souls://chat/<adres>`).
/// Kliknięcie zapisuje QR jako plik SVG.
#[component]
pub fn QRCode(
    payload: String,
    #[props(default = 220)] size_px: u32,
    #[props(default = "Zapisz QR".to_string())] hint: String,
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
    let mut saved = use_signal(|| Option::<String>::None);
    let mut save_tick = use_signal(|| 0u32);

    let handle_click = move |_| {
        let tick = save_tick().wrapping_add(1);
        save_tick.set(tick);
        saved.set(None);
        spawn(async move {
            let mut eval = document::eval(r#"
                (() => {
                    const svg = document.querySelector('.qr-box svg');
                    if (!svg) return dioxus.send('');
                    const s = new XMLSerializer().serializeToString(svg);
                    const blob = new Blob([s], {type:'image/svg+xml'});
                    const name = 'fearlesschat-qr.svg';
                    const a = document.createElement('a');
                    a.href = URL.createObjectURL(blob);
                    a.download = name;
                    document.body.appendChild(a); a.click(); a.remove();
                    const path = (window.FearlessAndroid && window.FearlessAndroid.saveQr) ? window.FearlessAndroid.saveQr(s) : ('Pobrane/' + name);
                    dioxus.send(path || ('Pobrane/' + name));
                })();
            "#);
            if let Ok(path) = eval.recv::<String>().await {
                if !path.is_empty() {
                    saved.set(Some(path.clone()));
                    let mut eval2 = document::eval("setTimeout(() => dioxus.send('ok'), 2200)");
                    let _ = eval2.recv::<String>().await;
                    if save_tick() == tick {
                        saved.set(None);
                    }
                }
            }
        });
    };

    let icon_src = format!(
        "data:image/x-icon;base64,{}",
        STANDARD.encode(FAVICON_BYTES)
    );
    let icon_px = (size_px as f32 * 0.22) as u32;
    let show_overlay = hovered() && saved().is_none();

    rsx! {
        div { class: "qr-wrap",
            div {
                class: "qr-box",
                style: "width: {size_px}px; height: {size_px}px; cursor:pointer;",
                onmouseenter: move |_| hovered.set(true),
                onmouseleave: move |_| hovered.set(false),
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
                    div { class: "qr-overlay qr-overlay-visible",
                        span { "{hint}" }
                    }
                }
            }
            if let Some(path) = saved() {
                p { class: "hint", style: "text-align:center;", "Zapisano w: {path}" }
            }
        }
    }
}
