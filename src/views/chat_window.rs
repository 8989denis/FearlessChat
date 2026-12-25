use crate::components::{Avatar, Markdown, Modal, StoryAvatar, VerifiedBadge};
use crate::messaging::{self, is_self_contact};
use crate::model::{
    Attachment, ChatMessage, DayLabel, Delivery, ReplyInfo, State, format_day, format_time,
};
use crate::nav::use_navigation;
use crate::views::ExportModal;
use crate::state::NET_LAST_ERROR;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;
use dioxus_i18n::tid;
use std::collections::{HashMap, HashSet};

// Rozmiar załącznika nie ma limitu: duże pliki jadą mixnetem jako kawałki
// (PAYLOAD_CHUNK), a jedynym ograniczeniem jest pamięć urządzenia.


/// Media w dymku pokazujemy do 2 MB zdalnie; w notatniku do siebie znacznie więcej.
const MAX_INLINE_BYTES: usize = 2_000_000;
const MAX_SELF_INLINE: usize = 128 * 1024 * 1024;

/// Gotowe tła czatu (id, klucz i18n).
const WALLPAPERS: &[(&str, &str)] = &[
    ("", "wall-default"),
    ("aurora", "wall-aurora"),
    ("dusk", "wall-dusk"),
    ("mint", "wall-mint"),
    ("rose", "wall-rose"),
    ("amber", "wall-amber"),
];

const EMOJIS: &[&str] = &[
    // miny
    "😀", "😄", "😁", "😅", "😂", "🙂", "😉", "😊", "😍", "😘", "😎", "🤔", "😐", "😴",
    "😢", "😭", "😡", "🥳", "🤗", "😇", "🤩", "😋", "😜", "🫠", "🥶", "🥵", "😱", "🤯",
    // gesty
    "👍", "👎", "👏", "🙏", "💪", "👋", "🤝", "🫶", "👌", "✌️", "🤞", "🖐️",
    // serca i symbole
    "❤️", "💜", "💙", "💚", "💛", "🧡", "🤍", "🖤", "💔", "🔥", "✨", "💫", "🎉", "🎂",
    "☕", "🍕", "🌙", "☀️", "⭐", "🌈", "🌸", "🌹", "🍀",
    // zwierzęta
    "🐱", "🐶", "🦊", "🐻", "🐼", "🐸", "🦄", "🐝",
    // przedmioty
    "🚀", "📚", "🎵", "🎮", "⚽", "🏀", "🍺", "🍷", "🍫", "💻", "📱", "🔒", "🗝️", "💡",
    "📸", "🎧", "🛡️", "⚡", "🧿", "🎯",
];

/// Rodzaj tła czatu zapisanego w `Contact::wallpaper`.
enum Wall {
    Preset(String),
    Color(String),
    Image(String),
    Video(String),
}

fn parse_wallpaper(raw: &str) -> Wall {
    if let Some(url) = raw.strip_prefix("img:") {
        Wall::Image(url.to_string())
    } else if let Some(url) = raw.strip_prefix("vid:") {
        Wall::Video(url.to_string())
    } else if raw.starts_with('#') {
        Wall::Color(raw.to_string())
    } else {
        Wall::Preset(raw.to_string())
    }
}

/// Uzupełnia typ MIME, gdy systemowy wybór pliku go nie poda (typowe na
/// desktopie): rozpoznanie po rozszerzeniu. Bez tego zdjęcia z dysku
/// pokazywały się jako zwykły plik z przyciskiem „Open”.
pub(crate) fn guess_mime(name: &str, given: String) -> String {
    // Desktop często podaje "application/octet-stream" – to nie jest informacja.
    if given.contains('/') && !given.is_empty() && given != "application/octet-stream" {
        return given;
    }
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    let guessed = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mp3" => "audio/mpeg",
        "ogg" | "oga" => "audio/ogg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "pdf" => "application/pdf",
        "txt" => "text/plain",
        _ => "application/octet-stream",
    };
    guessed.to_string()
}

/// Rozpoznaje typ pliku po nagłówku bajtów - niezależnie od systemu i jego zgadywania.
/// To naprawia .jpg/.png/.gif/.webp na desktopie, gdzie okno wyboru pliku
/// często nie podaje typu.
pub(crate) fn sniff_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return Some("image/x-icon");
    }
    if bytes.starts_with(b"BM") {
        return Some("image/bmp");
    }
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        return Some("video/mp4");
    }
    if bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Some("video/webm");
    }
    if bytes.starts_with(b"OggS") {
        return Some("audio/ogg");
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        return Some("audio/wav");
    }
    if bytes.starts_with(b"ID3") {
        return Some("audio/mpeg");
    }
    if bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0 {
        return Some("audio/mpeg");
    }
    if bytes.starts_with(b"%PDF") {
        return Some("application/pdf");
    }
    None
}

/// Bajty załącznika. Duży plik z dysku czytamy w osobnym wątku, żeby
/// przewijanie historii z filmami nie zamrażało UI.
async fn read_attachment(attachment: Attachment) -> Option<Vec<u8>> {
    if attachment.external_ref().is_none() {
        return Some(attachment.data);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        crate::media::resolve(&attachment)
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::media::resolve(&attachment)
    }
}

/// Czyta tekst na głos syntezą mowy systemu.
fn speak(text: &str) {
    crate::platform::speak(text);
}

/// Typ nagrania głosowego po nagłówku bajtów (WebM/Ogg/MP4).
fn audio_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        "audio/webm"
    } else if bytes.starts_with(b"OggS") {
        "audio/ogg"
    } else if bytes.len() > 8 && &bytes[4..8] == b"ftyp" {
        "audio/mp4"
    } else {
        "audio/webm"
    }
}

/// MIME tylko z bezpiecznych znaków – jest wstawiany do kodu JS jako napis.
fn safe_mime(mime: &str) -> String {
    let cleaned: String = mime
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '+' | '-' | '.'))
        .collect();
    if cleaned.is_empty() {
        "application/octet-stream".to_string()
    } else {
        cleaned
    }
}

/// Data URL z bajtów załącznika.
pub(crate) fn data_url(mime: &str, bytes: &[u8]) -> String {
    let mime = safe_mime(mime);
    format!("data:{mime};base64,{}", STANDARD.encode(bytes))
}

/// Otwiera plik w aplikacji systemowej (pobranie przez blob URL).
fn download_file(attachment: &Attachment) {
    let Some(bytes) = crate::media::resolve(attachment) else {
        *crate::state::NET_LAST_ERROR.write() = Some(tid!("media-unavailable").to_string());
        return;
    };
    let b64 = STANDARD.encode(&bytes);
    let mime = safe_mime(&attachment.mime);
    let js = format!(
        r#"
        (() => {{
            const bin = atob("{b64}");
            const arr = new Uint8Array(bin.length);
            for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
            const blob = new Blob([arr], {{ type: "{mime}" }});
            const a = document.createElement('a');
            a.href = URL.createObjectURL(blob);
            a.download = {name:?};
            document.body.appendChild(a);
            a.click();
            a.remove();
            URL.revokeObjectURL(a.href);
        }})();
        "#,
        b64 = b64,
        mime = mime,
        name = attachment.name,
    );
    let _ = document::eval(&js);
}

