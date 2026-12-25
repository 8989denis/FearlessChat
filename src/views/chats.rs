use crate::components::{Avatar, Modal, StoryAvatar, VerifiedBadge, icon, story_frame};
use crate::state::{NetStatus, NET_STATUS, STORY_VIEWER};
use crate::model::{Contact, Delivery, State, StoryMessage, format_time, now};
use std::collections::HashMap;
use crate::nav::use_navigation;
use crate::views::chat_window::{data_url, guess_mime, resize_image, sniff_mime};
use crate::views::{AddContactModal, ChatWindow};
use dioxus::prelude::*;
use dioxus_i18n::tid;

/// Ile czasu zostało do wygaśnięcia, po ludzku.
pub fn time_left(secs: i64) -> String {
    if secs <= 0 {
        tid!("story-expired").to_string()
    } else if secs < 3600 {
        format!("{} min", (secs / 60).max(1))
    } else if secs < 86_400 {
        format!("{} h", secs / 3600)
    } else {
        format!("{} d", secs / 86_400)
    }
}

/// Lekki podgląd ostatniej wiadomości - bez kopiowania załączników.
#[derive(Clone, PartialEq)]
struct LastPreview {
    ts: i64,
    text: String,
    time: String,
    failed: bool,
}

#[component]
fn ChatRow(
    contact: Contact,
    last: Option<LastPreview>,
    mls: bool,
    online: bool,
    on_open: EventHandler<String>,
    on_hold: EventHandler<Contact>,
    #[props(default)]
    avatar: String,
) -> Element {
    let id = contact.id.clone();
    let unread = contact.unread;
    let is_group = contact.is_group();
    let is_channel = contact.is_channel();
    let members = contact.members.len();
    // Przytrzymanie wiersza otwiera arkusz akcji (jak w Messengerze).
    let hold_contact = contact.clone();
    let mut hold_gen = use_signal(|| 0u32);
    let mut suppress_click = use_signal(|| false);
    let preview = last
        .as_ref()
        .map(|p| p.text.clone())
        .unwrap_or_else(|| tid!("chat-empty").to_string());
    let time = last.as_ref().map(|p| p.time.clone()).unwrap_or_default();
    let dim = last.as_ref().map(|p| p.failed).unwrap_or(true);

    rsx! {
        div {
            class: "row chat-row",
            role: "button",
            tabindex: "0",
            onpointerdown: move |_| {
                let generation = hold_gen() + 1;
                hold_gen.set(generation);
                suppress_click.set(false);
                let hold_contact = hold_contact.clone();
                spawn(async move {
                    let mut ev = document::eval(
                        "setTimeout(() => dioxus.send('hold'), 450);",
                    );
                    if ev.recv::<String>().await.is_ok() && hold_gen() == generation {
                        on_hold.call(hold_contact);
                        suppress_click.set(true);
                    }
                });
            },
            onpointerup: move |_| hold_gen.set(hold_gen() + 1),
            onpointerleave: move |_| hold_gen.set(hold_gen() + 1),
            onclick: move |_| {
                if suppress_click() {
                    suppress_click.set(false);
                    return;
                }
                on_open.call(id.clone());
            },
            onkeydown: {
                let id = contact.id.clone();
                move |e: KeyboardEvent| {
                    if e.key() == Key::Enter || e.key() == Key::Character(" ".into()) {
                        on_open.call(id.clone());
                    }
                }
            },
            StoryAvatar { contact_id: contact.id.clone(), name: contact.name.clone(), seed: contact.seed, size: "md".to_string(), online, avatar }
            div { class: "row-main",
                div { class: "row-top",
                    span { class: "row-name", "{contact.name}" }
                    VerifiedBadge { verified: contact.verified }
                    if contact.is_self {
                        span { class: "tag", "{tid!(\"chats-self-tag\")}" }
                    }
                    if is_channel {
                        span { class: "tag tag-ok", "{tid!(\"chats-channel-tag\")}" }
                    } else if is_group {
                        span { class: "tag", "{tid!(\"chats-group-tag\")} {members}" }
                    } else if mls {
                        span { class: "tag tag-e2ee", "E2EE" }
                    }
                    span { class: "row-time", "{time}" }
                }
                div { class: "row-bottom",
                    span { class: if dim { "row-preview dim" } else { "row-preview" }, "{preview}" }
                    if unread > 0 {
                        span { class: "unread", "{ unread }" }
                    }
                }
            }
        }
    }
}

/// Sekcja listy rozmów z nagłówkiem (np. „Notatki”, „Osoby”).
/// `latest` to raz policzona mapa ostatnich wiadomości (zamiast skanu per wiersz).
#[component]
fn ChatSection(
    title: String,
    contacts: Vec<Contact>,
    latest: HashMap<String, LastPreview>,
    mls_ids: Vec<String>,
    on_hold: EventHandler<Contact>,
) -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let my_avatar = {
        let snap = state.peek();
        snap.active_identity().and_then(|i| snap.extensions().identity_avatars.get(&i.id).cloned()).unwrap_or_default()
    };
    rsx! {
        if !title.is_empty() {
            div { class: "list-section-title", "{title}" }
        }
        div { class: "list",
            for contact in contacts {
                ChatRow {
                    key: "{contact.id}",
                    last: latest.get(&contact.id).cloned(),
                    mls: mls_ids.contains(&contact.id),
                    online: state.peek().is_online_contact(&contact.id),
                    contact: contact.clone(),
                    avatar: if contact.is_self { my_avatar.clone() } else { String::new() },
                    on_hold,
                    on_open: move |id: String| {
                        state.write().mark_read(&id);
                        nav.open_chat(id);
                    },
                }
            }
        }
    }
}

