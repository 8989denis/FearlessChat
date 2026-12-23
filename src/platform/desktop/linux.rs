//! Aktualizacja AppImage przez GitHub Releases.
//!
//! Bez nowych zależności: HTTPS przez systemowy `curl`, parsowanie JSON-a
//! prostym wyszukiwaniem pól, suma kontrolna SHA-256 z kryptografii OpenMLS.
//! Poza AppImage (deb/rpm/sklep) karta się nie pokazuje – aktualizacją
//! zajmuje się menedżer pakietów.

use dioxus::prelude::*;
use dioxus_i18n::tid;

const RELEASES_API: &str =
    "https://api.github.com/repos/Secure-Your-Soul/FearlessChat/releases?per_page=10";

/// Bieżąca wersja aplikacji (jedno źródło: Cargo.toml).
pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Czy aktualizacja w aplikacji ma sens? Tylko AppImage na Linuksie ustawia
/// `APPIMAGE` ze ścieżką do uruchomionego pliku.
pub fn supported() -> bool {
    cfg!(target_os = "linux") && std::env::var_os("APPIMAGE").is_some()
}

/// Porównuje wersje semver (z obsługą `-beta.N`). `true` gdy `candidate` nowsza.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    use std::cmp::Ordering;

    fn parse(v: &str) -> (Vec<u64>, Option<Vec<String>>) {
        let v = v.trim().trim_start_matches('v');
        match v.split_once('-') {
            Some((core, pre)) => (
                core.split('.').map(|p| p.parse().unwrap_or(0)).collect(),
                Some(pre.split('.').map(str::to_string).collect()),
            ),
            None => (v.split('.').map(|p| p.parse().unwrap_or(0)).collect(), None),
        }
    }

    let (a_core, a_pre) = parse(candidate);
    let (b_core, b_pre) = parse(current);
    match a_core.cmp(&b_core) {
        Ordering::Equal => {}
        other => return other == Ordering::Greater,
    }
    match (a_pre, b_pre) {
        (None, None) => false,
        (None, Some(_)) => true, // stabilna nowsza niż beta tej samej wersji
        (Some(_), None) => false,
        (Some(a), Some(b)) => {
            for (x, y) in a.iter().zip(b.iter()) {
                let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(n), Ok(m)) => n.cmp(&m),
                    _ => x.cmp(y),
                };
                if ord != Ordering::Equal {
                    return ord == Ordering::Greater;
                }
            }
            a.len() > b.len()
        }
    }
}

/// Szuka w JSON-ie GitHub API najnowszego wydania z plikiem AppImage.
/// Zwraca (tag, url AppImage, url sum kontrolnych – jeśli są).
pub fn find_release(json: &str) -> Option<(String, String, Option<String>)> {
    for chunk in json.split("\"tag_name\":\"").skip(1) {
        let tag = chunk.split('"').next()?.to_string();
        let assets: Vec<&str> = chunk
            .split("\"browser_download_url\":\"")
            .skip(1)
            .map(|part| part.split('"').next().unwrap_or(""))
            .collect();
        let Some(appimage) = assets.iter().find(|url| url.ends_with(".AppImage")) else {
            continue;
        };
        let sums = assets
            .iter()
            .find(|url| url.ends_with("SHA256SUMS"))
            .map(|url| url.to_string());
        return Some((tag, appimage.to_string(), sums));
    }
    None
}

fn curl(args: &[&str]) -> Option<Vec<u8>> {
    let output = std::process::Command::new("curl").args(args).output().ok()?;
    output.status.success().then_some(output.stdout)
}

/// Pobiera listę wydań z GitHuba.
pub fn fetch_releases() -> Option<String> {
    curl(&[
        "-fsSL",
        "--max-time",
        "30",
        "-H",
        "Accept: application/vnd.github+json",
        RELEASES_API,
    ])
    .and_then(|bytes| String::from_utf8(bytes).ok())
}

