use assets_embed::{APP_CSS, FAVICON_BYTES};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use dioxus_i18n::prelude::*;
use include_dir::{include_dir, Dir};
use views::Shell;

mod assets_embed;
mod clipboard;
mod components;
mod crypto;
mod devlog;
mod media;
mod messaging;
mod platform;
mod model;
mod nav;
mod network;
mod state;
mod store;
mod views;

static LOCALES: Dir = include_dir!("$CARGO_MANIFEST_DIR/locales");

/// Nazwa aplikacji – jedno źródło prawdy z `Cargo.toml`. Zmiana nazwy projektu
/// to zmiana `[package] name` (plus katalogu danych w `store.rs` – tam migracja).
pub const APP_NAME: &str = env!("CARGO_PKG_NAME");

/// Rejestruje schemat `souls://` w systemie (Linux), żeby zaproszenia
/// z QR/kodu otwierały aplikację.
#[cfg(target_os = "linux")]
fn register_souls_scheme() {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let home = std::path::PathBuf::from(home);
    let exec_path = std::env::var_os("APPIMAGE")
        .or_else(|| std::env::current_exe().ok().map(Into::into));
    let Some(exec_path) = exec_path else {
        return;
    };

    let apps_dir = home.join(".local/share/applications");
    if std::fs::create_dir_all(&apps_dir).is_err() {
        return;
    }

    // Ikona dla menu aplikacji: bez pliku w hicolor menedżer pokazuje
    // domyślną ikonę systemową, mimo wpisu `Icon=` w .desktop.
    for (size, bytes) in [(256, assets_embed::ICON_256), (512, assets_embed::ICON_512)] {
        let icon_dir = home.join(format!(".local/share/icons/hicolor/{size}x{size}/apps"));
        if std::fs::create_dir_all(&icon_dir).is_ok() {
            let _ = std::fs::write(icon_dir.join("souls.png"), bytes);
        }
    }

    let desktop_path = apps_dir.join("souls.desktop");
    let content = format!(
        "[Desktop Entry]\nType=Application\nName={APP_NAME}\nExec=\"{}\" %u\nIcon=souls\nCategories=Network;InstantMessaging;\nMimeType=x-scheme-handler/souls;\nTerminal=false\n",
        exec_path.to_string_lossy()
    );

    if std::fs::write(&desktop_path, content).is_ok() {
        let _ = std::process::Command::new("xdg-mime")
            .args(["default", "souls.desktop", "x-scheme-handler/souls"])
            .status();
        let _ = std::process::Command::new("update-desktop-database")
            .arg(&apps_dir)
            .status();
    }
}

/// Panika trafia do logu razem z lokalizacją i backtracem - bez tego na
/// Androidzie widać tylko „capacity overflow” bez miejsca.
fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_default();
        eprintln!("{APP_NAME} panic at {location}: {info}");
        eprintln!("{}", std::backtrace::Backtrace::force_capture());
    }));
}

fn main() {
    // Ten sam binarny kod umie też hostować relay mixnetu dla wersji web:
    // `FearlessChat --relay --web-dir <zbudowana strona>`.
    #[cfg(all(feature = "server", not(target_arch = "wasm32"), not(target_os = "android")))]
    if std::env::args().any(|arg| arg == "--relay") {
        platform::web::server::run();
        return;
    }
    install_panic_hook();
    #[cfg(target_os = "linux")]
    register_souls_scheme();

    // Głęboki link z linii poleceń jest przechwytywany przed startem UI.
    // Na Androidzie NIE czytamy std::env::args(): proces aplikacji dziedziczy
    // śmieciowe argc/argv po zygocie i budowa Vec potrafi wybuchnąć paniką
    // „capacity overflow”. Deep linki na telefonie przychodzą intentem.
    #[cfg(not(target_os = "android"))]
    if let Some(link) = std::env::args().find(|arg| arg.starts_with("souls://")) {
        state::set_startup_invite(link);
    }

    launch();
}

/// Start aplikacji. Na komputerze okno dostaje wygodny rozmiar i minimalne
/// wymiary - domyślne ustawienia potrafiły otworzyć okno większe niż ekran.
fn launch() {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        let window = WindowBuilder::new()
            .with_title(APP_NAME)
            .with_inner_size(LogicalSize::new(1080.0, 760.0))
            .with_min_inner_size(LogicalSize::new(360.0, 520.0));
        dioxus::LaunchBuilder::desktop()
            .with_cfg(Config::new().with_window(window))
            .launch(App);
    }
    #[cfg(not(feature = "desktop"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let favicon_href = format!("data:image/x-icon;base64,{}", STANDARD.encode(FAVICON_BYTES));

    use_init_i18n(|| {
        let mut config = I18nConfig::new("en-US".parse().unwrap())
            .with_fallback("en-US".parse().unwrap());

        // `include_dir` zwraca pliki w dowolnej kolejności — ładujemy wszystkie
        // i pozwalamy dioxus-i18n wybrać najlepszy wariant językowy.
        for file in LOCALES.files() {
            if let (Some(stem), Some(content)) = (file.path().file_stem(), file.contents_utf8())
                && let Ok(lang) = stem.to_string_lossy().parse() {
                    config = config.with_locale((lang, content));
                }
        }

        config
    });

    rsx! {
        document::Link { rel: "icon", href: "{favicon_href}" }
        style { {APP_CSS} }
        Shell {}
    }
}

#[cfg(test)]
mod locale_tests {
    use super::LOCALES;
    use std::collections::BTreeSet;

    /// Klucze wiadomości z pliku Fluent (`klucz = wartość`).
    fn keys(source: &str) -> BTreeSet<String> {
        source
            .lines()
            .filter_map(|line| {
                let (key, _) = line.split_once(" = ")?;
                let key = key.trim();
                (!key.is_empty()
                    && !key.starts_with('#')
                    && key
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                .then(|| key.to_string())
            })
            .collect()
    }

    #[test]
    fn every_locale_has_the_same_keys() {
        let files: Vec<_> = LOCALES
            .files()
            .filter(|file| file.path().extension().is_some_and(|ext| ext == "ftl"))
            .collect();
        assert!(files.len() >= 2, "locales are embedded");
        let base_file = files
            .iter()
            .find(|file| file.path().ends_with("en-US.ftl"))
            .expect("en-US.ftl exists");
        let base = keys(base_file.contents_utf8().unwrap_or_default());
        for file in files {
            let other = keys(file.contents_utf8().unwrap_or_default());
            let missing: Vec<_> = base.difference(&other).cloned().collect();
            let extra: Vec<_> = other.difference(&base).cloned().collect();
            assert!(
                missing.is_empty() && extra.is_empty(),
                "{}: missing {missing:?}, extra {extra:?}",
                file.path().display()
            );
        }
    }
}