/// Usuwa aktualną myśl (tekstową relację) użytkownika.
fn clear_thought(mut state: Signal<State>, self_id: &str) {
    let old: Vec<String> = state
        .peek()
        .active_stories(self_id)
        .into_iter()
        .filter(|s| story_frame(&s.body).is_none())
        .map(|s| s.id.clone())
        .collect();
    for id in old {
        state.write().remove_story(&id);
    }
    let _ = state.read(); // refresh
}

/// Publikuje myśl: jedna na raz - starsze czysto tekstowe relacje znikają,
/// a nowa od razu leci do kontaktów.
fn publish_thought(mut state: Signal<State>, self_id: &str, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    let old: Vec<String> = state
        .peek()
        .active_stories(self_id)
        .into_iter()
        .filter(|s| story_frame(&s.body).is_none())
        .map(|s| s.id.clone())
        .collect();
    for id in old {
        state.write().remove_story(&id);
    }
    let id = state.write().add_story_message(self_id, text, 86_400);
    crate::messaging::send_story(state, &id);
}

/// Suwak czasu życia relacji działa logarytmicznie: od minuty do 7 dni,
/// więc i sekundy, i tygodnie są wygodne do ustawienia.
fn ttl_from_pos(pos: u64) -> u64 {
    const MIN: f64 = 60.0;
    const MAX: f64 = 604_800.0;
    let t = pos.min(1000) as f64 / 1000.0;
    (MIN * (MAX / MIN).powf(t)) as u64
}

fn pos_from_ttl(ttl: u64) -> u64 {
    const MIN: f64 = 60.0;
    const MAX: f64 = 604_800.0;
    let ttl = ttl.clamp(60, 604_800) as f64;
    ((ttl / MIN).ln() / (MAX / MIN).ln() * 1000.0).round() as u64
}