/// Otwarta rozmowa z jednym kontaktem. Wiadomości są per tożsamość i kontakt;
/// dla kontaktu „ze sobą” nic nie opuszcza urządzenia.
#[component]
pub fn ChatWindow() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let mut wall_error = use_signal(|| false);
    let mut wallpaper_open = use_signal(|| false);
    let mut lightbox = use_signal(|| Option::<String>::None);
    let mut call_open = use_signal(|| Option::<&'static str>::None);
    let mut call_status = use_signal(|| "idle".to_string());
    let visible = use_signal(|| 40usize);
    // Wyszukiwanie w otwartym czacie: Some(zapytanie) = pasek widoczny.
    let mut chat_search = use_signal(|| Option::<String>::None);
    let mut files_open = use_signal(|| false);
    let mut ttl_open = use_signal(|| false);
    let mut profile_open = use_signal(|| false);
    let mut profile_confirm = use_signal(|| false);
    // Akcje wiadomości pokazujemy po przytrzymaniu (jak w Messengerze).
    let mut actions_for = use_signal(|| Option::<String>::None);
    let mut attach_sheet = use_signal(|| false);
    let mut poll_open = use_signal(|| false);
    let mut file_error = use_signal(|| false);
    // Przesunięcie palcem po wiadomości w prawo otwiera te same akcje.
    let mut swipe_start = use_signal(|| (0.0f64, 0.0f64));
    let mut swipe_delta = use_signal(|| 0.0f64);
    let mut swipe_id = use_signal(String::new);
    let mut lightbox_max = use_signal(|| false);
    let mut zoom = use_signal(|| 1.0f64);
    let expanded = use_signal(HashSet::<String>::new);
    let mut members_open = use_signal(|| false);
    let mut export_open = use_signal(|| false);

    // Cache mediów przyrostowo: każdy załącznik kodowany RAZ, nie przy każdym
    // renderze. Zmiana tapety, filtra czy powiększenia nie przelicza historii.
    let media_done = use_signal(HashSet::<String>::new);

    // Wyjście z rozmowy zwalnia blob URL-e - inaczej długi dzień w aplikacji
    // trzymałby w pamięci wszystkie obejrzane obrazki i filmy.
    use_drop(|| {
        let _ = document::eval(
            "try { if (window.__voiceRec && window.__voiceRec.state === 'recording') window.__voiceRec.stop(); } catch (e) {} if (window.__callStream) { window.__callStream.getTracks().forEach(t => t.stop()); window.__callStream = null; } if (window.__media) { for (const k in window.__media) URL.revokeObjectURL(window.__media[k]); window.__media = {}; } if (window.__lbUrl) { URL.revokeObjectURL(window.__lbUrl); window.__lbUrl = null; }",
        );
    });

    use_effect(move || {
        // Doczytane po przewinięciu na górę elementy (visible) muszą dostać
        // źródła od razu; bez tej zależności czekałyby na przypadkową zmianę stanu.
        let _ = visible();
        let cid = nav.chat().unwrap_or_default();
        let snapshot = state.read();
        let self_chat = snapshot
            .contact(&cid)
            .map(|c| is_self_contact(&snapshot, c))
            .unwrap_or(false);
        let cap = if self_chat { MAX_SELF_INLINE } else { MAX_INLINE_BYTES };
        // Duże pliki czytamy z dysku dopiero w osobnym wątku (niżej) -
        // zebranie historii nie blokuje UI nawet przy ogromnych filmach.
        let media: Vec<(String, String, Attachment)> = snapshot
            .messages_for(&cid)
            .into_iter()
            .filter_map(|message| {
                let attachment = message.attachment.as_ref()?;
                if attachment.size_bytes() > cap as u64
                    || media_done.peek().contains(&message.id)
                {
                    return None;
                }
                Some((message.id.clone(), attachment.mime.clone(), attachment.clone()))
            })
            .collect();
        let ids: Vec<String> = snapshot
            .messages_for(&cid)
            .into_iter()
            .filter(|m| m.attachment.is_some())
            .map(|m| m.id.clone())
            .collect();
        drop(snapshot);

        let list = ids
            .iter()
            .map(|id| format!("\"media-{id}\""))
            .collect::<Vec<_>>()
            .join(",");
        let mut done = media_done;
        spawn(async move {
            for (id, mime, attachment) in media {
                let Some(bytes) = read_attachment(attachment).await else {
                    done.write().insert(id.clone());
                    continue;
                };
                done.write().insert(id.clone());
                let mime = safe_mime(&mime);
                let b64 = STANDARD.encode(&bytes);
                let js = format!(
                    r#"
                    (() => {{
                        window.__media = window.__media || {{}};
                        if (!window.__media["media-{id}"]) {{
                            const bin = atob("{b64}");
                            const arr = new Uint8Array(bin.length);
                            for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
                            window.__media["media-{id}"] = URL.createObjectURL(new Blob([arr], {{ type: "{mime}" }}));
                        }}
                    }})();
                    "#
                );
                let _ = document::eval(&js);
            }
            // Przypnij źródła (krótkie blob: URL) do elementów, także po re-renderze.
            let js = format!(
                "window.__media = window.__media || {{}}; for (const id of [{list}]) {{ const el = document.getElementById(id); if (el && !el.src && window.__media[id]) el.src = window.__media[id]; }} window.__voiceWireAll && window.__voiceWireAll(); window.__drawVoiceWaves && window.__drawVoiceWaves();"
            );
            let _ = document::eval(VOICE_WIRE_JS);
            let _ = document::eval(&js);
        });
    });

    // Przewinięcie historii na górę doczytuje starsze wiadomości (jak w Matrix).
    // Ten sam skrypt pilnuje też, żeby lista została przy najnowszych: treść
    // rośnie po wczytaniu obrazków i podświetlenia kodu, więc dosuwamy do dołu,
    // dopóki użytkownik sam nie odjedzie w górę.
    use_hook(move || {
        let mut visible = visible;
        spawn(async move {
            let mut eval = document::eval(
                r#"
                window.__soulsPin = window.__soulsPin || ((el) => {
                    if (!el) return;
                    if (el.scrollHeight - el.scrollTop - el.clientHeight < 160) {
                        el.scrollTop = el.scrollHeight;
                    }
                });
                (function bind(attempts) {
                    const el = document.getElementById('messages');
                    if (!el) {
                        if (attempts > 0) setTimeout(() => bind(attempts - 1), 100);
                        return;
                    }
                    if (el.__soulsBound) return;
                    el.__soulsBound = true;
                    el.addEventListener('scroll', () => {
                        if (el.scrollTop < 60) dioxus.send('top');
                    });
                    new MutationObserver(() => window.__soulsPin(el))
                        .observe(el, { childList: true, subtree: true });
                    // Obrazki i filmy rosną po załadowaniu.
                    el.addEventListener('load', () => window.__soulsPin(el), true);
                })(20);
                "#,
            );
            while eval.recv::<String>().await.is_ok() {
                visible.set(visible() + 40);
            }
        });
    });

    let contact_id = nav.chat().unwrap_or_default();
    let Some(contact) = state.read().contact(&contact_id).cloned() else {
        return rsx! {
            div { class: "page",
                div { class: "empty",
                    h2 { {tid!("chat-not-found")} }
                    button {
                        class: "btn btn-primary",
                        r#type: "button",
                        onclick: move |_| nav.chat.set(None),
                        {tid!("common-back")}
                    }
                }
            }
        };
    };

    let is_self = is_self_contact(&state.read(), &contact);
    let my_avatar = if is_self {
        let snap = state.read();
        snap.active_identity()
            .and_then(|i| snap.extensions().identity_avatars.get(&i.id).cloned())
            .unwrap_or_default()
    } else {
        String::new()
    };
    let is_group = contact.is_collective();
    let is_channel = contact.is_channel();
    // W kanale pisze tylko właściciel; subskrybent czyta.
    let channel_readonly = is_channel && !contact.owner.is_empty();
    let member_count = contact.members.len();
    let block_gifs = state.read().block_gifs;
    let wallpaper_raw = contact.wallpaper.clone();
    let wall = parse_wallpaper(&wallpaper_raw);

    let (messages_class, messages_style) = match &wall {
        Wall::Color(color) => ("messages".to_string(), format!("background: {color};")),
        Wall::Image(url) => (
            "messages".to_string(),
            format!(
                "background-image: url(\"{url}\"); background-size: cover; background-position: center;"
            ),
        ),
        Wall::Video(_) => ("messages wall-video-over".to_string(), String::new()),
        Wall::Preset(id) if id.is_empty() => {
            ("messages wall-default".to_string(), String::new())
        }
        Wall::Preset(id) => (format!("messages wall-{id}"), String::new()),
    };

    // Indeks wyszukiwania: treść wiadomości małymi literami liczymy raz na
    // zmianę historii, a nie od nowa przy każdym znaku w polu.
    let search_index = use_memo(move || {
        let snapshot = state.read();
        snapshot
            .messages
            .iter()
            .map(|m| (m.id.clone(), m.body.to_lowercase()))
            .collect::<HashMap<String, String>>()
    });

    // Wiadomości czytamy przez referencje - bez kopiowania całego stanu
    // (z załącznikami) przy każdym renderze.
    let snapshot = state.read();
    let messages: Vec<&ChatMessage> = snapshot.messages_for(&contact_id);
    let messages: Vec<&ChatMessage> = match chat_search() {
        Some(query) if !query.trim().is_empty() => {
            let query = query.to_lowercase();
            let index = search_index.read();
            messages
                .into_iter()
                .filter(|m| index.get(&m.id).is_some_and(|body| body.contains(&query)))
                .collect()
        }
        _ => messages,
    };
    let total = messages.len();
    // Jak w Matrix: najnowsze od razu, starsze doczytujemy przyciskiem.
    let start = total.saturating_sub(visible());
    let mut items: Vec<(Option<String>, &ChatMessage)> = Vec::new();
    let mut last_day = String::new();
    for message in &messages[start..] {
        // A vote is counted inside the poll card, not shown as a message.
        if crate::messaging::decode_vote_text(&message.body).is_some() {
            continue;
        }
        let day = match format_day(message.ts) {
            DayLabel::Today => tid!("day-today").to_string(),
            DayLabel::Yesterday => tid!("day-yesterday").to_string(),
            DayLabel::Date(date) => date,
        };
        let label = if day != last_day {
            last_day = day.clone();
            Some(day)
        } else {
            None
        };
        items.push((label, message));
    }

    let is_native = cfg!(feature = "native");
    // Rozszerzenia parsujemy raz na widok: presence, znikające wiadomości
    // i odpowiedzi czytają ten sam blob MessagePack zamiast dekodować go w kółko.
    let extensions = snapshot.extensions();
    let presence_map = &extensions.presence;
    let online = crate::model::is_online(&contact, presence_map);
    let last_seen = presence_map.get(&contact.id).copied().unwrap_or(0);
    let presence = if online {
        Some(tid!("presence-online").to_string())
    } else if last_seen > 0 && !is_group && !is_channel {
        let secs = (crate::model::now() - last_seen).max(0);
        Some(if secs < 60 {
            tid!("presence-just-now").to_string()
        } else if secs < 3600 {
            tid!("presence-last-seen", time: format!("{} min", secs / 60)).to_string()
        } else if secs < 86_400 {
            tid!("presence-last-seen", time: format!("{} h", secs / 3600)).to_string()
        } else {
            tid!("presence-last-seen", time: format!("{} d", secs / 86_400)).to_string()
        })
    } else {
        None
    };
    let subtitle = if is_self {
        tid!("chat-self-sub").to_string()
    } else if let Some(presence) = presence {
        presence
    } else if is_channel {
        if channel_readonly {
            tid!("chat-channel-sub").to_string()
        } else {
            tid!("chat-channel-owner-sub").to_string()
        }
    } else if is_group {
        tid!("chat-group-sub", count: member_count as i64).to_string()
    } else if is_native {
        tid!("chat-private").to_string()
    } else {
        tid!("chat-preview-mode").to_string()
    };
    // Znikające wiadomości w tej rozmowie (0 = wyłączone).
    let disappearing = extensions
        .disappearing
        .get(&contact_id)
        .copied()
        .unwrap_or(0);
    let subtitle = if disappearing > 0 {
        format!("{subtitle} · ⏱ {}", crate::views::time_left(disappearing as i64))
    } else {
        subtitle
    };

    let cid = contact_id.clone();
    let bridge_cid = contact_id.clone();
    // Plik wybrany natywnym mostem (most jest globalny w Shell): czat albo tapeta.
    use_effect(move || {
        let Some((purpose, path, name, mime)) = crate::state::PICKED_FILE() else {
            return;
        };
        if purpose != "file-input" && purpose != "wall-file-input" {
            return;
        }
        *crate::state::PICKED_FILE.write() = None;
        let cid = bridge_cid.clone();
        spawn(async move {
            if purpose == "wall-file-input" {
                apply_picked_wallpaper(state, cid, path, mime).await;
            } else {
                deliver_picked_file(state, cid, path, name, mime).await;
            }
        });
    });

    // Odpowiedź (cytowanie) i edycja wiadomości.
    let mut reply_target = use_signal(|| Option::<ReplyInfo>::None);
    let mut editing = use_signal(|| Option::<String>::None);
    let edit_draft = use_signal(String::new);

    let send = Callback::new(move |raw: String| {
        // Bez limitu długości: długie wiadomości jadą mixnetem jako kawałki.
        let text = raw.trim().to_string();
        if text.is_empty() {
            return;
        }
        // Tylko potrzebne pola - bez kopiowania całego stanu z mediami.
        let (identity_id, self_chat) = {
            let snapshot = state.peek();
            let Some(identity) = snapshot.active_identity() else {
                return;
            };
            let Some(target) = snapshot.contact(&cid) else {
                return;
            };
            (identity.id.clone(), is_self_contact(&snapshot, target))
        };
        let delivery = if self_chat { Delivery::Local } else { Delivery::Pending };
        let message_id = state
            .write()
            .add_message(&identity_id, &cid, &text, true, delivery, None);
        let mut reply_target = reply_target;
        if let Some(reply) = reply_target.write().take() {
            state.write().set_reply(&message_id, reply);
        }
        if !self_chat {
            // Wyśle od razu (jeśli MLS gotowy) albo po ustanowieniu grupy.
            messaging::ensure_handshake(state, &cid);
        }
    });

    // Czytanie na głos nowych wiadomości przychodzących (osoby niewidome).
    // Pamiętamy najnowszą przeczytaną wiadomość jako (ts, id) - kolejność
    // w wektorze nie musi być chronologiczna, więc porównujemy po czasie.
    let mut last_spoken = use_signal(|| Option::<(i64, String)>::None);
    let mut spoken_chat = use_signal(String::new);
    use_effect(move || {
        let cid = nav.chat().unwrap_or_default();
        let snapshot = state.read();
        let read_aloud = snapshot.extensions().read_aloud.unwrap_or(false);
        let newest = snapshot
            .messages
            .iter()
            .filter(|m| m.contact_id == cid && !m.outgoing)
            .max_by_key(|m| m.ts)
            .map(|m| (m.ts, m.id.clone(), m.body.clone()));
        drop(snapshot);
        // Otwarcie czatu tylko zapamiętuje najnowszą - istniejących nie czytamy.
        if spoken_chat() != cid {
            spoken_chat.set(cid);
            last_spoken.set(newest.as_ref().map(|(ts, id, _)| (*ts, id.clone())));
            return;
        }
        let Some((ts, id, body)) = newest else {
            return;
        };
        // Wyłączone czytanie też zapamiętuje - włączenie nie odczyta starych.
        // Zapis tylko przy zmianie: set() zawsze powiadamia subskrybentów.
        if !read_aloud {
            if last_spoken() != Some((ts, id.clone())) {
                last_spoken.set(Some((ts, id)));
            }
            return;
        }
        let fresh = match last_spoken() {
            Some((last_ts, last_id)) => (ts, id.clone()) > (last_ts, last_id),
            None => true,
        };
        if fresh {
            last_spoken.set(Some((ts, id)));
            speak(&body);
        }
    });

    // Znikające wiadomości: sprzątamy tylko wtedy, gdy coś faktycznie wygasło
    // (każdy zapis stanu to zapis całej bazy).
    use_effect(move || {
        let _ = state.read();
        let now = crate::model::now();
        let settings = state.peek().extensions().disappearing;
        let expired = state.peek().messages.iter().any(|m| {
            settings
                .get(&m.contact_id)
                .map(|ttl| *ttl > 0 && m.ts + *ttl as i64 <= now)
                .unwrap_or(false)
        });
        if expired {
            state.write().expire_messages(now);
        }
    });

    // Po każdej zmianie stanu przewiń listę na dół (nowa wiadomość, otwarcie
    // czatu). Od razu, po klatce i po chwili - treść (obrazy, kod) rośnie
    // dopiero po pierwszym renderze.
    use_effect(move || {
        let _ = state.read();
        let _ = nav.chat();
        let _ = document::eval(
            r#"
            const jump = () => {
                const el = document.getElementById('messages');
                if (el) el.scrollTop = el.scrollHeight;
            };
            jump();
            requestAnimationFrame(jump);
            setTimeout(jump, 150);
            "#,
        );
    });

    // Podgląd kamery/mikrofonu: pobierz strumień po otwarciu, zatrzymaj po zamknięciu.
    use_effect(move || {
        match call_open() {
            Some(kind) => {
                let want_video = kind == "video";
                let js = format!(
                    r#"
                    (async () => {{
                        try {{
                            const stream = await navigator.mediaDevices.getUserMedia({{ audio: true, video: {want_video} }});
                            window.__callStream = stream;
                            const v = document.getElementById('call-preview');
                            if (!v) {{
                                // Okno zamknięto, zanim zdążyliśmy podłączyć podgląd.
                                stream.getTracks().forEach(t => t.stop());
                                window.__callStream = null;
                                dioxus.send('closed');
                                return;
                            }}
                            v.srcObject = stream;
                            await v.play().catch(() => {{}});
                            dioxus.send('ok');
                        }} catch (e) {{
                            dioxus.send('err:' + (e && e.message ? e.message : 'unknown'));
                        }}
                    }})();
                    "#
                );
                let mut eval = document::eval(&js);
                spawn(async move {
                    let mut call_status = call_status;
                    if let Ok(msg) = eval.recv::<String>().await {
                        call_status.set(msg);
                    }
                });
            }
            None => {
                // Element mógł już zniknąć z DOM - strumień trzymamy też globalnie.
                let _ = document::eval(
                    "if (window.__callStream) { window.__callStream.getTracks().forEach(t => t.stop()); window.__callStream = null; } document.getElementById('call-preview')?.srcObject?.getTracks().forEach(t => t.stop());",
                );
            }
        }
    });

    // Data URL obrazu w powiększeniu liczymy raz na otwartą wiadomość
    // (use_memo), a nie od nowa przy każdym renderze - duże zdjęcia to
    // megabajty base64, a wynik jest potrzebny tylko gałęzi obrazu.
    let lightbox_image = use_memo(move || {
        let mid = lightbox()?;
        let snapshot = state.peek();
        let attachment = snapshot
            .messages
            .iter()
            .find(|m| m.id == mid)
            .and_then(|m| m.attachment.as_ref())?;
        if !attachment.mime.starts_with("image/") {
            return None;
        }
        let bytes = crate::media::resolve(attachment)?;
        Some(data_url(&attachment.mime, &bytes))
    });

    // Wideo/audio w powiększeniu: data URL bywa czarny w WebView, więc
    // ustawiamy blob URL (ten sam mechanizm co przy pobieraniu plików).
    // Efekt zależy tylko od lightbox() - zmiany stanu nie resetują odtwarzania.
    use_effect(move || {
        let Some(mid) = lightbox() else {
            // Zamknięcie podglądu zwalnia ostatni blob URL.
            let _ = document::eval(
                "if (window.__lbUrl) { URL.revokeObjectURL(window.__lbUrl); window.__lbUrl = null; }",
            );
            return;
        };
        let attachment = {
            let snapshot = state.peek();
            snapshot
                .messages
                .iter()
                .find(|m| m.id == mid)
                .and_then(|m| m.attachment.as_ref())
                .cloned()
        };
        let Some(attachment) = attachment else {
            return;
        };
        let mime = safe_mime(&attachment.mime);
        if !(mime.starts_with("video/") || mime.starts_with("audio/")) {
            return;
        }
        spawn(async move {
            let bytes = read_attachment(attachment).await;
            // Podgląd mógł w międzyczasie zostać zamknięty albo zmieniony.
            if lightbox.peek().as_deref() != Some(mid.as_str()) {
                return;
            }
            let Some(bytes) = bytes else {
                return;
            };
            let b64 = STANDARD.encode(&bytes);
            let js = format!(
                r#"
                (() => {{
                    const bin = atob("{b64}");
                    const arr = new Uint8Array(bin.length);
                    for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
                    const url = URL.createObjectURL(new Blob([arr], {{ type: "{mime}" }}));
                    if (window.__lbUrl) URL.revokeObjectURL(window.__lbUrl);
                    window.__lbUrl = url;
                    const el = document.getElementById('lightbox-media');
                    if (el) {{
                        el.src = url;
                        if (window.__mediaTime) {{
                            el.addEventListener('loadedmetadata', () => {{
                                try {{ el.currentTime = window.__mediaTime; }} catch (e) {{}}
                            }}, {{ once: true }});
                        }}
                        el.play().catch(() => {{}});
                    }}
                }})();
                "#
            );
            let _ = document::eval(&js);
        });
    });

    use_hook(|| {
        let _ = document::eval(VOICE_WIRE_JS);
    });

    let back = move |_| nav.chat.set(None);
    let e2ee_ready = self_ready(&state, &contact_id);

    // Ustawianie tła: każdy handler bierze własną kopię id kontaktu i sygnału.
    let wall_image = matches!(wall, Wall::Image(_));
    let wall_video = matches!(wall, Wall::Video(_));
    let wall_video_url = match &wall {
        Wall::Video(url) => Some(url.clone()),
        _ => None,
    };

    // Wiadomość wybrana przytrzymaniem albo przesunięciem - pokazywana
    // w dolnym arkuszu akcji (poza listą, bo wiersze mają contain).
    let action_message = actions_for()
        .and_then(|id| state.read().messages.iter().find(|m| m.id == id).cloned());
    rsx! {
        div { class: "chat-shell",
            header { class: "chat-head",
                button {
                    class: "icon-btn",
                    r#type: "button",
                    aria_label: tid!("common-back"),
                    title: tid!("common-back"),
                    onclick: back,
                    svg {
                        view_box: "0 0 24 24",
                        width: "22",
                        height: "22",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2.2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M15 5 8 12l7 7" }
                    }
                }
                StoryAvatar { contact_id: contact.id.clone(), name: contact.name.clone(), seed: contact.seed, size: "sm".to_string(), online, avatar: my_avatar.clone() }
                div {
                    class: "chat-head-main",
                    onclick: move |_| {
                        profile_confirm.set(false);
                        profile_open.set(true);
                    },
                    div { class: "chat-head-name",
                        span { "{contact.name}" }
                        if is_self {
                            span { class: "tag", {tid!("chats-self-tag")} }
                        }
                        VerifiedBadge { verified: contact.verified }
                    }
                    div { class: "chat-head-sub", "{subtitle}" }
                }
                button {
                    class: "icon-btn",
                    r#type: "button",
                    aria_label: tid!("call-audio"),
                    title: tid!("call-audio"),
                    onclick: move |_| {
                        call_status.set("idle".to_string());
                        call_open.set(Some("audio"));
                    },
                    svg {
                        view_box: "0 0 24 24",
                        width: "20",
                        height: "20",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        path { d: "M5 4h4l2 5-2.5 1.5a11 11 0 0 0 5 5L15 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 6a2 2 0 0 1 2-2Z" }
                    }
                }
                button {
                    class: "icon-btn",
                    r#type: "button",
                    aria_label: tid!("call-video"),
                    title: tid!("call-video"),
                    onclick: move |_| {
                        call_status.set("idle".to_string());
                        call_open.set(Some("video"));
                    },
                    svg {
                        view_box: "0 0 24 24",
                        width: "20",
                        height: "20",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        rect { x: "3", y: "6", width: "12", height: "12", rx: "2.5" }
                        path { d: "m15 10 6-3v10l-6-3" }
                    }
                }
            }

            if !is_self && !e2ee_ready && !is_group {
                div { class: "e2ee-banner wait",
                    span { class: "e2ee-icon", "🔓" }
                    span { class: "e2ee-text", {tid!("e2ee-waiting")} }
                    button {
                        class: "btn btn-soft btn-sm",
                        r#type: "button",
                        onclick: {
                            let cid = contact_id.clone();
                            move |_| messaging::retry(state, &cid)
                        },
                        {tid!("e2ee-retry")}
                    }
                }
            }

            if let Some(err) = NET_LAST_ERROR() {
                div { class: "error small toast", style: "margin: 8px 16px 0;",
                    span { "{err}" }
                    button {
                        class: "toast-close",
                        r#type: "button",
                        aria_label: tid!("common-close"),
                        onclick: move |_| *NET_LAST_ERROR.write() = None,
                        "✕"
                    }
                }
            }
            if wall_error() {
                div { class: "error small toast", style: "margin: 8px 16px 0;",
                    span { {tid!("chat-wall-too-big")} }
                    button {
                        class: "toast-close",
                        r#type: "button",
                        aria_label: tid!("common-close"),
                        onclick: move |_| wall_error.set(false),
                        "✕"
                    }
                }
            }

            div { class: "messages-wrap",
                if let Some(url) = wall_video_url.as_ref() {
                    video {
                        class: "wall-video",
                        src: "{url}",
                        autoplay: true,
                        muted: true,
                        loop: true,
                        playsinline: true,
                    }
                }
                if chat_search().is_some() {
                    ChatSearchField {
                        query: chat_search,
                        on_close: move |_| chat_search.set(None),
                    }
                }
                div { class: "{messages_class}", id: "messages", style: "{messages_style}",
                    if items.is_empty() {
                        div { class: "chat-empty",
                            div { class: "empty-glyph small", "✉" }
                            p { {tid!("chat-empty")} }
                        }
                    }
                    for (day, message) in items {
                        div {
                            key: "{message.id}",
                            if let Some(label) = day {
                                div { class: "day-sep", span { "{label}" } }
                            }
                            div { class: if message.outgoing { "bubble-row me" } else { "bubble-row them" },
                                div {
                                    class: if swipe_id() == message.id && swipe_delta() > 0.0 {
                                        "bubble swiping"
                                    } else {
                                        "bubble"
                                    },
                                    style: if swipe_id() == message.id && swipe_delta() > 0.0 {
                                        format!("transform: translateX({}px);", swipe_delta())
                                    } else {
                                        String::new()
                                    },
                                    onpointerdown: {
                                        let mid = message.id.clone();
                                        move |e: PointerEvent| {
                                            let mid = mid.clone();
                                            let point = e.client_coordinates();
                                            swipe_start.set((point.x, point.y));
                                            swipe_id.set(mid.clone());
                                            swipe_delta.set(0.0);
                                            spawn(async move {
                                                // Krótkie czekanie; puszczenie palca anuluje.
                                                let mut eval = document::eval(
                                                    "window.__holdCancel = false; setTimeout(() => { if (!window.__holdCancel) dioxus.send('hold'); }, 420);",
                                                );
                                                if eval.recv::<String>().await.is_ok() {
                                                    crate::devlog::log(format!("ui: message_actions open id={mid}"));
                                                    actions_for.set(Some(mid));
                                                }
                                            });
                                        }
                                    },
                                    onpointermove: {
                                        let mid = message.id.clone();
                                        move |e: PointerEvent| {
                                            if swipe_id() != mid {
                                                return;
                                            }
                                            let point = e.client_coordinates();
                                            let (start_x, start_y) = swipe_start();
                                            let dx = point.x - start_x;
                                            let dy = point.y - start_y;
                                            // Poziomy gest w prawo wygrywa z pionowym przewijaniem.
                                            if dx > 0.0 && dx.abs() > dy.abs() {
                                                swipe_delta.set(dx.min(72.0));
                                                let _ = document::eval("window.__holdCancel = true;");
                                            }
                                        }
                                    },
                                    onpointerup: {
                                        let mid = message.id.clone();
                                        move |_| {
                                            let _ = document::eval("window.__holdCancel = true;");
                                            if swipe_delta() > 48.0 {
                                                crate::devlog::log(format!("ui: message_actions open id={mid}"));
                                                actions_for.set(Some(mid.clone()));
                                            }
                                            swipe_delta.set(0.0);
                                            swipe_id.set(String::new());
                                        }
                                    },
                                    onpointerleave: move |_| {
                                        let _ = document::eval("window.__holdCancel = true;");
                                        swipe_delta.set(0.0);
                                        swipe_id.set(String::new());
                                    },
                                    if let Some(reply) = extensions.replies.get(&message.id) {
                                        div { class: "reply-quote",
                                            span { class: "reply-name", "{reply.name}" }
                                            span { class: "reply-snippet", "{reply.snippet}" }
                                        }
                                    }
                                    if let Some(attachment) = &message.attachment {
                                        {
                                            let mime = attachment.mime.clone();
                                            let inline = if is_self {
                                                attachment.size_bytes() <= MAX_SELF_INLINE as u64
                                            } else {
                                                attachment.size_bytes() <= MAX_INLINE_BYTES as u64
                                            };
                                            let is_image = mime.starts_with("image/");
                                            let is_audio = mime.starts_with("audio/");
                                            let is_video = mime.starts_with("video/");
                                            let media = is_image || is_audio || is_video;
                                            let mid = message.id.clone();
                                            let mid_expand = message.id.clone();
                                            let mid_toggle = message.id.clone();
                                            let download_copy = attachment.clone();
                                            let ext = attachment
                                                .name
                                                .rsplit('.')
                                                .next()
                                                .unwrap_or("")
                                                .to_ascii_lowercase();
                                            let is_text = mime.starts_with("text/")
                                                || mime.contains("json")
                                                || matches!(
                                                    ext.as_str(),
                                                    "txt" | "md" | "json" | "csv" | "rs" | "toml" | "yaml"
                                                        | "yml" | "log" | "xml" | "html" | "css" | "js" | "ts"
                                                        | "py" | "sh" | "ini"
                                                );
                                            let text_body = if is_text && attachment.size_bytes() <= 300_000 {
                                                crate::media::resolve(attachment)
                                                    .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
                                            } else {
                                                None
                                            };
                                            let is_open = expanded().contains(&message.id);
                                            let sender = if message.outgoing {
                                                tid!("chats-you-prefix").to_string()
                                            } else {
                                                contact.name.clone()
                                            };
                                            rsx! {
                                                if inline && media {
                                                    div { class: "bubble-media",
                                                        if is_image {
                                                            img {
                                                                id: "media-{message.id}",
                                                                alt: "{attachment.name}",
                                                                loading: "lazy",
                                                                onclick: move |_| lightbox.set(Some(mid.clone())),
                                                            }
                                                        } else if is_audio {
                                                            div { class: "voice-msg", id: "voice-{message.id}",
                                                                button {
                                                                    class: "icon-btn voice-play",
                                                                    id: "voice-btn-{message.id}",
                                                                    r#type: "button",
                                                                    aria_label: tid!("chat-play"),
                                                                    onclick: {
                                                                        let mid = message.id.clone();
                                                                        move |_| {
                                                                            let _ = document::eval(&format!(
                                                                                "window.__voiceWire && window.__voiceWire('{mid}'); const a=document.getElementById('media-{mid}'); if(a){{ if(a.paused) a.play(); else a.pause(); }}"
                                                                            ));
                                                                        }
                                                                    },
                                                                    svg { class: "voice-icon play", view_box: "0 0 24 24", width: "20", height: "20", fill: "currentColor",
                                                                        path { d: "M8 5v14l11-7z" }
                                                                    }
                                                                    svg { class: "voice-icon stop", view_box: "0 0 24 24", width: "20", height: "20", fill: "currentColor",
                                                                        rect { x: "6", y: "6", width: "12", height: "12", rx: "2" }
                                                                    }
                                                                }
                                                                div { class: "voice-body",
                                                                    div { class: "voice-wave-wrap",
                                                                        canvas {
                                                                            class: "voice-wave",
                                                                            id: "wave-{message.id}",
                                                                            width: "440",
                                                                            height: "56",
                                                                        }
                                                                        input {
                                                                            class: "voice-seek voice-seek-overlay",
                                                                            id: "voice-seek-{message.id}",
                                                                            r#type: "range",
                                                                            min: "0",
                                                                            max: "1000",
                                                                            value: "0",
                                                                            oninput: {
                                                                                let mid = message.id.clone();
                                                                                move |_| {
                                                                                    let _ = document::eval(&format!(
                                                                                        "window.__voiceWire && window.__voiceWire('{mid}'); const a=document.getElementById('media-{mid}'); const r=document.getElementById('voice-seek-{mid}'); if(a&&r){{ const d=(isFinite(a.duration)&&a.duration>0&&a.duration<86400)?a.duration:(a.__dur||0); if(d>0) a.currentTime=d*(r.value/1000); }}"
                                                                                    ));
                                                                                }
                                                                            },
                                                                        }
                                                                    }
                                                                    div { class: "voice-times",
                                                                        span { id: "voice-time-{message.id}", "0:00" }
                                                                        span { class: "voice-dur", id: "voice-dur-{message.id}", "--:--" }
                                                                    }
                                                                }
                                                                div { class: "voice-speed-wrap",
                                                                    button {
                                                                        class: "voice-speed",
                                                                        id: "voice-speed-{message.id}",
                                                                        r#type: "button",
                                                                        aria_label: "Prędkość",
                                                                        onclick: {
                                                                            let mid = message.id.clone();
                                                                            move |_| {
                                                                                let _ = document::eval(&format!("window.__voiceSpeedClick && window.__voiceSpeedClick('{mid}')"));
                                                                            }
                                                                        },
                                                                        onmounted: {
                                                                            let mid = message.id.clone();
                                                                            move |_| {
                                                                                let _ = document::eval(&format!("window.__voiceSpeedHold && window.__voiceSpeedHold('{mid}')"));
                                                                            }
                                                                        },
                                                                        "1×"
                                                                    }
                                                                    div { class: "speed-pop", id: "speed-pop-{message.id}",
                                                                        div { class: "speed-pop-val", id: "speed-pop-val-{message.id}", "1×" }
                                                                        input {
                                                                            id: "speed-slider-{message.id}",
                                                                            r#type: "range",
                                                                            min: "0",
                                                                            max: "100",
                                                                            value: "50",
                                                                        }
                                                                    }
                                                                }
                                                                audio { id: "media-{message.id}", class: "voice-audio", preload: "metadata" }
                                                            }
                                                        } else if is_video {
                                                            video { id: "media-{message.id}", autoplay: true, muted: true, r#loop: true, playsinline: true, preload: "auto" }
                                                        }
                                                        if !is_image && !is_audio {
                                                            button {
                                                                class: "media-expand",
                                                                r#type: "button",
                                                                aria_label: tid!("chat-media-expand"),
                                                                title: tid!("chat-media-expand"),
                                                                onclick: move |_| {
                                                                    // Bez podwójnego audio: pauza w dymku + ta sama klatka.
                                                                    let _ = document::eval(
                                                                        "const m=document.querySelector('.bubble-media video, .bubble-media audio'); if(m){ window.__mediaTime=m.currentTime||0; m.pause(); }",
                                                                    );
                                                                    lightbox.set(Some(mid_expand.clone()));
                                                                },
                                                                "⤢"
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    div { class: "file-card",
                                                        span { class: "file-glyph",
                                                            if media { "🎞" } else if is_text { "📃" } else { "📄" }
                                                        }
                                                        div { class: "file-info",
                                                            span { class: "file-name", "{attachment.name}" }
                                                            span { class: "file-size", "{attachment.size_label()} · {mime}" }
                                                            span { class: "file-meta",
                                                                {tid!("file-from", name: sender, time: format_time(message.ts))}
                                                            }
                                                        }
                                                        button {
                                                            class: "btn btn-soft btn-sm",
                                                            r#type: "button",
                                                            aria_label: tid!("chat-file-open"),
                                                            title: tid!("chat-file-open"),
                                                            onclick: move |_| download_file(&download_copy),
                                                            "⤓"
                                                        }
                                                    }
                                                    if let Some(body) = text_body {
                                                        div { class: "text-preview",
                                                            pre { class: if is_open { "expanded" } else { "" },
                                                                if is_open { "{body}" } else { "{short_text(&body)}" }
                                                            }
                                                            button {
                                                                class: "btn btn-ghost btn-sm",
                                                                r#type: "button",
                                                                onclick: move |_| {
                                                                    let id = mid_toggle.clone();
                                                                    let mut set = expanded;
                                                                    if set().contains(&id) {
                                                                        set.write().remove(&id);
                                                                    } else {
                                                                        set.write().insert(id);
                                                                    }
                                                                },
                                                                if is_open { {tid!("common-collapse")} } else { {tid!("chat-text-expand")} }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    } else if let Some(poll) =
                                        crate::messaging::PollText::decode(&message.body)
                                    {
                                        {
                                            let uid = poll.uid.clone();
                                            let voter = state
                                                .read()
                                                .active_identity()
                                                .map(|identity| identity.name.clone())
                                                .unwrap_or_default();
                                            rsx! {
                                                PollCard {
                                                    uid: poll.uid.clone(),
                                                    question: poll.question.clone(),
                                                    options: poll.options.clone(),
                                                    on_vote: move |option: usize| {
                                                        send.call(crate::messaging::encode_vote_text(
                                                            &uid, option, &voter,
                                                        ));
                                                    },
                                                }
                                            }
                                        }
                                    } else {
                                        {
                                            let allow_gifs = !block_gifs || is_self || message.outgoing;
                                            rsx! { Markdown { text: message.body.clone(), allow_gifs } }
                                        }
                                    }
                                    if editing() == Some(message.id.clone()) {
                                        EditBox {
                                            key: "{message.id}",
                                            initial: edit_draft(),
                                            on_save: {
                                                let mid = message.id.clone();
                                                move |text: String| {
                                                    state.write().edit_message(&mid, &text);
                                                }
                                            },
                                            on_cancel: move |_| editing.set(None),
                                        }
                                    }
                                    div {
                                        class: if actions_for() == Some(message.id.clone()) { "bubble-meta open" } else { "bubble-meta" },
                                        span { "{format_time(message.ts)}" }
                                        if extensions.edited.contains_key(&message.id) {
                                            span { class: "meta-status", "· ", {tid!("chat-edited")} }
                                        }
                                        if message.outgoing {
                                            span {
                                                class: match message.delivery {
                                                    Delivery::Failed => "meta-status err",
                                                    Delivery::Pending => "meta-status wait",
                                                    _ => "meta-status",
                                                },
                                                title: {match message.delivery {
                                                    Delivery::Pending => tid!("chat-delivery-pending").to_string(),
                                                    Delivery::Sent => tid!("chat-delivery-sent").to_string(),
                                                    Delivery::Failed => tid!("chat-delivery-failed").to_string(),
                                                    Delivery::Local => tid!("chat-delivery-local").to_string(),
                                                }},
                                                aria_label: {match message.delivery {
                                                    Delivery::Pending => tid!("chat-delivery-pending").to_string(),
                                                    Delivery::Sent => tid!("chat-delivery-sent").to_string(),
                                                    Delivery::Failed => tid!("chat-delivery-failed").to_string(),
                                                    Delivery::Local => tid!("chat-delivery-local").to_string(),
                                                }},
                                                {match message.delivery {
                                                    Delivery::Pending => "…",
                                                    Delivery::Sent => "✓",
                                                    Delivery::Failed => "!",
                                                    Delivery::Local => "•",
                                                }}
                                            }
                                        }
                                        if message.outgoing
                                            && let Some((done, total)) = crate::state::SEND_PROGRESS().get(&message.id).copied() {
                                                div {
                                                    class: "send-progress",
                                                    div {
                                                        class: "send-progress-fill",
                                                        style: "width: {done * 100 / total.max(1)}%;",
                                                    }
                                                }
                                                span { class: "meta-status", "{size_label(done)} / {size_label(total)}" }
                                            }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if let Some(message) = action_message {
                SheetBackdrop {
                    on_close: move |_| {
                        crate::devlog::log("ui: message_actions backdrop -> close".to_string());
                        actions_for.set(None);
                    },
                }
                div { class: "chat-sheet",
                    div { class: "sheet-grabber" }
                    div { class: "sheet-title",
                        if message.outgoing { {tid!("chats-you-prefix")} } else { "{contact.name}" }
                    }
                    div { class: "sheet-quote", "{short_text(&message.body)}" }
                    button {
                        class: "sheet-row",
                        r#type: "button",
                        onclick: {
                            let body = message.body.clone();
                            let mid = message.id.clone();
                            move |_| {
                                crate::devlog::log(format!("ui: message copy id={mid}"));
                                let b64 = STANDARD.encode(body.as_bytes());
                                let _ = document::eval(&format!(
                                    "(() => {{ const t = new TextDecoder().decode(Uint8Array.from(atob('{b64}'), c => c.charCodeAt(0))); if (navigator.clipboard) navigator.clipboard.writeText(t).catch(() => {{}}); }})();"
                                ));
                                actions_for.set(None);
                            }
                        },
                        "⧉ " {tid!("chat-copy")}
                    }
                    button {
                        class: "sheet-row",
                        r#type: "button",
                        onclick: {
                            let spoken = message.body.clone();
                            let mid = message.id.clone();
                            move |_| {
                                crate::devlog::log(format!("ui: message tts id={mid}"));
                                speak(&spoken);
                                actions_for.set(None);
                            }
                        },
                        "🔊 " {tid!("a11y-read-message")}
                    }
                    button {
                        class: "sheet-row",
                        r#type: "button",
                        onclick: {
                            let mut reply_target = reply_target;
                            let mid = message.id.clone();
                            let name = if message.outgoing {
                                tid!("chats-you-prefix").to_string()
                            } else {
                                contact.name.clone()
                            };
                            let snippet = short_text(&message.body);
                            move |_| {
                                crate::devlog::log(format!("ui: message reply id={mid}"));
                                reply_target.set(Some(ReplyInfo {
                                    to: mid.clone(),
                                    name: name.clone(),
                                    snippet: snippet.clone(),
                                }));
                                actions_for.set(None);
                            }
                        },
                        "↪ " {tid!("chat-reply")}
                    }
                    if message.outgoing && message.attachment.is_none() {
                        button {
                            class: "sheet-row",
                            r#type: "button",
                            onclick: {
                                let mut editing = editing;
                                let mut edit_draft = edit_draft;
                                let mid = message.id.clone();
                                let body = message.body.clone();
                                move |_| {
                                    crate::devlog::log(format!("ui: message edit start id={mid}"));
                                    editing.set(Some(mid.clone()));
                                    edit_draft.set(body.clone());
                                    actions_for.set(None);
                                }
                            },
                            "✎ " {tid!("chat-edit")}
                        }
                    }
                    button {
                        class: "sheet-row danger",
                        r#type: "button",
                        onclick: {
                            let id = message.id.clone();
                            move |_| {
                                crate::devlog::log(format!("ui: message delete id={id}"));
                                state.write().delete_message(&id);
                                actions_for.set(None);
                            }
                        },
                        "✕ " {tid!("chat-delete-message")}
                    }

                }
            }

            if let Some(reply) = reply_target() {
                div { class: "reply-bar",
                    div { class: "reply-bar-text",
                        span { class: "reply-name", "{reply.name}" }
                        span { class: "reply-snippet", "{reply.snippet}" }
                    }
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        aria_label: tid!("common-cancel"),
                        onclick: move |_| reply_target.set(None),
                        "✕"
                    }
                }
            }
            Composer {
                contact_id: contact_id.clone(),
                is_group,
                channel_readonly,
                is_self,
                on_send: send,
                attach_sheet,
                poll_open,
            }
            if attach_sheet() {
                SheetBackdrop {
                    on_close: move |_| {
                        crate::devlog::log("ui: attach_sheet backdrop -> close".to_string());
                        attach_sheet.set(false);
                    },
                }
                div { class: "chat-sheet",
                    div { class: "sheet-grabber" }
                    div { class: "sheet-title", {tid!("chat-attach")} }
                    label {
                        class: "sheet-row sheet-file",
                        input {
                            class: "attach-input",
                            r#type: "file",
                            accept: "image/*,video/*",
                            disabled: channel_readonly,
                            onchange: {
                                let cid = contact_id.clone();
                                move |evt: FormEvent| {
                                    crate::devlog::log("ui: attach_sheet pick media".to_string());
                                    attach_sheet.set(false);
                                    picked_files(evt, cid.clone(), is_self, state, file_error);
                                }
                            },
                        }
                        "🖼 " {tid!("attach-media")}
                    }
                    label {
                        class: "sheet-row sheet-file",
                        input {
                            class: "attach-input",
                            r#type: "file",
                            disabled: channel_readonly,
                            onchange: {
                                let cid = contact_id.clone();
                                move |evt: FormEvent| {
                                    crate::devlog::log("ui: attach_sheet pick media".to_string());
                                    attach_sheet.set(false);
                                    picked_files(evt, cid.clone(), is_self, state, file_error);
                                }
                            },
                        }
                        "📄 " {tid!("attach-file")}
                    }
                    button {
                        class: "sheet-row",
                        r#type: "button",
                        onclick: {
                            let on_send = send;
                            move |_| {
                                crate::devlog::log("ui: attach_sheet location click".to_string());
                                attach_sheet.set(false);
                                spawn(async move {
                                    let mut eval = document::eval(
                                        r#"(async () => {
                                            try {
                                                if (!navigator.geolocation) { dioxus.send('ERR:no-geo'); return; }
                                                const pos = await new Promise((ok, err) => navigator.geolocation.getCurrentPosition(ok, err, { enableHighAccuracy: true, timeout: 10000 }));
                                                dioxus.send(pos.coords.latitude + ',' + pos.coords.longitude);
                                            } catch (e) {
                                                dioxus.send('ERR:' + (e && e.message ? e.message : 'denied'));
                                            }
                                        })()"#
                                    );
                                    let value = eval.recv::<String>().await.unwrap_or_default();
                                    if value.starts_with("ERR") || value.is_empty() {
                                        let _ = document::eval("alert('Nie udało się pobrać lokalizacji. Sprawdź uprawnienia lokalizacji.');");
                                        return;
                                    }
                                    let (lat, lon) = value.split_once(',').unwrap_or(("0", "0"));
                                    send.call(format!(
                                        "📍 https://www.openstreetmap.org/?mlat={lat}&mlon={lon}#map=16/{lat}/{lon}"
                                    ));
                                });
                            }
                        },
                        "📍 " {tid!("attach-location")}
                    }
                    button {
                        class: "sheet-row",
                        r#type: "button",
                        disabled: channel_readonly,
                        onclick: move |_| {
                            attach_sheet.set(false);
                            poll_open.set(true);
                        },
                        "📊 " {tid!("poll-new")}
                    }
                }
            }
            if poll_open() {
                PollCreateModal {
                    on_close: move |_| poll_open.set(false),
                    on_create: move |text: String| {
                        poll_open.set(false);
                        send.call(text);
                    },
                }
            }


            if channel_readonly {
                p { class: "hint center", {tid!("channel-readonly-note")} }
            }

            if wallpaper_open() {
                Modal {
                    title: tid!("chat-wallpaper"),
                    on_close: move |_| wallpaper_open.set(false),
                    div { class: "wall-grid",
                        for (id, label) in WALLPAPERS.iter().copied() {
                            button {
                                key: "{id}",
                                class: if wallpaper_raw == id { "wall-swatch active" } else { "wall-swatch" },
                                r#type: "button",
                                onclick: {
                                    let mut state = state;
                                    move |_| {
                                        let cid = nav.chat().unwrap_or_default();
                                        if let Some(c) = state.write().contacts.iter_mut().find(|c| c.id == cid) {
                                            c.wallpaper = id.to_string();
                                        }
                                    }
                                },
                                span { class: if id.is_empty() { "wall-preview wall-default".to_string() } else { format!("wall-preview wall-{id}") } }
                                span { class: "wall-name", {tid!(label)} }
                            }
                        }
                    }
                    div { class: "wall-custom",
                        span { class: "hint", {tid!("wall-custom")} }
                        input {
                            r#type: "color",
                            class: "color-input",
                            value: if wallpaper_raw.starts_with('#') { wallpaper_raw.clone() } else { "#0b0b0e".to_string() },
                            oninput: {
                                let mut state = state;
                                move |e: FormEvent| {
                                    let cid = nav.chat().unwrap_or_default();
                                    if let Some(c) = state.write().contacts.iter_mut().find(|c| c.id == cid) {
                                        c.wallpaper = e.value();
                                    }
                                }
                            },
                        }
                        span { class: "color-value", "{wallpaper_raw}" }
                    }
                    div { class: "wall-custom",
                        span { class: "hint", {tid!("wall-media")} }
                        input {
                            id: "wall-file-input",
                            r#type: "file",
                            accept: "image/*,video/*",
                            style: "display: none;",
                            onchange: move |evt: FormEvent| {
                                let files = evt.files();
                                let cid = nav.chat().unwrap_or_default();
                                spawn(async move {
                                    let mut state = state;
                                    for file in files {
                                        if let Ok(bytes) = file.read_bytes().await {
                                            let mut mime = sniff_mime(&bytes)
                                                .map(str::to_string)
                                                .unwrap_or_else(|| {
                                                    guess_mime(
                                                        &file.name(),
                                                        file.content_type().unwrap_or_default(),
                                                    )
                                                });
                                            let mut bytes = bytes.to_vec();
                                            // Duży obraz tła zmniejszamy - inaczej każdy render
                                            // i każdy zapis bazy dźwiga megabajty.
                                            let comp_mode = crate::model::image_compression_mode(&state.peek().extensions());
                                            if mime.starts_with("image/")
                                                && mime != "image/gif"
                                                && bytes.len() > 700_000
                                                && let Some((small, small_mime)) =
                                                    resize_image(bytes.clone(), &mime, 700_000, &comp_mode).await
                                                {
                                                    bytes = small;
                                                    mime = small_mime;
                                                }
                                            let value = if mime.starts_with("video/") {
                                                format!("vid:{}", data_url(&mime, &bytes))
                                            } else {
                                                format!("img:{}", data_url(&mime, &bytes))
                                            };
                                            if let Some(c) = state
                                                .write()
                                                .contacts
                                                .iter_mut()
                                                .find(|c| c.id == cid)
                                            {
                                                c.wallpaper = value;
                                            }
                                        }
                                    }
                                });
                            },
                        }
                        label {
                            class: "btn btn-soft btn-sm",
                            r#for: "wall-file-input",
                            {tid!("wall-pick-file")}
                        }
                        if wall_image || wall_video || wallpaper_raw.starts_with('#') {
                            button {
                                class: "btn btn-ghost btn-sm",
                                r#type: "button",
                                onclick: {
                                    let mut state = state;
                                    move |_| {
                                        let cid = nav.chat().unwrap_or_default();
                                        if let Some(c) = state
                                            .write()
                                            .contacts
                                            .iter_mut()
                                            .find(|c| c.id == cid)
                                        {
                                            c.wallpaper = String::new();
                                        }
                                    }
                                },
                                {tid!("wall-clear")}
                            }
                        }
                    }
                }
            }

            if export_open() {
                ExportModal {
                    contact_id: Some(contact_id.clone()),
                    contact_name: contact.name.clone(),
                    on_close: move |_| export_open.set(false),
                }
            }

            if members_open() {
                AddMemberModal {
                    group_id: contact_id.clone(),
                    existing: contact.member_addresses.clone(),
                    on_close: move |_| members_open.set(false),
                }
            }

            if profile_open() {
                Modal {
                    title: contact.name.clone(),
                    on_close: move |_| profile_open.set(false),
                    div { class: "profile-card",
                        div { class: "profile-head",
                            StoryAvatar {
                                contact_id: contact.id.clone(),
                                name: contact.name.clone(),
                                seed: contact.seed,
                                size: "lg".to_string(),
                                avatar: my_avatar.clone(),
                            }
                            div { class: "profile-info",
                                h2 { class: "profile-name", "{contact.name}" }
                                span { class: "hint", "{subtitle}" }
                                if !contact.address.is_empty() {
                                    span { class: "hint mono", "{contact.address}" }
                                }
                            }
                        }
                        // Ustawienia rozmowy jak w Messengerze - wszystko tutaj,
                        // bo w nagłówku zostały tylko połączenia.
                        div { class: "profile-actions",
                            button {
                                class: "row",
                                r#type: "button",
                                onclick: move |_| {
                                    chat_search.set(Some(String::new()));
                                    profile_open.set(false);
                                    spawn(async move {
                                        let _ = document::eval(
                                            "setTimeout(() => { const el = document.getElementById('chat-search-input'); if (el) el.focus(); }, 80);",
                                        )
                                        .await;
                                    });
                                },
                                span { class: "file-glyph", "🔍" }
                                span { class: "row-name", {tid!("search-title")} }
                            }
                            button {
                                class: "row",
                                r#type: "button",
                                onclick: move |_| {
                                    files_open.set(true);
                                    profile_open.set(false);
                                },
                                span { class: "file-glyph", "📁" }
                                span { class: "row-name", {tid!("chat-files")} }
                            }
                            button {
                                class: "row",
                                r#type: "button",
                                onclick: move |_| {
                                    ttl_open.set(true);
                                    profile_open.set(false);
                                },
                                span { class: "file-glyph", "⏱" }
                                span { class: "row-name", {tid!("disappearing")} }
                            }
                            button {
                                class: "row",
                                r#type: "button",
                                onclick: move |_| {
                                    wallpaper_open.set(true);
                                    profile_open.set(false);
                                },
                                span { class: "file-glyph", "🎨" }
                                span { class: "row-name", {tid!("chat-wallpaper")} }
                            }
                            button {
                                class: "row",
                                r#type: "button",
                                onclick: move |_| {
                                    export_open.set(true);
                                    profile_open.set(false);
                                },
                                span { class: "file-glyph", "⬇" }
                                span { class: "row-name", {tid!("transfer-export")} }
                            }
                            if is_group && !channel_readonly {
                                button {
                                    class: "row",
                                    r#type: "button",
                                    onclick: move |_| {
                                        members_open.set(true);
                                        profile_open.set(false);
                                    },
                                    span { class: "file-glyph", "👥" }
                                    span { class: "row-name", {tid!("groups-add-member")} }
                                }
                            }
                            if !is_self {
                                button {
                                    class: "row",
                                    r#type: "button",
                                    onclick: {
                                        let id = contact.id.clone();
                                        move |_| {
                                            let mut extensions = state.peek().extensions();
                                            if extensions.blocked.contains(&id) {
                                                extensions.blocked.retain(|blocked| blocked != &id);
                                            } else {
                                                extensions.blocked.push(id.clone());
                                            }
                                            state.write().set_extensions(&extensions);
                                        }
                                    },
                                    {
                                        let blocked = state.peek().extensions().blocked.contains(&contact.id);
                                        rsx! {
                                            span { class: "file-glyph", if blocked { "🔓" } else { "🚫" } }
                                            span { class: "row-name", {if blocked { tid!("contact-unblock").to_string() } else { tid!("contact-block").to_string() }} }
                                        }
                                    }
                                }
                            }
                        }
                        if !is_self {
                            if profile_confirm() {
                                p { class: "hint", {tid!("contacts-delete-confirm", name: contact.name.clone())} }
                                div { class: "form-actions",
                                    button {
                                        class: "btn btn-danger",
                                        r#type: "button",
                                        onclick: {
                                            let cid = contact.id.clone();
                                            move |_| {
                                                state.write().remove_contact(&cid);
                                                profile_open.set(false);
                                                profile_confirm.set(false);
                                            }
                                        },
                                        {tid!("common-delete")}
                                    }
                                    button {
                                        class: "btn btn-ghost",
                                        r#type: "button",
                                        onclick: move |_| profile_confirm.set(false),
                                        {tid!("common-cancel")}
                                    }
                                }
                            } else {
                                button {
                                    class: "btn btn-danger btn-sm",
                                    r#type: "button",
                                    onclick: move |_| profile_confirm.set(true),
                                    {if is_group { tid!("common-delete").to_string() } else { tid!("contacts-delete").to_string() } }
                                }
                            }
                        }
                    }
                }
            }

            if ttl_open() {
                Modal {
                    title: tid!("disappearing"),
                    on_close: move |_| ttl_open.set(false),
                    p { class: "hint", {tid!("disappearing-hint")} }
                    div { class: "chip-row",
                        for (seconds, key) in [(0u64, "disappearing-off"), (3600, "disappearing-1h"), (86_400, "disappearing-24h"), (604_800, "disappearing-7d")] {
                            button {
                                key: "{key}",
                                class: if disappearing == seconds { "filter-chip active" } else { "filter-chip" },
                                r#type: "button",
                                onclick: {
                                    let mut state = state;
                                    let cid = contact_id.clone();
                                    move |_| {
                                        let mut extensions = state.peek().extensions();
                                        if seconds == 0 {
                                            extensions.disappearing.remove(&cid);
                                        } else {
                                            extensions.disappearing.insert(cid.clone(), seconds);
                                        }
                                        state.write().set_extensions(&extensions);
                                        ttl_open.set(false);
                                    }
                                },
                                {tid!(key)}
                            }
                        }
                    }
                }
            }

            if files_open() {
                FilesModal {
                    contact_id: contact_id.clone(),
                    on_close: move |_| files_open.set(false),
                }
            }

            if call_open().is_some() {
                {
                    let kind = call_open().unwrap_or("audio");
                    let is_video = kind == "video";
                    let status = call_status();
                    rsx! {
                        Modal {
                            title: if is_video { tid!("call-video") } else { tid!("call-audio") },
                            on_close: move |_| call_open.set(None),
                            div { class: "call-box",
                                video {
                                    id: "call-preview",
                                    class: if is_video { "call-preview" } else { "call-preview hidden" },
                                    autoplay: true,
                                    muted: true,
                                    playsinline: true,
                                }
                                if !is_video {
                                    div { class: "call-audio-glyph", "🎙" }
                                }
                                p { class: "muted",
                                    if status == "ok" {
                                        {tid!("call-preview-ok")}
                                    } else if let Some(err) = status.strip_prefix("err:") {
                                        {tid!("call-preview-err", error: err.to_string())}
                                    } else {
                                        {tid!("call-preview-wait")}
                                    }
                                }
                                p { class: "hint", {tid!("call-note")} }
                            }
                        }
                    }
                }
            }

            if let Some(mid) = lightbox() {
                {
                    // Załącznik czytamy przez referencję - kopiujemy tylko
                    // nazwę i typ, nie cały bufor pliku.
                    let snapshot = state.read();
                    let attachment = snapshot
                        .messages
                        .iter()
                        .find(|m| m.id == mid)
                        .and_then(|m| m.attachment.as_ref());
                    match attachment {
                        Some(attachment) => {
                            let mime = attachment.mime.clone();
                            let name = attachment.name.clone();
                            rsx! {
                                Modal {
                                    title: name,
                                    on_close: move |_| {
                                        lightbox_max.set(false);
                                        zoom.set(1.0);
                                        lightbox.set(None);
                                    },
                                    div { class: if lightbox_max() { "lightbox lightbox-max" } else { "lightbox" },
                                        div { class: "lightbox-actions",
                                            button {
                                                class: "icon-btn",
                                                r#type: "button",
                                                aria_label: tid!("chat-media-expand"),
                                                title: tid!("chat-media-expand"),
                                                onclick: move |_| lightbox_max.set(!lightbox_max()),
                                                if lightbox_max() { "⤡" } else { "⤢" }
                                            }
                                            button {
                                                class: "icon-btn",
                                                r#type: "button",
                                                aria_label: tid!("common-close"),
                                                title: tid!("common-close"),
                                                onclick: move |_| {
                                                    lightbox_max.set(false);
                                                    zoom.set(1.0);
                                                    lightbox.set(None);
                                                },
                                                "✕"
                                            }
                                        }
                                        if mime.starts_with("image/") {
                                            img {
                                                id: "lightbox-media",
                                                class: "lightbox-media",
                                                style: "transform: scale({zoom()});",
                                                src: "{lightbox_image().unwrap_or_default()}",
                                                alt: "{attachment.name}",
                                            }
                                        } else if mime.starts_with("video/") {
                                            video {
                                                id: "lightbox-media",
                                                class: "lightbox-media",
                                                style: "transform: scale({zoom()});",
                                                autoplay: true,
                                                muted: true,
                                                r#loop: true,
                                                playsinline: true,
                                            }
                                        } else if mime.starts_with("audio/") {
                                            audio { id: "lightbox-media", controls: true }
                                        }
                                        div { class: "lightbox-tools",
                                            button {
                                                class: "icon-btn",
                                                r#type: "button",
                                                aria_label: tid!("chat-zoom-in"),
                                                title: tid!("chat-zoom-in"),
                                                onclick: move |_| zoom.set((zoom() * 1.25).min(6.0)),
                                                "+"
                                            }
                                            button {
                                                class: "icon-btn",
                                                r#type: "button",
                                                aria_label: tid!("chat-zoom-out"),
                                                title: tid!("chat-zoom-out"),
                                                onclick: move |_| zoom.set((zoom() / 1.25).max(0.5)),
                                                "−"
                                            }
                                            button {
                                                class: "icon-btn",
                                                r#type: "button",
                                                aria_label: tid!("chat-zoom-reset"),
                                                title: tid!("chat-zoom-reset"),
                                                onclick: move |_| zoom.set(1.0),
                                                "⟲"
                                            }
                                            if !mime.starts_with("audio/") {
                                                {
                                                    let save_name = attachment.name.clone();
                                                    let kind = if mime.starts_with("video/") { "video" } else { "image" };
                                                    rsx! {
                                                        button {
                                                            class: "icon-btn",
                                                            r#type: "button",
                                                            aria_label: tid!("chat-media-save"),
                                                            title: tid!("chat-media-save"),
                                                            onclick: move |_| save_media(kind, &save_name),
                                                            "⤓"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        None => rsx! {},
                    }
                }
            }
        }
    }
}

/// Zapisuje i (jeśli trzeba) wysyła wiadomość z plikiem.
fn send_file_message(
    mut state: Signal<State>,
    contact_id: &str,
    bytes: Vec<u8>,
    name: String,
    mime: String,
) {
    // Tylko odczyt pól - bez kopiowania całego stanu z załącznikami.
    // Guard kończy się przed zapisem stanu (RefCell nie pozwala pisać w trakcie czytania).
    let (identity_id, self_chat) = {
        let snapshot = state.peek();
        let Some(identity_id) = snapshot.active_identity_id().cloned() else {
            return;
        };
        let self_chat = snapshot
            .contact(contact_id)
            .map(|c| is_self_contact(&snapshot, c))
            .unwrap_or(false);
        (identity_id, self_chat)
    };
    let delivery = if self_chat { Delivery::Local } else { Delivery::Pending };
    let attachment = Attachment {
        name: name.clone(),
        mime,
        data: bytes,
    };
    state.write().add_file_message(
        &identity_id,
        contact_id,
        &name,
        true,
        delivery,
        attachment,
        None,
    );
    if !self_chat {
        messaging::ensure_handshake(state, contact_id);
    }
}

/// Czyta plik wybrany natywnym mostem. Na web mostu nie ma - zwraca None.
pub(crate) async fn read_picked_file(path: String) -> Option<Vec<u8>> {
    #[cfg(feature = "native")]
    {
        tokio::task::spawn_blocking(move || std::fs::read(path))
            .await
            .ok()?
            .ok()
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = path;
        None
    }
}

/// Wysyła plik wybrany natywnym mostem: czyta kopię z katalogu aplikacji,
/// sprząta ją i stosuje te same limity/kompresję co zwykłe pole plikowe.
async fn deliver_picked_file(
    state: Signal<State>,
    cid: String,
    path: String,
    name: String,
    declared_mime: String,
) {
    let Some(bytes) = read_picked_file(path.clone()).await else {
        return;
    };
    // Kopia w katalogu aplikacji nie jest już potrzebna.
    let _ = std::fs::remove_file(&path);
    if bytes.is_empty() {
        return;
    }
    let mime = sniff_mime(&bytes)
        .map(str::to_string)
        .unwrap_or(declared_mime);
    let is_self_chat = {
        let snapshot = state.peek();
        snapshot
            .contact(&cid)
            .map(|c| is_self_contact(&snapshot, c))
            .unwrap_or(false)
    };
    let _ = is_self_chat;
    // Obrazy kompresujemy wg ustawienia (domyślnie WebP lossless).
    let comp_mode = crate::model::image_compression_mode(&state.peek().extensions());
    let (bytes, mime) = if mime.starts_with("image/") && mime != "image/gif" && bytes.len() > 1_000_000 {
        match resize_image(bytes.clone(), &mime, 1_500_000, &comp_mode).await {
            Some((small, small_mime)) => (small, small_mime),
            None => (bytes, mime),
        }
    } else {
        (bytes, mime)
    };
    send_file_message(state, &cid, bytes, name, mime);
}

/// Ustawia tapetę czatu z pliku wybranego natywnym mostem (jak pole w modalu).
async fn apply_picked_wallpaper(state: Signal<State>, cid: String, path: String, declared_mime: String) {
    let Some(bytes) = read_picked_file(path.clone()).await else {
        return;
    };
    let _ = std::fs::remove_file(&path);
    if bytes.is_empty() {
        return;
    }
    let mut mime = sniff_mime(&bytes)
        .map(str::to_string)
        .unwrap_or(declared_mime);
    let mut bytes = bytes;
    let comp_mode = crate::model::image_compression_mode(&state.peek().extensions());
    if mime.starts_with("image/")
        && mime != "image/gif"
        && bytes.len() > 700_000
        && let Some((small, small_mime)) = resize_image(bytes.clone(), &mime, 700_000, &comp_mode).await
    {
        bytes = small;
        mime = small_mime;
    }
    let value = if mime.starts_with("video/") {
        format!("vid:{}", data_url(&mime, &bytes))
    } else {
        format!("img:{}", data_url(&mime, &bytes))
    };
    let mut state = state;
    if let Some(contact) = state.write().contacts.iter_mut().find(|c| c.id == cid) {
        contact.wallpaper = value;
    }
}

/// Czy kontakt ma gotową grupę MLS (bez czytania stanu w pętli renderu).
fn self_ready(state: &Signal<State>, contact_id: &str) -> bool {
    let snapshot = state.peek();
    snapshot
        .contact(contact_id)
        .map(crate::crypto::is_ready)
        .unwrap_or(false)
}


/// Odtwarzacz głosówek: play/pause, waveform z postępem, czas, seek, prędkość.
const VOICE_WIRE_JS: &str = r##"
window.__voiceWire = window.__voiceWire || ((id) => {
    const audio = document.getElementById('media-' + id);
    const canvas = document.getElementById('wave-' + id);
    const btn = document.getElementById('voice-btn-' + id);
    const seek = document.getElementById('voice-seek-' + id);
    const timeEl = document.getElementById('voice-time-' + id);
    const durEl = document.getElementById('voice-dur-' + id);
    if (!audio || !canvas) return null;
    if (audio.dataset.wired === '1') return audio;

    const fmt = (t) => {
        if (!isFinite(t) || t < 0) return '0:00';
        t = Math.floor(t);
        const m = Math.floor(t / 60);
        const s = t % 60;
        return m + ':' + String(s).padStart(2, '0');
    };
    const realDur = () => {
        const d = audio.duration;
        if (isFinite(d) && d > 0 && d < 86400) return d;
        if (isFinite(audio.__dur) && audio.__dur > 0) return audio.__dur;
        return 0;
    };

    let peaks = null;
    const draw = () => {
        const g = canvas.getContext('2d');
        if (!g) return;
        const w = canvas.width, h = canvas.height;
        g.clearRect(0, 0, w, h);
        const bars = peaks ? peaks.length : 48;
        const dur = realDur();
        const frac = dur > 0 ? Math.max(0, Math.min(1, audio.currentTime / dur)) : 0;
        const style = getComputedStyle(document.documentElement);
        const base = (style.getPropertyValue('--muted').trim() || '#9aa0b5');
        const active = (style.getPropertyValue('--accent').trim() || '#7c5cff');
        const bw = w / bars;
        for (let i = 0; i < bars; i++) {
            const v = peaks ? peaks[i] : 0.10;
            const bh = Math.max(2, Math.min(h - 2, v * (h - 2)));
            const x = i * bw;
            g.fillStyle = ((i + 0.5) / bars <= frac) ? active : base;
            const y = (h - bh) / 2;
            const ww = Math.max(1, bw - 1.5);
            g.beginPath();
            if (g.roundRect) g.roundRect(x + 0.5, y, ww, bh, 2);
            else g.rect(x + 0.5, y, ww, bh);
            g.fill();
        }
    };

    const sync = () => {
        const dur = realDur();
        if (timeEl) timeEl.textContent = fmt(audio.currentTime);
        if (durEl) durEl.textContent = dur > 0 ? fmt(dur) : '--:--';
        if (seek) seek.value = String(dur > 0 ? Math.round((audio.currentTime / dur) * 1000) : 0);
        if (btn) btn.classList.toggle('playing', !audio.paused && !audio.ended);
        draw();
    };

    (async () => {
        try {
            if (!window.__audioCtx) {
                const Ctx = window.AudioContext || window.webkitAudioContext;
                if (Ctx) window.__audioCtx = new Ctx();
            }
            if (!window.__audioCtx || !audio.src) { draw(); return; }
            const buf = await (await fetch(audio.src)).arrayBuffer();
            const decoded = await window.__audioCtx.decodeAudioData(buf.slice(0));
            if (isFinite(decoded.duration) && decoded.duration > 0) audio.__dur = decoded.duration;
            const ch = decoded.getChannelData(0);
            const bars = 48;
            const step = Math.max(1, Math.floor(ch.length / bars));
            const vals = [];
            for (let i = 0; i < bars; i++) {
                const start = i * step;
                const end = Math.min(ch.length, start + step);
                let sum = 0, peak = 0;
                for (let j = start; j < end; j++) {
                    const v = Math.abs(ch[j]);
                    if (v > peak) peak = v;
                    sum += v * v;
                }
                const n = Math.max(1, end - start);
                const rms = Math.sqrt(sum / n);
                vals.push(rms * 0.75 + peak * 0.25);
            }
            const sorted = vals.slice().sort((a,b)=>a-b);
            const p95 = sorted[Math.floor(sorted.length * 0.95)] || sorted[sorted.length-1] || 0.0001;
            const p50 = sorted[Math.floor(sorted.length * 0.50)] || 0;
            const ref = Math.max(p95, p50 * 1.5, 0.00005);
            peaks = vals.map(v => {
                const norm = Math.max(0, Math.min(1, v / ref));
                return Math.pow(norm, 0.50);
            });
            // ensure visible variation for quiet recordings
            const mx = Math.max(...peaks, 0.001); const mn = Math.min(...peaks, 1);
            if (mx < 0.12) peaks = peaks.map(v => v / mx * 0.35);
            else if (mx - mn < 0.06) peaks = peaks.map((v,i) => 0.2 + (v/mx)*0.7 * (0.85 + 0.15*Math.sin(i*0.7)));
            draw(); sync();
        } catch (e) { peaks = null; draw(); }
    })();

    ['timeupdate','loadedmetadata','durationchange','play','pause','ended','seeked'].forEach(ev => audio.addEventListener(ev, sync));
    // WebM Infinity duration hack
    audio.addEventListener('loadedmetadata', () => {
        if (!isFinite(audio.duration) || audio.duration === Infinity) {
            try {
                const once = () => { audio.removeEventListener('timeupdate', once); try { audio.currentTime = 0; } catch(_){} sync(); };
                audio.addEventListener('timeupdate', once);
                audio.currentTime = 1e101;
            } catch(_){}
        }
        sync();
    }, { once: true });
    audio.dataset.wired = '1';
    sync(); draw();
    return audio;
});

window.__voiceWireAll = window.__voiceWireAll || (() => {
    document.querySelectorAll('audio.voice-audio[id^="media-"]').forEach(a => {
        const id = a.id.replace(/^media-/, '');
        if (id) window.__voiceWire(id);
    });
});

// Keep old name harmlessly.
window.__drawVoiceWaves = window.__voiceWireAll;

window.__voiceSpeedApply = window.__voiceSpeedApply || ((id, rate) => {
    const audio = document.getElementById('media-' + id);
    const btn = document.getElementById('voice-speed-' + id);
    const val = document.getElementById('speed-pop-val-' + id);
    const slider = document.getElementById('speed-slider-' + id);
    if (!audio) return;
    const r = Math.max(0.25, Math.min(3, rate));
    audio.playbackRate = r;
    const label = (Math.round(r * 100) % 100 === 0) ? (r.toFixed(0) + '×') : (parseFloat(r.toFixed(2)) + '×');
    if (btn) btn.textContent = label;
    if (val) val.textContent = label;
    if (slider) {
        let pos = (r >= 1) ? (50 + ((r - 1) / 2) * 50) : (50 - ((1 - r) / 0.75) * 50);
        slider.value = String(Math.max(0, Math.min(100, Math.round(pos))));
    }
});

window.__voiceSpeedClick = window.__voiceSpeedClick || ((id) => {
    window.__voiceWire && window.__voiceWire(id);
    const audio = document.getElementById('media-' + id);
    if (!audio) return;
    const rates = [1, 1.5, 2, 0.5, 1];
    const cur = audio.playbackRate || 1;
    let idx = rates.findIndex(r => Math.abs(r-cur) < 0.01);
    if (idx === -1) idx = 0;
    idx = (idx + 1) % rates.length;
    window.__voiceSpeedApply(id, rates[idx]);
});

window.__voiceSpeedHold = window.__voiceSpeedHold || ((id) => {
    const btn = document.getElementById('voice-speed-' + id);
    const pop = document.getElementById('speed-pop-' + id);
    const slider = document.getElementById('speed-slider-' + id);
    if (!btn || !pop || !slider || btn.dataset.holdwired === '1') return;
    btn.dataset.holdwired = '1';
    let timer = null; let holding = false;
    const open = () => { pop.classList.add('open'); };
    const close = () => { pop.classList.remove('open'); };
    const fromSlider = () => {
        const v = Number(slider.value);
        let rate = (v >= 50) ? (1 + ((v - 50) / 50) * 2) : (0.25 + (v / 50) * 0.75);
        if (Math.abs(rate - 1) < 0.06) rate = 1;
        window.__voiceSpeedApply(id, rate);
    };
    slider.addEventListener('input', fromSlider);
    slider.addEventListener('change', fromSlider);
    const down = () => { holding = false; timer = setTimeout(() => { holding = true; open(); }, 320); };
    const cancel = () => { clearTimeout(timer); timer = null; };
    btn.addEventListener('pointerdown', down);
    btn.addEventListener('pointerup', cancel);
    btn.addEventListener('pointerleave', cancel);
    btn.addEventListener('pointercancel', cancel);
    btn.addEventListener('click', (e) => {
        if (holding) { e.preventDefault(); e.stopImmediatePropagation(); holding = false; }
    }, true);
    document.addEventListener('click', (e) => {
        if (!pop.classList.contains('open')) return;
        if (pop.contains(e.target) || btn.contains(e.target)) return;
        close();
    });
});
"##;


/// Nagrywanie głosówki: MediaRecorder w WebView, wynik wraca jako base64.
/// Rysuje też żywy przebieg na `<canvas id="voice-wave">` - widać, kiedy mówisz
/// głośno, a kiedy cicho (jak w Messengerze).
const VOICE_START_JS: &str = r#"
(async () => {
    try {
        const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
        const preferred = ['audio/webm;codecs=opus', 'audio/webm', 'audio/ogg;codecs=opus', 'audio/mp4'];
        const mimeType = preferred.find((type) => window.MediaRecorder && MediaRecorder.isTypeSupported(type)) || '';
        const recorder = new MediaRecorder(stream, mimeType ? { mimeType } : undefined);
        const chunks = [];
        recorder.ondataavailable = (event) => { if (event.data && event.data.size) chunks.push(event.data); };
        // Żywy podgląd poziomu mikrofonu.
        const ctx = new (window.AudioContext || window.webkitAudioContext)();
        const source = ctx.createMediaStreamSource(stream);
        const analyser = ctx.createAnalyser();
        analyser.fftSize = 256;
        source.connect(analyser);
        const levels = new Uint8Array(analyser.frequencyBinCount);
        let running = true;
        let noiseFloor = 0.01;
        const draw = () => {
            if (!running) return;
            const canvas = document.getElementById('voice-wave');
            if (canvas) {
                const g = canvas.getContext('2d');
                analyser.getByteTimeDomainData(levels);
                g.clearRect(0, 0, canvas.width, canvas.height);
                g.fillStyle = getComputedStyle(document.documentElement)
                    .getPropertyValue('--accent').trim() || '#7c5cff';
                const bars = 48;
                const step = Math.max(1, Math.floor(levels.length / bars));
                let frameMax = 0;
                const amps = [];
                for (let i = 0; i < bars; i++) {
                    let sum = 0;
                    for (let j = 0; j < step; j++) {
                        const v = (levels[i * step + j] - 128) / 128;
                        sum += v * v;
                    }
                    const rms = Math.sqrt(sum / step);
                    amps.push(rms);
                    if (rms > frameMax) frameMax = rms;
                }
                // adapt floor slowly so quiet speech is visible but silence isn't full bars
                const targetFloor = Math.max(0.003, frameMax * 0.12);
                noiseFloor = noiseFloor * 0.92 + targetFloor * 0.08;
                for (let i = 0; i < bars; i++) {
                    const raw = Math.max(0, amps[i] - noiseFloor * 0.5);
                    const norm = Math.min(1, raw / Math.max(noiseFloor * 3.5, 0.01));
                    const amp = Math.pow(norm, 0.6);
                    const h = Math.max(3, amp * (canvas.height - 4));
                    const w = canvas.width / bars;
                    g.fillRect(i * w + 1, (canvas.height - h) / 2, w - 2, h);
                }
            }
            requestAnimationFrame(draw);
        };
        draw();
        recorder.onstop = async () => {
            running = false;
            stream.getTracks().forEach((track) => track.stop());
            try { await ctx.close(); } catch (e) {}
            const blob = new Blob(chunks, { type: recorder.mimeType || 'audio/webm' });
            const bytes = new Uint8Array(await blob.arrayBuffer());
            let binary = '';
            const step = 0x8000;
            for (let i = 0; i < bytes.length; i += step) {
                binary += String.fromCharCode.apply(null, bytes.subarray(i, i + step));
            }
            dioxus.send(btoa(binary));
        };
        window.__voiceRec = recorder;
        recorder.start();
    } catch (error) {
        dioxus.send('');
    }
})();
"#;

/// Kod Web Workera: kompresja obrazu poza wątkiem UI.
/// (Pełny Rust/WASM worker wymaga osobnego bundla - patrz docs/CODE_MAP.md.)
const IMAGE_WORKER_JS: &str = r#"
self.onmessage = async (event) => {
  const { dataUrl, target } = event.data;
  try {
    const blob = await (await fetch(dataUrl)).blob();
    const bitmap = await createImageBitmap(blob);
    let scale = Math.min(1, 1280 / Math.max(bitmap.width, bitmap.height));
    let quality = 0.82;
    for (let attempt = 0; attempt < 12; attempt++) {
      const width = Math.max(48, Math.round(bitmap.width * scale));
      const height = Math.max(48, Math.round(bitmap.height * scale));
      const canvas = new OffscreenCanvas(width, height);
      canvas.getContext('2d').drawImage(bitmap, 0, 0, width, height);
      let out;
      try {
        out = await canvas.convertToBlob({ type: 'image/webp', quality });
        if (out.type !== 'image/webp') out = null;
      } catch (e) { out = null; }
      if (!out) out = await canvas.convertToBlob({ type: 'image/jpeg', quality });
      if (out.size <= target) {
        const buffer = await out.arrayBuffer();
        self.postMessage({ ok: true, buffer, type: out.type }, [buffer]);
        return;
      }
      if (quality > 0.55) {
        quality -= 0.1;
      } else {
        const ratio = Math.sqrt(target / out.size) * 0.92;
        scale = Math.max(0.05, scale * Math.max(0.45, Math.min(0.9, ratio)));
        quality = 0.7;
      }
    }
    self.postMessage({ ok: false });
  } catch (error) {
    self.postMessage({ ok: false });
  }
};
"#;

/// Glue wasm-bindgen + moduł WASM rustowego workera (kompresja obrazów).
const WORKER_GLUE_JS: &str = include_str!("../../worker/out/souls_image_worker.js");
const WORKER_WASM: &[u8] = include_bytes!("../../worker/out/souls_image_worker_bg.wasm");

/// Typ obrazu po nagłówku bajtów (worker zwraca WebP, AVIF albo JPEG).
fn image_mime(bytes: &[u8]) -> &'static str {
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" && &bytes[8..12] == b"avif" {
        "image/avif"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else {
        "image/jpeg"
    }
}

/// Zmniejsza obraz w rustowym Web Workerze (WASM) tak, by zmieścił się w
/// limicie. Gdy worker zawiedzie, wracamy do workera JS z OffscreenCanvas,
/// żeby użytkownik nigdy nie został bez podglądu.
/// `mode`: "off" | "webp_lossless" | "auto"
pub(crate) async fn resize_image(bytes: Vec<u8>, mime: &str, target: usize, mode: &str) -> Option<(Vec<u8>, String)> {
    if !mime.starts_with("image/") {
        return None;
    }
    if mode == "off" {
        return None;
    }
    // "webp80" = jakościowy WebP/JPEG (fallback JS worker), bez AVIF/lossless.
    if mode == "webp80" {
        return resize_image_fallback(bytes, mime, target).await;
    }
    let encoded = STANDARD.encode(&bytes);
    let glue_b64 = STANDARD.encode(WORKER_GLUE_JS);
    let wasm_b64 = STANDARD.encode(WORKER_WASM);
    // AVIF dekoduje Chromium (web, Android, Windows) i nowe WebKit;
    // starszy WebKitGTK na Linuksie może go nie znać, więc tam zostaje JPEG/WebP.
    // Domyślnie użytkownik chce WebP lossless (bez AVIF), "auto" włącza AVIF.
    let allow_avif = mode == "auto" && !cfg!(target_os = "linux");
    let js = format!(
        r#"
        (() => {{
            if (!window.__rustImageWorker) {{
                const glue = atob("{glue_b64}");
                const wasmB64 = "{wasm_b64}";
                const handler = "\nconst __wasmBytes = Uint8Array.from(atob('" + wasmB64 + "'), (c) => c.charCodeAt(0));\ninitSync(__wasmBytes);\nself.onmessage = (event) => {{ const out = compress_image(new Uint8Array(event.data.bytes), event.data.target, event.data.avif); self.postMessage({{ buffer: out.buffer }}, [out.buffer]); }};\n";
                const source = glue + handler;
                window.__rustImageWorker = new Worker(
                    URL.createObjectURL(new Blob([source], {{ type: 'text/javascript' }})),
                    {{ type: 'module' }}
                );
            }}
            const worker = window.__rustImageWorker;
            // Wspólny worker ma jedno onmessage, więc żądania idą jedno po
            // drugim - inaczej równoległe kompresje podmieniają sobie wyniki.
            window.__rustImageQueue = (window.__rustImageQueue || Promise.resolve())
                .then(() => new Promise((resolve) => {{
                    worker.onmessage = (event) => {{
                        if (!event.data || !event.data.buffer || event.data.buffer.byteLength === 0) {{
                            resolve('');
                            return;
                        }}
                        const reader = new FileReader();
                        reader.onload = () => resolve(reader.result);
                        reader.readAsDataURL(new Blob([event.data.buffer]));
                    }};
                    worker.onerror = () => resolve('');
                    const bin = atob("{encoded}");
                    const arr = new Uint8Array(bin.length);
                    for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
                    worker.postMessage({{ bytes: arr.buffer, target: {target}, avif: {allow_avif} }}, [arr.buffer]);
                }}))
                .catch(() => '');
            window.__rustImageQueue.then((out) => dioxus.send(out || ''));
        }})();
        "#
    );
    let mut eval = document::eval(&js);
    let out = eval.recv::<String>().await.ok()?;
    if out.is_empty() {
        return resize_image_fallback(bytes, mime, target).await;
    }
    let data = out.split(',').nth(1)?;
    let result = STANDARD.decode(data).ok()?;
    Some((result.clone(), image_mime(&result).to_string()))
}

/// Awaryjnie: kompresja w JS workerze (OffscreenCanvas), gdy Rust zawiedzie.
async fn resize_image_fallback(bytes: Vec<u8>, mime: &str, target: usize) -> Option<(Vec<u8>, String)> {
    let encoded = STANDARD.encode(&bytes);
    let mime = safe_mime(mime);
    let source_b64 = STANDARD.encode(IMAGE_WORKER_JS);
    let js = format!(
        r#"
        (() => {{
            window.__resizeWorker = window.__resizeWorker || new Worker(
                URL.createObjectURL(new Blob([atob("{source_b64}")], {{ type: 'text/javascript' }}))
            );
            const worker = window.__resizeWorker;
            // Jak wyżej: worker ma jedno onmessage, więc kompresje czekają w kolejce.
            window.__resizeQueue = (window.__resizeQueue || Promise.resolve())
                .then(() => new Promise((resolve) => {{
                    worker.onmessage = (event) => {{
                        if (!event.data || !event.data.ok) {{ resolve(''); return; }}
                        const reader = new FileReader();
                        reader.onload = () => resolve(reader.result);
                        reader.readAsDataURL(new Blob([event.data.buffer], {{ type: event.data.type || 'image/jpeg' }}));
                    }};
                    worker.onerror = () => resolve('');
                    worker.postMessage({{ dataUrl: 'data:{mime};base64,{encoded}', target: {target} }});
                }}))
                .catch(() => '');
            window.__resizeQueue.then((out) => dioxus.send(out || ''));
        }})();
        "#
    );
    let mut eval = document::eval(&js);
    let out = eval.recv::<String>().await.ok()?;
    let mime = out
        .strip_prefix("data:")
        .and_then(|rest| rest.split(';').next())
        .unwrap_or("image/jpeg")
        .to_string();
    let data = out.split(',').nth(1)?;
    Some((STANDARD.decode(data).ok()?, mime))
}


/// Kompozytor wiadomości. Ma własny stan (tekst, emoji, błąd pliku), więc
/// pisanie nie przerysowuje całej historii rozmowy - to realna oszczędność.
/// Wspólna obsługa wybranych plików w kompozytorze: media i dowolne pliki
/// idą tą samą drogą (bez limitu rozmiaru, obrazy kompresowane).
fn picked_files(
    evt: FormEvent,
    contact_id: String,
    is_self: bool,
    state: Signal<State>,
    mut file_error: Signal<bool>,
) {
    let files = evt.files();
    spawn(async move {
        for file in files {
            let name = file.name();
            let declared = guess_mime(&name, file.content_type().unwrap_or_default());
            let Ok(bytes) = file.read_bytes().await else {
                continue;
            };
            // Typ rozpoznany po zawartości wygrywa z systemowym.
            let mime = sniff_mime(&bytes)
                .map(str::to_string)
                .unwrap_or(declared);
            let _ = (&is_self, &mut file_error);
            let mut bytes = bytes.to_vec();
            let mut mime = mime;
            let comp_mode = crate::model::image_compression_mode(&state.peek().extensions());
            if mime.starts_with("image/")
                && mime != "image/gif"
                && bytes.len() > 1_000_000
                && let Some((small, small_mime)) =
                    resize_image(bytes.clone(), &mime, 1_500_000, &comp_mode).await
            {
                bytes = small;
                mime = small_mime;
            }
            send_file_message(state, &contact_id, bytes, name, mime);
        }
    });
}

#[component]
fn SheetBackdrop(on_close: EventHandler<()>) -> Element {
    rsx! {
        div { class: "sheet-backdrop",
            onclick: move |_| on_close.call(()),
            onpointerdown: move |_| on_close.call(()),
        }
    }
}

/// Tworzenie ankiety: pytanie i 2-4 opcje.
#[component]
fn PollCreateModal(on_close: EventHandler<()>, on_create: EventHandler<String>) -> Element {
    let mut question = use_signal(String::new);
    let mut options = use_signal(|| vec![String::new(), String::new()]);
    let filled = options()
        .iter()
        .filter(|option| !option.trim().is_empty())
        .count();
    let valid = !question().trim().is_empty() && filled >= 2;
    rsx! {
        Modal {
            title: tid!("poll-new"),
            on_close: move |_| on_close.call(()),
            div { class: "form",
                div { class: "field",
                    span { class: "eyebrow", {tid!("poll-question")} }
                    input {
                        class: "input",
                        r#type: "text",
                        maxlength: "200",
                        value: "{question}",
                        oninput: move |e| question.set(e.value()),
                    }
                }
                for (index, option) in options().into_iter().enumerate() {
                    div { class: "field", key: "{index}",
                        span { class: "eyebrow", {tid!("poll-option", n: (index + 1) as i64)} }
                        input {
                            class: "input",
                            r#type: "text",
                            maxlength: "100",
                            value: "{option}",
                            oninput: move |e| options.write()[index] = e.value(),
                        }
                    }
                }
                if options().len() < 4 {
                    button {
                        class: "btn btn-soft btn-sm",
                        r#type: "button",
                        onclick: move |_| options.write().push(String::new()),
                        {tid!("poll-add-option")}
                    }
                }
                button {
                    class: "btn btn-primary",
                    r#type: "button",
                    disabled: !valid,
                    onclick: move |_| {
                        let poll = crate::messaging::PollText {
                            uid: crate::model::new_id("poll"),
                            question: question().trim().to_string(),
                            options: options()
                                .into_iter()
                                .map(|option| option.trim().to_string())
                                .filter(|option| !option.is_empty())
                                .collect(),
                        };
                        on_create.call(poll.encode());
                    },
                    {tid!("poll-create")}
                }
            }
        }
    }
}

/// Karta ankiety w dymku: pytanie, opcje z licznikiem i głosowanie.
/// Głosy to osobne wiadomości, więc licznik liczy się z historii czatu.
#[component]
fn PollCard(
    uid: String,
    question: String,
    options: Vec<String>,
    on_vote: EventHandler<usize>,
) -> Element {
    let state = use_context::<Signal<State>>();
    let votes = crate::messaging::poll_tally(&state.read(), &uid);
    let mine = votes.get(crate::messaging::MY_VOTE).copied();
    let counts: Vec<usize> = (0..options.len())
        .map(|index| votes.values().filter(|vote| **vote == index).count())
        .collect();
    let total: usize = counts.iter().sum();
    rsx! {
        div { class: "poll-card",
            div { class: "poll-question", "{question}" }
            for (index, option) in options.iter().enumerate() {
                {
                    let share = (counts[index] * 100).checked_div(total).unwrap_or(0);
                    rsx! {
                        button {
                            key: "{index}",
                            class: if mine == Some(index) { "poll-option voted" } else { "poll-option" },
                            r#type: "button",
                            onclick: move |_| on_vote.call(index),
                            span { class: "poll-bar", style: "width: {share}%" }
                            span { class: "poll-option-text", "{option}" }
                            span { class: "poll-option-count", "{counts[index]}" }
                        }
                    }
                }
            }
            div { class: "poll-total", {tid!("poll-votes", n: total as i64)} }
        }
    }
}

#[component]
fn Composer(
    contact_id: String,
    is_group: bool,
    channel_readonly: bool,
    is_self: bool,
    on_send: EventHandler<String>,
    attach_sheet: Signal<bool>,
    poll_open: Signal<bool>,
) -> Element {
    let state = use_context::<Signal<State>>();
    let mut draft = use_signal(String::new);
    let mut emoji_open = use_signal(|| false);
    let mut attach_sheet = attach_sheet;
    let mut poll_open = poll_open;
    let mut file_error = use_signal(|| false);
    let mut recording = use_signal(|| false);
    let can_send = !draft().trim().is_empty();

    rsx! {
        if emoji_open() {
            div { class: "emoji-panel",
                for emoji in EMOJIS {
                    button {
                        key: "{emoji}",
                        class: "emoji-btn",
                        r#type: "button",
                        onclick: move |_| {
                            draft.write().push_str(emoji);
                        },
                        "{emoji}"
                    }
                }
            }
        }

        if file_error() {
            div { class: "error small toast", style: "margin: 8px 16px 0;",
                span { {tid!("chat-file-too-big")} }
                button {
                    class: "toast-close",
                    r#type: "button",
                    aria_label: tid!("common-close"),
                    onclick: move |_| file_error.set(false),
                    "✕"
                }
            }
        }

        div { class: "composer",
            if recording() {
                div { class: "voice-live",
                    canvas { id: "voice-wave", class: "voice-live-wave", width: "600", height: "48" }
                    span { class: "voice-live-hint", {tid!("chat-record-stop")} }
                }
            } else {
            button {
                class: "icon-btn attach-btn",
                r#type: "button",
                aria_label: tid!("chat-attach"),
                title: tid!("chat-attach"),
                disabled: channel_readonly,
                onclick: move |_| { let next=!attach_sheet(); crate::devlog::log(format!("ui: attach_sheet toggle -> {next}")); attach_sheet.set(next); },
                svg {
                    view_box: "0 0 24 24",
                    width: "22",
                    height: "22",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    path { d: "M12 5v14M5 12h14" }
                }
            }
            div { class: "composer-input",
            textarea {
                id: "chat-input",
                class: "input",
                rows: "1",
                disabled: channel_readonly,
                placeholder: if channel_readonly { tid!("channel-readonly") } else { tid!("chat-placeholder") },
                autocomplete: "off",
                value: "{draft}",
                oninput: move |e| {
                    draft.set(e.value());
                    // Pole rośnie z treścią, ale nie wyżej niż kilka linii.
                    let _ = document::eval(
                        "const el=document.getElementById('chat-input'); if(el){el.style.height='auto'; el.style.height=Math.min(el.scrollHeight, 140)+'px';}",
                    );
                },
                onkeydown: move |e| {
                    // Enter zachowuje się jak w ustawieniach: domyślnie wysyła
                    // na komputerze, a na telefonie robi nową linię.
                    // Shift+Enter zawsze wstawia nową linię.
                    let enter_sends = state
                        .peek()
                        .extensions()
                        .enter_sends
                        .unwrap_or_else(crate::model::enter_sends_default);
                    if e.key() == Key::Enter
                        && !e.modifiers().contains(Modifiers::SHIFT)
                        && enter_sends
                    {
                        e.prevent_default();
                        if can_send {
                            crate::devlog::log("ui: send enter".to_string());
                            on_send.call(draft());
                            draft.set(String::new());
                            let _ = document::eval(
                                "const el=document.getElementById('chat-input'); if(el){el.style.height='auto';}",
                            );
                        }
                    }
                },
            }
            button {
                class: "icon-btn emoji-in-input",
                r#type: "button",
                aria_label: tid!("chat-emoji"),
                title: tid!("chat-emoji"),
                onclick: move |_| emoji_open.set(!emoji_open()),
                svg {
                    view_box: "0 0 24 24",
                    width: "20",
                    height: "20",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    circle { cx: "12", cy: "12", r: "9" }
                    path { d: "M8.5 14.5a4.5 4.5 0 0 0 7 0" }
                    circle { cx: "9", cy: "10", r: "1", fill: "currentColor", stroke: "none" }
                    circle { cx: "15", cy: "10", r: "1", fill: "currentColor", stroke: "none" }
                }
            }
            }
            }
            if recording() || !can_send {
            button {
                class: if recording() { "icon-btn rec-btn recording" } else { "icon-btn rec-btn" },
                r#type: "button",
                aria_label: if recording() { tid!("chat-record-stop") } else { tid!("chat-voice") },
                title: if recording() { tid!("chat-record-stop") } else { tid!("chat-voice") },
                disabled: channel_readonly,
                onclick: {
                    let cid = contact_id.clone();
                    move |_| {
                        // Drugie dotknięcie kończy nagranie; wynik wraca z evala.
                        if recording() {
                            crate::devlog::log("ui: voice_record stop".to_string());
                            let _ = document::eval(
                                "try { window.__voiceRec && window.__voiceRec.stop(); } catch (e) {}",
                            );
                            return;
                        }
                        crate::devlog::log("ui: voice_record start".to_string());
                        recording.set(true);
                        let cid = cid.clone();
                        spawn(async move {
                            let mut recording = recording;
                            let mut eval = document::eval(VOICE_START_JS);
                            let b64 = eval.recv::<String>().await.unwrap_or_default();
                            recording.set(false);
                            let Ok(bytes) = STANDARD.decode(&b64) else {
                                crate::devlog::log("ui: voice_record decode failed".to_string());
                                return;
                            };
                            if bytes.is_empty() {
                                crate::devlog::log("ui: voice_record empty".to_string());
                                return;
                            }
                            crate::devlog::log(format!("ui: voice_record send bytes={}", bytes.len()));
                            let mime = audio_mime(&bytes);
                            let ext = match mime {
                                "audio/ogg" => "ogg",
                                "audio/mp4" => "m4a",
                                _ => "webm",
                            };
                            let ts = crate::model::now();
                            send_file_message(
                                state,
                                &cid,
                                bytes,
                                format!("voice-{ts}.{ext}"),
                                mime.to_string(),
                            );
                        });
                    }
                },
                svg {
                    view_box: "0 0 24 24",
                    width: "20",
                    height: "20",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    if recording() {
                        rect { x: "7", y: "7", width: "10", height: "10", rx: "2", fill: "currentColor", stroke: "none" }
                    } else {
                        path { d: "M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3Z" }
                        path { d: "M5 11a7 7 0 0 0 14 0" }
                        path { d: "M12 18v3" }
                    }
                }
            }
            }
            if can_send && !recording() {
            button {
                class: "btn btn-primary send-btn",
                r#type: "button",
                aria_label: tid!("chat-send"),
                title: tid!("chat-send"),
                disabled: !can_send || channel_readonly,
                onclick: move |_| {
                    crate::devlog::log("ui: send button".to_string());
                    on_send.call(draft());
                    draft.set(String::new());
                },
                svg {
                    view_box: "0 0 24 24",
                    width: "20",
                    height: "20",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2.2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    path { d: "M4 12 20 4l-8 16-2.5-6.5L4 12Z" }
                }
                span { class: "sr-only", {tid!("chat-send")} }
            }
            }
        }
    }
}


/// Pole wyszukiwania w czacie: tekst trzyma lokalnie, a zapytanie wysyła do
/// rodzica dopiero po chwili bez pisania - wpisywanie nie przerysowuje historii.
#[component]
fn ChatSearchField(query: Signal<Option<String>>, on_close: EventHandler<()>) -> Element {
    let mut text = use_signal(|| query.peek().clone().unwrap_or_default());
    use_hook(move || {
        let mut query = query;
        spawn(async move {
            // Jedno trwałe eval: debounce po stronie JS, jedno zdarzenie do Rust.
            let mut eval = document::eval(
                r#"
                clearTimeout(window.__chatSearchTimer);
                window.__chatSearch = (text) => {
                    clearTimeout(window.__chatSearchTimer);
                    window.__chatSearchTimer = setTimeout(() => dioxus.send(text), 220);
                };
                "#,
            );
            while let Ok(value) = eval.recv::<String>().await {
                query.set(Some(value));
            }
        });
    });
    rsx! {
        div { class: "chat-search",
            input {
                id: "chat-search-input",
                class: "input",
                r#type: "search",
                placeholder: tid!("search-messages"),
                value: "{text}",
                oninput: move |e| {
                    let value = e.value();
                    text.set(value.clone());
                    // Tekst trafia do JS jako base64 - bez wstawiania surowego napisu.
                    let b64 = STANDARD.encode(value.as_bytes());
                    let _ = document::eval(&format!(
                        "window.__chatSearch && window.__chatSearch(new TextDecoder().decode(Uint8Array.from(atob('{b64}'), (c) => c.charCodeAt(0))));"
                    ));
                },
            }
            button {
                class: "icon-btn",
                r#type: "button",
                aria_label: tid!("common-close"),
                onclick: move |_| on_close.call(()),
                "✕"
            }
        }
    }
}

/// Pole edycji wiadomości: szkic trzyma lokalnie, więc pisanie nie
/// przerysowuje całej historii czatu.
#[component]
fn EditBox(initial: String, on_save: EventHandler<String>, on_cancel: EventHandler<()>) -> Element {
    let mut draft = use_signal(|| initial);
    rsx! {
        div { class: "edit-box",
            textarea {
                class: "input edit-input",
                value: "{draft}",
                oninput: move |e| draft.set(e.value()),
            }
            div { class: "edit-actions",
                button {
                    class: "btn btn-primary btn-sm",
                    r#type: "button",
                    onclick: move |_| {
                        let text = draft();
                        if !text.trim().is_empty() {
                            on_save.call(text);
                        }
                        on_cancel.call(());
                    },
                    {tid!("common-save")}
                }
                button {
                    class: "btn btn-ghost btn-sm",
                    r#type: "button",
                    onclick: move |_| on_cancel.call(()),
                    {tid!("common-cancel")}
                }
            }
        }
    }
}

/// Rozmiar bajtów po ludzku (B/KB/MB/GB) - do postępu wysyłki.
fn size_label(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

/// Skrót tekstu do podglądu w dymku (pierwsze 500 znaków).
fn short_text(text: &str) -> String {
    let mut out: String = text.chars().take(500).collect();
    if text.chars().count() > 500 {
        out.push('…');
    }
    out
}

/// Zapisuje bieżącą klatkę wideo (canvas) albo obraz z podglądu.
fn save_media(kind: &str, name: &str) {
    let js = if kind == "video" {
        format!(
            r#"
            (() => {{
                const v = document.getElementById('lightbox-media');
                if (!v || !v.videoWidth) return;
                const c = document.createElement('canvas');
                c.width = v.videoWidth;
                c.height = v.videoHeight;
                c.getContext('2d').drawImage(v, 0, 0);
                const a = document.createElement('a');
                a.href = c.toDataURL('image/png');
                a.download = {name:?} + '.png';
                document.body.appendChild(a);
                a.click();
                a.remove();
            }})();
            "#
        )
    } else {
        format!(
            r#"
            (() => {{
                const el = document.getElementById('lightbox-media');
                if (!el || !el.src) return;
                const a = document.createElement('a');
                a.href = el.src;
                a.download = {name:?};
                document.body.appendChild(a);
                a.click();
                a.remove();
            }})();
            "#
        )
    };
    let _ = document::eval(&js);
}


/// Wybór osób do dodania do istniejącej grupy MLS.
#[component]
fn AddMemberModal(
    group_id: String,
    existing: Vec<String>,
    on_close: EventHandler<()>,
) -> Element {
    let state = use_context::<Signal<State>>();
    let mut selected = use_signal(Vec::<String>::new);

    let snapshot = state.read();
    let candidates: Vec<crate::model::Contact> = snapshot
        .active_identity()
        .map(|identity| {
            snapshot
                .contacts_for(&identity.id)
                .into_iter()
                .filter(|c| {
                    !c.is_self
                        && !c.is_collective()
                        && crate::crypto::is_ready(c)
                        && !existing.contains(&c.address)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    rsx! {
        Modal {
            title: tid!("groups-add-member"),
            on_close: move |_| on_close.call(()),
            if candidates.is_empty() {
                p { class: "hint", {tid!("groups-no-contacts")} }
            }
            div { class: "member-list",
                for contact in candidates {
                    {
                        let cid = contact.id.clone();
                        rsx! {
                            label { key: "{contact.id}", class: "check-row",
                                input {
                                    r#type: "checkbox",
                                    checked: selected().contains(&contact.id),
                                    onchange: move |e: FormEvent| {
                                        if e.checked() {
                                            if !selected().contains(&cid) {
                                                selected.write().push(cid.clone());
                                            }
                                        } else {
                                            selected.write().retain(|x| x != &cid);
                                        }
                                    },
                                }
                                Avatar { name: contact.name.clone(), seed: contact.seed, size: "sm".to_string() }
                                span { "{contact.name}" }
                            }
                        }
                    }
                }
            }
            div { class: "form-actions",
                button {
                    class: "btn btn-ghost",
                    r#type: "button",
                    onclick: move |_| on_close.call(()),
                    {tid!("common-cancel")}
                }
                button {
                    class: "btn btn-primary",
                    r#type: "button",
                    disabled: selected().is_empty(),
                    onclick: move |_| {
                        crate::messaging::add_group_members(state, &group_id, selected());
                        on_close.call(());
                    },
                    {tid!("groups-add")}
                }
            }
        }
    }
}

/// Zapisuje plik na urządzeniu: Android - systemowe okno „zapisz jako”,
/// komputer - katalog Pobrane, przeglądarka - pobieranie.
/// Zwraca ścieżkę, gdy plik zapisano od razu.
fn save_bytes(name: &str, mime: &str, bytes: &[u8]) -> Option<String> {
    let name: String = name
        .chars()
        .map(|c| if matches!(c, '"' | '/' | '\\') { '_' } else { c })
        .collect();
    // MIME pochodzi od nadawcy - do kodu JS trafia tylko oczyszczony
    // i zacytowany (nigdy wstawiany surowo w cudzysłów).
    let mime = safe_mime(mime);
    #[cfg(target_os = "android")]
    {
        let base64 = STANDARD.encode(bytes);
        let _ = document::eval(&format!(
            "window.FearlessAndroid && window.FearlessAndroid.saveFile({}, {}, \"{base64}\");",
            crate::clipboard::js_string(&name),
            crate::clipboard::js_string(&mime),
        ));
        None
    }
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    {
        let _ = &mime;
        let dir = directories::UserDirs::new()
            .and_then(|dirs| dirs.download_dir().map(|path| path.to_path_buf()))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let file = dir.join(&name);
        std::fs::write(&file, bytes).ok()?;
        Some(file.to_string_lossy().to_string())
    }
    #[cfg(all(not(target_os = "android"), target_arch = "wasm32"))]
    {
        let base64 = STANDARD.encode(bytes);
        let url = format!("data:{mime};base64,{base64}");
        let _ = document::eval(&format!(
            "const a = document.createElement('a'); a.href = {}; a.download = {}; a.click();",
            crate::clipboard::js_string(&url),
            crate::clipboard::js_string(&name),
        ));
        None
    }
}

/// Spis plików rozmowy: kategorie (zdjęcia, filmy, audio, dokumenty),
/// pobieranie i podgląd w miejscu.
#[component]
fn FilesModal(contact_id: String, on_close: EventHandler<()>) -> Element {
    let state = use_context::<Signal<State>>();
    let mut category = use_signal(|| 0usize);
    let mut saved = use_signal(|| Option::<String>::None);

    // Tylko referencje: modal pokazuje metadane, a bajty pliku czytamy
    // dopiero po kliknięciu „pobierz” - bez kopii buforów przy renderze.
    let snapshot = state.read();
    let attachments: Vec<(&str, &Attachment)> = snapshot
        .messages
        .iter()
        .filter(|m| m.contact_id == contact_id)
        .filter_map(|m| {
            m.attachment
                .as_ref()
                .map(|attachment| (m.id.as_str(), attachment))
        })
        .collect();

    let in_category = |attachment: &Attachment, index: usize| match index {
        1 => attachment.mime.starts_with("video/"),
        2 => attachment.mime.starts_with("audio/"),
        3 => {
            !attachment.mime.starts_with("image/")
                && !attachment.mime.starts_with("video/")
                && !attachment.mime.starts_with("audio/")
        }
        _ => attachment.mime.starts_with("image/"),
    };
    let shown: Vec<(&str, &Attachment)> = attachments
        .iter()
        .copied()
        .filter(|entry| in_category(entry.1, category()))
        .collect();

    rsx! {
        Modal { title: tid!("chat-files"), on_close,
            div { class: "chat-filters",
                for (index, key) in ["files-images", "files-videos", "files-audio", "files-documents"].iter().enumerate() {
                    button {
                        key: "{key}",
                        class: if category() == index { "filter-chip active" } else { "filter-chip" },
                        r#type: "button",
                        onclick: move |_| category.set(index),
                        {tid!(key)}
                    }
                }
            }
            if shown.is_empty() {
                p { class: "hint", {tid!("files-empty")} }
            } else {
                div { class: "list",
                    for (message_id, attachment) in shown {
                        {
                            let message_id = message_id.to_string();
                            let save_name = attachment.name.clone();
                            let save_mime = attachment.mime.clone();
                            rsx! {
                                div { key: "{attachment.name}-{attachment.size_bytes()}", class: "row",
                                    span { class: "file-glyph", "📄" }
                                    div { class: "row-main",
                                        span { class: "row-name", "{attachment.name}" }
                                        span { class: "row-sub", "{attachment.size_label()} · {attachment.mime}" }
                                    }
                                    button {
                                        class: "btn btn-soft btn-sm",
                                        r#type: "button",
                                        onclick: move |_| {
                                            // Bajty rozwiązujemy dopiero teraz, z bieżącego stanu.
                                            let bytes = state
                                                .peek()
                                                .messages
                                                .iter()
                                                .find(|m| m.id == message_id)
                                                .and_then(|m| m.attachment.as_ref())
                                                .and_then(crate::media::resolve);
                                            match bytes {
                                                Some(bytes) => {
                                                    if let Some(path) = save_bytes(&save_name, &save_mime, &bytes) {
                                                        saved.set(Some(path));
                                                    }
                                                }
                                                None => {
                                                    *crate::state::NET_LAST_ERROR.write() =
                                                        Some(tid!("media-unavailable").to_string());
                                                }
                                            }
                                        },
                                        {tid!("files-download")}
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(path) = saved() {
                p { class: "hint", {tid!("qr-saved", path: path)} }
            }
        }
    }
}