/// Pobiera plik (AppImage albo sumy kontrolne) pod wskazaną ścieżkę.
pub fn download(url: &str, dest: &std::path::Path) -> bool {
    std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", "900", "-o"])
        .arg(dest)
        .arg(url)
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Weryfikuje SHA-256 pobranego pliku względem pliku SHA256SUMS.
pub fn checksum_ok(file: &std::path::Path, sums: &std::path::Path) -> bool {
    let (Ok(expected), Ok(bytes)) = (std::fs::read_to_string(sums), std::fs::read(file)) else {
        return false;
    };
    let Some(hash) = crate::media::sha256_hex(&bytes) else {
        return false;
    };
    expected.lines().any(|line| line.trim().contains(&hash))
}

/// Podmienia działający AppImage na nowy (stary zostaje jako `.old`).
#[cfg(unix)]
pub fn install(appimage: &std::path::Path, downloaded: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    let backup = appimage.with_extension("old");
    let _ = std::fs::remove_file(&backup);
    if std::fs::rename(appimage, &backup).is_err() {
        return false;
    }
    if std::fs::rename(downloaded, appimage).is_err() {
        let _ = std::fs::rename(&backup, appimage);
        return false;
    }
    let _ = std::fs::set_permissions(appimage, std::fs::Permissions::from_mode(0o755));
    true
}

/// Uruchamia nowy AppImage w tle i kończy bieżący proces.
#[cfg(unix)]
pub fn restart(appimage: &std::path::Path) {
    let _ = std::process::Command::new(appimage).spawn();
    std::process::exit(0);
}

/// Karta aktualizacji w ustawieniach (tylko AppImage na Linuksie).
#[cfg(all(target_os = "linux", not(target_arch = "wasm32"), feature = "native"))]
pub fn card() -> Element {
    let status = use_signal(|| Option::<String>::None);
    let pending = use_signal(|| Option::<std::path::PathBuf>::None);

    let check = move |_| {
        spawn(async move {
            let mut status = status;
            let mut pending = pending;
            status.set(Some(tid!("update-checking").to_string()));
            let result = tokio::task::spawn_blocking(|| find_release(&fetch_releases()?))
                .await
                .unwrap_or(None);
            let Some((tag, url, sums)) = result else {
                status.set(Some(tid!("update-error").to_string()));
                return;
            };
            if !is_newer(&tag, current_version()) {
                status.set(Some(tid!("update-latest").to_string()));
                return;
            }
            status.set(Some(tid!("update-available", version: tag.clone()).to_string()));
            // Pobieramy obok działającego AppImage: rename nie przenosi plików
            // między systemami plików (/tmp bywa tmpfs), a katalog musi być
            // zapisywalny, żeby podmiana miała sens.
            let downloaded = std::env::var_os("APPIMAGE")
                .map(std::path::PathBuf::from)
                .map(|appimage| appimage.with_extension("new"))
                .unwrap_or_else(|| std::env::temp_dir().join("FearlessChat-new.AppImage"));
            let sums_path = downloaded.with_extension("SHA256SUMS");
            let ok = tokio::task::spawn_blocking({
                let downloaded = downloaded.clone();
                let sums_path = sums_path.clone();
                move || {
                    if !download(&url, &downloaded) {
                        return false;
                    }
                    match sums {
                        Some(sums_url) => {
                            download(&sums_url, &sums_path) && checksum_ok(&downloaded, &sums_path)
                        }
                        // Brak sum kontrolnych: zostaje tylko HTTPS do GitHuba.
                        None => true,
                    }
                }
            })
            .await
            .unwrap_or(false);
            if ok {
                pending.set(Some(downloaded));
                status.set(Some(tid!("update-ready").to_string()));
            } else {
                status.set(Some(tid!("update-error").to_string()));
            }
        });
    };

    let apply = move |_| {
        let mut status = status;
        let Some(downloaded) = pending() else {
            return;
        };
        let Some(appimage) = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from) else {
            status.set(Some(tid!("update-error").to_string()));
            return;
        };
        if install(&appimage, &downloaded) {
            restart(&appimage);
        } else {
            // Podmiana pliku mogła się nie udać (uprawnienia, inny system plików).
            status.set(Some(tid!("update-error").to_string()));
        }
    };

    let status_for_view = status;
    if !supported() {
        return rsx! {};
    }
    rsx! {
        section { class: "card",
            h2 { class: "section-title", {tid!("me-updates")} }
            p { class: "muted", {tid!("update-current", version: current_version())} }
            if let Some(text) = status_for_view() {
                p { class: "hint", "{text}" }
            }
            div { class: "actions",
                button {
                    class: "btn btn-soft btn-sm",
                    r#type: "button",
                    onclick: check,
                    {tid!("update-check")}
                }
                if pending().is_some() {
                    button {
                        class: "btn btn-primary btn-sm",
                        r#type: "button",
                        onclick: apply,
                        {tid!("update-restart")}
                    }
                }
            }
        }
    }
}

/// Karta aktualizacji na platformach bez aktualizacji w aplikacji (albo bez
/// `native`, gdzie nie ma tokio i sieci mixnetu).
#[cfg(not(all(target_os = "linux", not(target_arch = "wasm32"), feature = "native")))]
pub fn card() -> Element {
    rsx! {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_ordering() {
        assert!(is_newer("v0.4.0", "0.3.0"));
        assert!(is_newer("0.4.0-beta.2", "0.4.0-beta.1"));
        assert!(!is_newer("0.4.0-beta.1", "0.4.0"));
        assert!(is_newer("0.4.0", "0.4.0-beta.1"));
        assert!(!is_newer("0.3.0", "0.3.0"));
        assert!(!is_newer("v0.2.9", "0.3.0"));
        assert!(is_newer("1.0.0", "0.99.99"));
    }

    #[test]
    fn finds_appimage_asset() {
        let json = r#"[{"tag_name":"v0.5.0-beta.1","assets":[
            {"browser_download_url":"https://example.com/a.deb"},
            {"browser_download_url":"https://example.com/a.AppImage"},
            {"browser_download_url":"https://example.com/SHA256SUMS"}]},
            {"tag_name":"v0.4.0","assets":[]}]"#;
        let (tag, url, sums) = find_release(json).expect("wydanie");
        assert_eq!(tag, "v0.5.0-beta.1");
        assert!(url.ends_with(".AppImage"));
        assert!(sums.is_some_and(|s| s.ends_with("SHA256SUMS")));
    }
}