/// Pasek relacji: jedna obwódka na osobę (własna + znajomi z aktywnymi
/// relacjami). Klik wchodzi w przegląd relacji tej osoby - segmenty postępu,
/// poprzednia/następna - jak na Instagramie.
#[component]
fn StoriesBar(self_contact: Option<Contact>) -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let mut composer_open = use_signal(|| false);
    // (id kontaktu, numer relacji w przeglądzie)
    // Krótka „myśl” (tekst) publikowana z dymka nad relacjami.
    let mut thought = use_signal(String::new);
    let mut thought_open = use_signal(|| false);
    let mut ttl = use_signal(|| 86_400u64);
    // Zdjęcie/film do stories („img:data:…” / „vid:data:…”), zamiast samego tekstu.
    let mut story_media = use_signal(|| Option::<String>::None);

    // Plik z natywnego wyboru (most w Shell) trafia do relacji jako media.
    use_effect(move || {
        let Some((purpose, path, name, claimed)) = crate::state::PICKED_FILE() else {
            return;
        };
        if purpose != "story-file-input" {
            return;
        }
        *crate::state::PICKED_FILE.write() = None;
        spawn(async move {
            let mut story_media = story_media;
            let bytes = crate::views::read_picked_file(path.clone()).await;
            // Kopia w katalogu aplikacji nie jest już potrzebna.
            let _ = std::fs::remove_file(&path);
            let Some(bytes) = bytes else {
                return;
            };
            let mut mime = sniff_mime(&bytes)
                .map(str::to_string)
                .unwrap_or_else(|| guess_mime(&name, claimed));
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
            let url = data_url(&mime, &bytes);
            let body = if mime.starts_with("video/") {
                format!("vid:{url}")
            } else {
                format!("img:{url}")
            };
            story_media.set(Some(body));
        });
    });

    // Usuwanie wygasłych historii tylko wtedy, gdy faktycznie coś wygasło
    // (każdy zapis stanu to zapis całej bazy).
    use_effect(move || {
        let expired = state
            .read()
            .story_messages
            .iter()
            .any(|s| s.ts.saturating_add(s.ttl as i64) <= now());
        if expired {
            state.write().cleanup_expired_stories(now());
        }
    });

    let Some(self_contact) = self_contact else {
        return rsx! {};
    };
    let self_id = self_contact.id.clone();
    let my_avatar = {
        let snap = state.read();
        snap.active_identity()
            .and_then(|i| snap.extensions().identity_avatars.get(&i.id).cloned())
            .unwrap_or_default()
    };
    let avatar_name = self_contact.name.clone();
    let avatar_seed = self_contact.seed;
    let self_id_thought = self_id.clone();
    let self_id_button = self_id.clone();

    // Obwódki: pierwsza zawsze własna, potem wszyscy znajomi (z relacjami
    // najpierw, reszta dalej) - rząd przewija się w bok jak w Messengerze.
    let snapshot = state();
    // (id, nazwa, seed awatara, relacje, online, wszystkie obejrzane)
    let mut rings: Vec<(String, String, u64, Vec<StoryMessage>, bool, bool)> = Vec::new();
    let own_all: Vec<StoryMessage> = snapshot
        .active_stories(&self_id)
        .into_iter()
        .cloned()
        .collect();
    let latest_thought = own_all
        .iter()
        .rev()
        .find(|s| story_frame(&s.body).is_none())
        .map(|s| s.body.clone());
    let own_media: Vec<StoryMessage> = own_all.into_iter().filter(|s| story_frame(&s.body).is_some()).collect();
    rings.push((self_id.clone(), avatar_name.clone(), avatar_seed, own_media, false, false));
    if let Some(identity_id) = snapshot.active_identity_id().cloned() {
        // Rozszerzenia parsujemy raz - `extensions()` dekoduje cały blok
        // MessagePack, a nie zmienia się między kontaktami w tej klatce.
        let extensions = snapshot.extensions();
        for contact in snapshot.contacts_for(&identity_id) {
            if contact.id == self_id || contact.is_collective() {
                continue;
            }
            let items: Vec<StoryMessage> = snapshot
                .active_stories(&contact.id)
                .into_iter()
                .filter(|s| story_frame(&s.body).is_some())
                .cloned()
                .collect();
            let seen = !items.is_empty() && items.iter().all(|s| snapshot.story_seen(&s.id));
            rings.push((
                contact.id.clone(),
                contact.name.clone(),
                contact.seed,
                items,
                crate::model::is_online(contact, &extensions.presence),
                seen,
            ));
        }
        // Stabilnie: relacje najpierw, potem reszta znajomych bez zmian kolejności.
        rings.sort_by_key(|(_, _, _, items, _, _)| items.is_empty());
    }


    rsx! {
        div { class: "stories-wrap",
            // Myśl: klik w dymek -> edycja w miejscu (Enter zapisuje, puste usuwa).
            if thought_open() {
                input {
                    class: "thought-bubble thought-bubble-edit",
                    r#type: "text",
                    maxlength: "200",
                    placeholder: tid!("thought-placeholder"),
                    value: "{thought}",
                    autofocus: true,
                    oninput: {
                        let mut state = state;
                        let self_id = self_id_thought.clone();
                        move |e: FormEvent| {
                            let v = e.value();
                            thought.set(v.clone());
                            if v.trim().is_empty() {
                                clear_thought(state, &self_id);
                            }
                        }
                    },
                    onkeydown: {
                        let mut state = state;
                        let self_id = self_id_thought.clone();
                        move |e: KeyboardEvent| {
                            if e.key() == Key::Enter {
                                let v = thought();
                                if v.trim().is_empty() {
                                    clear_thought(state, &self_id);
                                } else {
                                    publish_thought(state, &self_id, &v);
                                }
                                thought_open.set(false);
                            }
                        }
                    },
                    onblur: {
                        let mut state = state;
                        let self_id = self_id_button.clone();
                        move |_| {
                            let v = thought();
                            if v.trim().is_empty() {
                                clear_thought(state, &self_id);
                            } else {
                                publish_thought(state, &self_id, &v);
                            }
                            thought_open.set(false);
                        }
                    },
                }
            } else {
                button {
                    class: "thought-bubble",
                    r#type: "button",
                    onclick: {
                        let t = latest_thought.clone().unwrap_or_default();
                        move |_| {
                            thought.set(t.clone());
                            thought_open.set(true);
                        }
                    },
                    if let Some(text) = latest_thought.clone() {
                        "{text}"
                    } else {
                        {tid!("thought-placeholder")}
                    }
                }
            }
        div { class: "stories",
            for (contact_id, name, seed, items, online, seen) in rings.iter() {
                {
                    let cid = contact_id.clone();
                    let frame = items
                        .last()
                        .and_then(|s| story_frame(&s.body))
                        .map(|(kind, url)| (kind.to_string(), url.to_string()));
                    let is_self = contact_id == &self_id;
                    let empty = items.is_empty();
                    let shown_name = if is_self { tid!("story-yours").to_string() } else { name.clone() };
                    // Najnowsza myśl (tekst) kontaktu - widoczna nad jego kółkiem.
                    let latest_thought = items
                        .last()
                        .filter(|s| story_frame(&s.body).is_none())
                        .map(|s| s.body.clone());
                    rsx! {
                        div {
                            key: "{contact_id}",
                            class: "story",
                            button {
                            class: if empty && is_self { "story-ring add" } else if empty { "story-ring none" } else if *seen { "story-ring seen" } else { "story-ring" },
                            r#type: "button",
                            onclick: {
                                let chat_id = contact_id.clone();
                                move |_| {
                                    if is_self && empty {
                                        composer_open.set(true);
                                    } else if empty {
                                        nav.open_chat(chat_id.clone());
                                    } else {
                                        *STORY_VIEWER.write() = Some((cid.clone(), 0));
                                    }
                                }
                            },
                                {
                                    match frame {
                                        Some((kind, url)) => rsx! {
                                            div { class: "story-inner story-inner-media",
                                                if kind == "img" {
                                                    img { src: "{url}", alt: "" }
                                                } else {
                                                    video { src: "{url}", autoplay: true, muted: true, r#loop: true, playsinline: true, preload: "metadata" }
                                                }
                                            }
                                        },
                                        None => rsx! {
                                            div { class: "story-inner story-inner-avatar",
                                                Avatar {
                                                    name: name.clone(),
                                                    seed: *seed,
                                                    online: *online,
                                                    avatar: if is_self { my_avatar.clone() } else { String::new() }
                                                }
                                            }
                                        },
                                    }
                                }
                            }
                            // Osobny przycisk: zawsze tworzy nową relację.
                            if is_self {
                                button {
                                    class: "story-add-badge",
                                    r#type: "button",
                                    aria_label: tid!("story-new-title"),
                                    onclick: move |_| composer_open.set(true),
                                    "+"
                                }
                            }
                            span { class: "story-name", "{shown_name}" }
                        }
                    }
                }
            }
            }
        }

        if composer_open() {
            Modal {
                title: tid!("story-new-title"),
                on_close: move |_| composer_open.set(false),
                div { class: "form",
                    div { class: "field",
                        span { class: "eyebrow", {tid!("wall-media")} }
                        // Nakładka na etykietę: Android otwiera wybór plików tylko
                        // przy prawdziwym dotknięciu elementu input.
                        label { class: "btn btn-soft btn-sm attach-btn",
                            {tid!("wall-pick-file")}
                            input {
                                id: "story-file-input",
                                class: "attach-input",
                                r#type: "file",
                                accept: "image/*,video/*",
                                onchange: move |evt: FormEvent| {
                                let files = evt.files();
                                spawn(async move {
                                    let mut story_media = story_media;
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
                                            let url = data_url(&mime, &bytes);
                                            let body = if mime.starts_with("video/") {
                                                format!("vid:{url}")
                                            } else {
                                                format!("img:{url}")
                                            };
                                            story_media.set(Some(body));
                                        }
                                    }
                                });
                            },
                            }
                        }

                        if let Some(body) = story_media() {
                            div { class: "story-media-preview",
                                if let Some(url) = body.strip_prefix("img:") {
                                    img { src: "{url}", alt: "" }
                                } else if let Some(url) = body.strip_prefix("vid:") {
                                    video { src: "{url}", muted: true, playsinline: true }
                                }
                                button {
                                    class: "btn btn-ghost btn-sm",
                                    r#type: "button",
                                    onclick: move |_| story_media.set(None),
                                    {tid!("common-delete")}
                                }
                            }
                        }
                    }
                    div { class: "field",
                        span { class: "eyebrow", {tid!("story-ttl")} }
                        input {
                            r#type: "range",
                            class: "input range",
                            min: "0",
                            max: "1000",
                            value: "{pos_from_ttl(ttl())}",
                            oninput: move |e| ttl.set(ttl_from_pos(e.value().parse().unwrap_or(500))),
                        }
                        span { class: "hint", {time_left(ttl() as i64)} }
                    }
                    div { class: "form-actions",
                        button {
                            class: "btn btn-ghost",
                            r#type: "button",
                            onclick: move |_| composer_open.set(false),
                            {tid!("common-cancel")}
                        }
                        button {
                            class: "btn btn-primary",
                            r#type: "button",
                            disabled: story_media().is_none(),
                            onclick: move |_| {
                                let body = story_media().unwrap_or_default();
                                if body.is_empty() {
                                    return;
                                }
                                let id = state.write().add_story_message(&self_id, &body, ttl());
                                // Relacja jest od razu rozsyłana kontaktom przez mixnet.
                                crate::messaging::send_story(state, &id);
                                story_media.set(None);
                                composer_open.set(false);
                            },
                            {tid!("story-publish")}
                        }
                    }
                }
            }
        }

    }
}

/// Zakładka Czaty: lista rozmów aktywnej tożsamości albo otwarty czat.
#[component]
pub fn Chats() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let mut adding = use_signal(|| false);
    let mut filter = use_signal(|| 0usize);
    let mut creating = use_signal(|| Option::<bool>::None);
    let mut search_open = use_signal(|| false);
    let mut search_query = use_signal(String::new);
    let mut search_modal_open = use_signal(|| false);
    let mut fab_open = use_signal(|| false);
    let mut invites_open = use_signal(|| false);

    // Escape or losing window focus closes the invites panel - no explicit X.
    use_hook(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                if (!window.__invitesWatch) {
                    window.__invitesWatch = true;
                    document.addEventListener('keydown', (e) => {
                        if (e.key === 'Escape') dioxus.send('close');
                    });
                    window.addEventListener('blur', () => dioxus.send('close'));
                }
                "#
            );
            while eval.recv::<String>().await.is_ok() {
                invites_open.set(false);
            }
        });
    });

    if let Some(chat_id) = nav.chat()
        && state().contact(&chat_id).is_some() {
            return rsx! { ChatWindow {} };
        }

    // Czytamy przez referencje: bez kopiowania całego stanu z mediami.
    let snapshot = state.read();
    let identity = snapshot.active_identity().map(|i| i.id.clone());
    let contacts: Vec<Contact> = match identity.as_ref() {
        Some(identity_id) => snapshot
            .contacts_for(identity_id)
            .into_iter()
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    let self_contact = contacts.iter().find(|c| c.is_self).cloned();
    let invites = snapshot.extensions().invites;
    // Arkusz akcji czatu trzymany na poziomie strony - wiersze mają
    // content-visibility, które zawęża pozycjonowanie fixed do wiersza.
    let mut sheet_contact = use_signal(|| Option::<Contact>::None);
    let mut confirm_delete = use_signal(|| false);

    // Ostatnia wiadomość na kontakt liczona raz (O(n)) i bez załączników.
    let mut latest: HashMap<String, LastPreview> = HashMap::new();
    for message in &snapshot.messages {
        // Votes are metadata counted by the poll card - keep the previous preview.
        if crate::messaging::decode_vote_text(&message.body).is_some() {
            continue;
        }
        let newer = latest
            .get(&message.contact_id)
            .map(|current| message.ts >= current.ts)
            .unwrap_or(true);
        if newer {
            // A poll previews as its question; a voice message as a label,
            // not the recorded file name.
            let body = if let Some(poll) = crate::messaging::PollText::decode(&message.body) {
                format!("📊 {}", poll.question)
            } else {
                match &message.attachment {
                    Some(attachment) if attachment.mime.starts_with("audio/") => {
                        format!("🎙 {}", tid!("chat-voice"))
                    }
                    _ => message.body.clone(),
                }
            };
            let text = if message.outgoing {
                format!("{} {}", tid!("chats-you-prefix"), body)
            } else {
                body
            };
            latest.insert(
                message.contact_id.clone(),
                LastPreview {
                    ts: message.ts,
                    text,
                    time: format_time(message.ts),
                    failed: matches!(message.delivery, Delivery::Failed),
                },
            );
        }
    }

    let filtered: Vec<Contact> = match filter() {
        1 => contacts.iter().filter(|c| c.unread > 0).cloned().collect(),
        2 => contacts
            .iter()
            .filter(|c| !c.is_self && !c.is_collective())
            .cloned()
            .collect(),
        3 => contacts
            .iter()
            .filter(|c| c.kind() == crate::model::ContactType::Group)
            .cloned()
            .collect(),
        4 => contacts
            .iter()
            .filter(|c| c.kind() == crate::model::ContactType::Channel)
            .cloned()
            .collect(),
        _ => contacts.clone(),
    };
    // Wpisywanie w okrągłej wyszukiwarce zawęża listę na żywo.
    let query = search_query().trim().to_lowercase();
    let filtered: Vec<Contact> = if query.is_empty() {
        filtered
    } else {
        filtered
            .into_iter()
            .filter(|c| {
                c.name.to_lowercase().contains(&query)
                    || c.address.to_lowercase().contains(&query)
            })
            .collect()
    };
    let notes: Vec<Contact> = filtered.iter().filter(|c| c.is_self).cloned().collect();
    let channels: Vec<Contact> = filtered
        .iter()
        .filter(|c| c.kind() == crate::model::ContactType::Channel)
        .cloned()
        .collect();
    let groups: Vec<Contact> = filtered
        .iter()
        .filter(|c| c.kind() == crate::model::ContactType::Group)
        .cloned()
        .collect();
    let people: Vec<Contact> = filtered
        .iter()
        .filter(|c| !c.is_self && !c.is_collective())
        .cloned()
        .collect();
    let mls_ids: Vec<String> = contacts
        .iter()
        .filter(|c| snapshot.has_group(&c.id))
        .map(|c| c.id.clone())
        .collect();
    // Nazwa aplikacji „żyje”: kolor i animacja zależą od połączenia z mixnetem.
    let net = NET_STATUS();
    let net_class = match net {
        NetStatus::Ready => "app-live",
        NetStatus::Error(_) => "app-offline",
        _ => "app-waiting",
    };

    rsx! {
        div { class: "page",
            header { class: "page-head",
                div {
                    h1 { class: "page-title app-name {net_class}", {crate::APP_NAME} }
                }
                div { class: "page-actions",
                    button {
                        class: "icon-btn notify-btn",
                        r#type: "button",
                        aria_label: tid!("invites-title"),
                        title: tid!("invites-title"),
                        onclick: move |_| invites_open.set(true),
                        if !invites.is_empty() {
                            span { class: "notify-badge", "{invites.len()}" }
                        }
                        svg {
                            view_box: "0 0 24 24",
                            width: "20",
                            height: "20",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            path { d: "M6 9a6 6 0 0 1 12 0c0 5 2 6 2 6H4s2-1 2-6" }
                            path { d: "M10 20a2 2 0 0 0 4 0" }
                        }
                    }
                    if invites_open() {
                        div { class: "notify-pop",
                            div { class: "notify-head",
                                span { class: "notify-title", {tid!("invites-title")} }
                            }
                            if invites.is_empty() {
                                p { class: "hint", {tid!("invites-empty")} }
                            } else {
                                div { class: "list",
                                    for invite in invites.iter().cloned() {
                                        div { key: "{invite.id}", class: "row",
                                            span { class: "file-glyph", if invite.channel { "📢" } else { "👥" } }
                                            div { class: "row-main",
                                                span { class: "row-name", "{invite.name}" }
                                                span { class: "row-sub",
                                                    {tid!("invite-from", name: invite.from_name.clone())}
                                                }
                                            }
                                            button {
                                                class: "btn btn-primary btn-sm",
                                                r#type: "button",
                                                onclick: {
                                                    let id = invite.id.clone();
                                                    move |_| crate::messaging::accept_invite(state, &id)
                                                },
                                                {tid!("invite-accept")}
                                            }
                                            button {
                                                class: "btn btn-ghost btn-sm",
                                                r#type: "button",
                                                onclick: {
                                                    let id = invite.id.clone();
                                                    move |_| crate::messaging::decline_invite(state, &id)
                                                },
                                                {tid!("invite-decline")}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            StoriesBar { self_contact }

            div { class: "chat-filters",
                button {
                    class: if filter() == 0 { "filter-chip active" } else { "filter-chip" },
                    r#type: "button",
                    onclick: move |_| filter.set(0),
                    {tid!("chats-filter-all")}
                }
                button {
                    class: if filter() == 1 { "filter-chip active" } else { "filter-chip" },
                    r#type: "button",
                    onclick: move |_| filter.set(1),
                    {tid!("chats-filter-unread")}
                }
                button {
                    class: if filter() == 2 { "filter-chip active" } else { "filter-chip" },
                    r#type: "button",
                    onclick: move |_| filter.set(2),
                    {tid!("chats-filter-people")}
                }
                button {
                    class: if filter() == 3 { "filter-chip active" } else { "filter-chip" },
                    r#type: "button",
                    onclick: move |_| filter.set(3),
                    {tid!("chats-filter-groups")}
                }
                button {
                    class: if filter() == 4 { "filter-chip active" } else { "filter-chip" },
                    r#type: "button",
                    onclick: move |_| filter.set(4),
                    {tid!("chats-filter-channels")}
                }
            }

            if contacts.is_empty() {
                div { class: "empty",
                    div { class: "empty-glyph", "✦" }
                    h2 { {tid!("chats-empty-title")} }
                    p { {tid!("chats-empty-body")} }
                    button {
                        class: "btn btn-primary",
                        r#type: "button",
                        onclick: move |_| adding.set(true),
                        {tid!("chats-add")}
                    }
                }
            } else if notes.is_empty() && people.is_empty() && groups.is_empty() && channels.is_empty() {
                div { class: "empty",
                    div { class: "empty-glyph", "✧" }
                    p { {tid!("chats-filter-empty")} }
                }
            } else {
                // Domyślnie jak w Messengerze: jedna lista, najnowsze rozmowy
                // na górze. Nagłówki sekcji mają sens tylko po filtrze.
                if filter() == 0 {
                    ChatSection { title: String::new(), contacts: filtered, latest: latest.clone(), mls_ids: mls_ids.clone(), on_hold: move |c| { sheet_contact.set(Some(c)); confirm_delete.set(false); } }
                } else {
                    if !notes.is_empty() {
                        ChatSection { title: tid!("chats-section-notes").to_string(), contacts: notes, latest: latest.clone(), mls_ids: mls_ids.clone(), on_hold: move |c| { sheet_contact.set(Some(c)); confirm_delete.set(false); } }
                    }
                    if !channels.is_empty() {
                        ChatSection { title: tid!("chats-section-channels").to_string(), contacts: channels, latest: latest.clone(), mls_ids: mls_ids.clone(), on_hold: move |c| { sheet_contact.set(Some(c)); confirm_delete.set(false); } }
                    }
                    if !groups.is_empty() {
                        ChatSection { title: tid!("chats-section-groups").to_string(), contacts: groups, latest: latest.clone(), mls_ids: mls_ids.clone(), on_hold: move |c| { sheet_contact.set(Some(c)); confirm_delete.set(false); } }
                    }
                    if !people.is_empty() {
                        ChatSection { title: tid!("chats-section-people").to_string(), contacts: people, latest: latest.clone(), mls_ids: mls_ids.clone(), on_hold: move |c| { sheet_contact.set(Some(c)); confirm_delete.set(false); } }
                    }
                }
                div { class: "list-foot" }
            }

            if search_modal_open() {
                SearchModal { on_close: move |_| search_modal_open.set(false) }
            }

            if let Some(channel) = creating() {
                GroupCreateModal {
                    channel,
                    on_close: move |_| creating.set(None),
                    on_created: move |group_id: String| {
                        creating.set(None);
                        nav.go(crate::nav::Tab::Chats);
                        nav.open_chat(group_id);
                    },
                }
            }

            if invites_open() {
                div {
                    class: "notify-scrim",
                    onclick: move |_| invites_open.set(false),
                }
            }

            if adding() {
                AddContactModal {
                    on_close: move |_| adding.set(false),
                    on_created: move |contact_id: String| {
                        adding.set(false);
                        crate::messaging::ensure_handshake(state, &contact_id);
                        nav.go(crate::nav::Tab::Chats);
                        nav.open_chat(contact_id);
                    },
                }
            }

            // Tapping outside the expanded actions closes the FABs.
            if fab_open() || search_open() {
                div {
                    class: "fab-backdrop",
                    onclick: move |_| {
                        fab_open.set(false);
                        search_open.set(false);
                    },
                }
            }

            // Okrągłe akcje nad nawigacją: „+” rozwija grupę/kanał/kontakt,
            // lupa rozwija pole wyszukiwania w lewo od kółka.
            div { class: "chat-fabs",
                div { class: "fab-row",
                    if fab_open() {
                        button {
                            class: "fab-chip",
                            r#type: "button",
                            aria_label: tid!("groups-new"),
                            onclick: move |_| creating.set(Some(false)),
                            {icon("group-plus", 20)}
                            span { class: "fab-tip", {tid!("groups-new")} }
                        }
                        button {
                            class: "fab-chip",
                            r#type: "button",
                            aria_label: tid!("channels-new"),
                            onclick: move |_| creating.set(Some(true)),
                            {icon("channel-plus", 20)}
                            span { class: "fab-tip", {tid!("channels-new")} }
                        }
                        button {
                            class: "fab-chip",
                            r#type: "button",
                            aria_label: tid!("chats-add"),
                            onclick: move |_| adding.set(true),
                            {icon("contact-plus", 20)}
                            span { class: "fab-tip", {tid!("chats-add")} }
                        }
                    }
                    button {
                        class: "fab fab-primary",
                        r#type: "button",
                        aria_label: tid!("chats-add"),
                        onclick: move |_| fab_open.toggle(),
                        {icon("plus", 24)}
                    }
                }
                div { class: "fab-row",
                    if search_open() {
                        input {
                            id: "chats-search",
                            class: "input fab-search-input",
                            r#type: "search",
                            placeholder: tid!("search-placeholder"),
                            value: "{search_query}",
                            oninput: move |e| search_query.set(e.value()),
                            onfocusout: move |_| search_open.set(false),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Enter {
                                    // Enter = pełne wyszukiwanie (także w treści wiadomości).
                                    search_modal_open.set(true);
                                    search_open.set(false);
                                    document::eval(
                                        "const el = document.getElementById('chats-search'); if (el) el.blur();",
                                    );
                                }
                            },
                        }
                    }
                    button {
                        class: "fab",
                        r#type: "button",
                        aria_label: tid!("search-title"),
                        onclick: move |_| {
                            let opening = !search_open();
                            search_open.set(opening);
                            if opening {
                                spawn(async move {
                                    // Fokus po renderze pola - klawiatura otwiera się sama.
                                    let _ = document::eval(
                                        "setTimeout(() => { const el = document.getElementById('chats-search'); if (el) el.focus(); }, 60);",
                                    )
                                    .await;
                                });
                            }
                        },
                        {icon("search", 22)}
                    }
                }
            }

            if let Some(contact) = sheet_contact() {
                div {
                    class: "sheet-backdrop",
                    onclick: move |_| {
                        sheet_contact.set(None);
                        confirm_delete.set(false);
                    },
                }
                div { class: "chat-sheet",
                    div { class: "sheet-grabber" }
                    div { class: "sheet-title", "{contact.name}" }
                    if contact.unread > 0 {
                        button {
                            class: "sheet-row",
                            r#type: "button",
                            onclick: {
                                let id = contact.id.clone();
                                move |_| {
                                    state.write().mark_read(&id);
                                    sheet_contact.set(None);
                                }
                            },
                            "✓ " {tid!("chats-mark-read")}
                        }
                    }
                    {
                        let id = contact.id.clone();
                        let blocked = state
                            .peek()
                            .extensions()
                            .blocked
                            .contains(&contact.id);
                        rsx! {
                            button {
                                class: "sheet-row",
                                r#type: "button",
                                onclick: move |_| {
                                    let mut extensions = state.peek().extensions();
                                    if extensions.blocked.contains(&id) {
                                        extensions.blocked.retain(|blocked| blocked != &id);
                                    } else {
                                        extensions.blocked.push(id.clone());
                                    }
                                    state.write().set_extensions(&extensions);
                                },
                                if blocked {
                                    "🔓 " {tid!("contact-unblock")}
                                } else {
                                    "🚫 " {tid!("contact-block")}
                                }
                            }
                        }
                    }
                    button {
                        class: "sheet-row danger",
                        r#type: "button",
                        onclick: move |_| confirm_delete.set(true),
                        "🗑 " {tid!("contacts-delete")}
                    }
                    if confirm_delete() {
                        p { class: "sheet-confirm",
                            {tid!("contacts-delete-confirm", name: contact.name.clone())}
                        }
                        button {
                            class: "btn btn-danger",
                            r#type: "button",
                            onclick: {
                                let id = contact.id.clone();
                                move |_| {
                                    state.write().remove_contact(&id);
                                    sheet_contact.set(None);
                                    confirm_delete.set(false);
                                }
                            },
                            {tid!("common-delete")}
                        }
                    }

                }
            }
        }
    }
}

/// Tworzenie grupy albo kanału nadawczego: nazwa + wybór członków.
#[component]
fn GroupCreateModal(
    channel: bool,
    on_close: EventHandler<()>,
    on_created: EventHandler<String>,
) -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut name = use_signal(String::new);
    let mut selected = use_signal(Vec::<String>::new);

    let snapshot = state();
    let candidates: Vec<Contact> = snapshot
        .active_identity()
        .map(|identity| {
            snapshot
                .contacts_for(&identity.id)
                .into_iter()
                .filter(|c| {
                    !c.is_self && !c.is_collective() && crate::crypto::is_ready(c)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();

    let create = move |evt: FormEvent| {
        evt.prevent_default();
        let Some(identity) = state().active_identity().cloned() else {
            return;
        };
        let title = name().trim().to_string();
        if title.is_empty() {
            return;
        }
        let members = selected();
        let addresses: Vec<String> = {
            let snapshot = state();
            members
                .iter()
                .filter_map(|id| snapshot.contact(id).map(|c| c.address.clone()))
                .collect()
        };
        let id = state
            .write()
            .create_group_contact(&identity.id, &title, members, addresses, channel);
        // Wspólny klucz MLS: Welcome do wszystkich + informacja o składzie.
        crate::messaging::start_group(state, &id);
        on_created.call(id);
    };

    rsx! {
        Modal {
            title: if channel { tid!("channels-new") } else { tid!("groups-new") },
            on_close: move |_| on_close.call(()),
            form { class: "form", onsubmit: create,
                div { class: "field",
                    label { r#for: "group-name", {tid!("groups-name")} }
                    input {
                        id: "group-name",
                        class: "input",
                        r#type: "text",
                        maxlength: "60",
                        autocomplete: "off",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }
                div { class: "field",
                    span { class: "eyebrow",
                        if channel { {tid!("channels-subscribers")} } else { {tid!("groups-members")} }
                    }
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
                        r#type: "submit",
                        disabled: name().trim().is_empty(),
                        if channel { {tid!("channels-create")} } else { {tid!("groups-create")} }
                    }
                }
            }
        }
    }
}

/// Wyszukiwanie w całej lokalnej historii: kontakty po nazwie, wiadomości po
/// treści. Dotknięcie wyniku otwiera rozmowę. Bez indeksu – przy naszej skali
/// liniowe przejrzenie historii jest natychmiastowe i nie trzyma kopii danych.
#[component]
fn SearchModal(on_close: EventHandler<()>) -> Element {
    let state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let mut query = use_signal(String::new);

    let needle = query().trim().to_lowercase();
    let (contacts, hits) = {
        let snapshot = state.read();
        let identity = snapshot.active_identity_id().cloned();
        let contacts: Vec<(String, String)> = snapshot
            .contacts
            .iter()
            .filter(|c| identity.as_ref() == Some(&c.identity_id))
            .filter(|c| !c.is_self)
            .filter(|c| needle.is_empty() || c.name.to_lowercase().contains(&needle))
            .take(8)
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        let mut hits: Vec<(String, String, String, i64)> = Vec::new();
        if !needle.is_empty() {
            for message in snapshot.messages.iter().rev() {
                // Tylko historia aktywnej tożsamości - inaczej wynik otwiera
                // czat innej osoby pod bieżącą tożsamością.
                if identity.as_ref() != Some(&message.identity_id) {
                    continue;
                }
                let Some(contact) = snapshot.contact(&message.contact_id) else {
                    continue;
                };
                if identity.as_ref() != Some(&contact.identity_id) {
                    continue;
                }
                if !message.body.to_lowercase().contains(&needle) {
                    continue;
                }
                let name = contact.name.clone();
                let snippet: String = message.body.chars().take(90).collect();
                hits.push((message.contact_id.clone(), name, snippet, message.ts));
                if hits.len() >= 30 {
                    break;
                }
            }
        }
        (contacts, hits)
    };

    let no_results = !needle.is_empty() && contacts.is_empty() && hits.is_empty();

    rsx! {
        Modal { title: tid!("search-title"), on_close,
            div { class: "form",
                input {
                    class: "input",
                    r#type: "search",
                    placeholder: tid!("search-placeholder"),
                    aria_label: tid!("search-title"),
                    autofocus: true,
                    value: "{query}",
                    oninput: move |e| query.set(e.value()),
                }
                if !contacts.is_empty() {
                    h3 { class: "eyebrow", {tid!("search-contacts")} }
                    for (id, name) in contacts {
                        button {
                            key: "{id}",
                            class: "row search-hit",
                            r#type: "button",
                            onclick: {
                                let id = id.clone();
                                move |_| {
                                    nav.chat.set(Some(id.clone()));
                                    on_close.call(());
                                }
                            },
                            span { class: "row-name", "{name}" }
                        }
                    }
                }
                if !hits.is_empty() {
                    h3 { class: "eyebrow", {tid!("search-messages")} }
                    for (contact_id, name, snippet, ts) in hits {
                        button {
                            key: "{contact_id}-{ts}-{snippet}",
                            class: "row search-hit",
                            r#type: "button",
                            onclick: {
                                let contact_id = contact_id.clone();
                                move |_| {
                                    nav.chat.set(Some(contact_id.clone()));
                                    on_close.call(());
                                }
                            },
                            span { class: "row-name", "{name}" }
                            span { class: "row-preview", "{snippet}" }
                            span { class: "row-time", "{format_time(ts)}" }
                        }
                    }
                }
                if no_results {
                    p { class: "hint", {tid!("search-empty")} }
                }
            }
        }
    }
}
