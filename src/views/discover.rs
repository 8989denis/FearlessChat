use crate::components::{Avatar, Modal, icon};
use crate::model::{Service, State};
use crate::nav::use_navigation;
use dioxus::prelude::*;
use dioxus_i18n::tid;

struct DemoProfile {
    id: &'static str,
    name: &'static str,
    age: u8,
    city: &'static str,
    bio: &'static str,
    tags: &'static [&'static str],
    seed: u64,
}

/// Profile wyłącznie demonstracyjne — podgląd modułu Iskra. Nie pochodzą
/// z żadnego serwera ani od prawdziwych użytkowników.
const DEMO: &[DemoProfile] = &[
    DemoProfile {
        id: "demo-ola",
        name: "Ola",
        age: 27,
        city: "Warszawa",
        bio: "Kawa, książki i długie spacery. Szukam kogoś, z kim można milczeć wygodnie.",
        tags: &["kawa", "książki", "spacery"],
        seed: 11,
    },
    DemoProfile {
        id: "demo-kasia",
        name: "Kasia",
        age: 30,
        city: "Kraków",
        bio: "Projektuję wnętrza, wspinam się w każdy wolny weekend. Mam kota o imieniu Bit.",
        tags: &["design", "wspinaczka", "koty"],
        seed: 23,
    },
    DemoProfile {
        id: "demo-marek",
        name: "Marek",
        age: 29,
        city: "Gdańsk",
        bio: "Morze mnie uspokaja. Gotuję dla znajomych i lubię długie rozmowy o niczym.",
        tags: &["morze", "gotowanie", "rower"],
        seed: 37,
    },
    DemoProfile {
        id: "demo-zuzia",
        name: "Zuzia",
        age: 25,
        city: "Wrocław",
        bio: "Fotografia analogowa, koncerty i targi śniadaniowe. Szukam kogoś ciekawego świata.",
        tags: &["foto", "muzyka", "podróże"],
        seed: 52,
    },
];

/// Zakładka Odkrywaj: hub usług albo wnętrze włączonej usługi.
#[component]
pub fn Discover() -> Element {
    let nav = use_navigation();
    match nav.active_service() {
        Some(service) => rsx! { ServiceView { service } },
        None => rsx! { ServiceHub {} },
    }
}

#[component]
fn ServiceHub() -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let enabled = state().enabled_services.clone();

    rsx! {
        div { class: "page",
            header { class: "page-head",
                div {
                    h1 { class: "page-title", {tid!("discover-title")} }
                    p { class: "page-sub", {tid!("discover-hub-lead")} }
                }
            }

            div { class: "service-grid",
                for service in Service::ALL.iter().copied() {
                    {
                        let is_on = enabled.contains(&service);
                        rsx! {
                            article { key: "{service.id()}", class: "service-card",
                                span { class: "service-glyph", {icon(service.icon_name(), 22)} }
                                div { class: "service-body",
                                    h2 { {tid!(service.name_key())} }
                                    p { {tid!(service.desc_key())} }
                                    div { class: "service-actions",
                                        if service.ready() {
                                            span { class: "tag tag-ok", {tid!("service-ready")} }
                                        } else {
                                            span { class: "tag", {tid!("service-soon")} }
                                        }
                                        div { class: "actions",
                                            if is_on {
                                                button {
                                                    class: "btn btn-ghost btn-sm",
                                                    r#type: "button",
                                                    onclick: move |_| {
                                                        state.write().enabled_services.retain(|s| *s != service);
                                                    },
                                                    {tid!("service-disable")}
                                                }
                                            }
                                            button {
                                                class: "btn btn-soft btn-sm",
                                                r#type: "button",
                                                onclick: move |_| {
                                                    if !state().enabled_services.contains(&service) {
                                                        state.write().enabled_services.push(service);
                                                    }
                                                    nav.open_service(service);
                                                },
                                                if is_on { {tid!("service-open")} } else { {tid!("service-enable")} }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ServiceView(service: Service) -> Element {
    let mut state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let tab = nav.service_tab();
    let label = service.tabs().get(tab).map(|(_, label)| *label).unwrap_or("");

    rsx! {
        div { class: "page",
            header { class: "page-head",
                div { class: "service-head",
                    span { class: "service-glyph small", {icon(service.icon_name(), 18)} }
                    div {
                        h1 { class: "page-title", {tid!(service.name_key())} }
                        p { class: "page-sub", {tid!(label)} }
                    }
                }
                div { class: "actions",
                    if state().enabled_services.contains(&service) {
                        button {
                            class: "btn btn-danger btn-sm",
                            r#type: "button",
                            onclick: move |_| {
                                state.write().enabled_services.retain(|s| *s != service);
                                nav.close_service();
                            },
                            {tid!("service-disable")}
                        }
                    }
                    button {
                        class: "btn btn-ghost btn-sm",
                        r#type: "button",
                        onclick: move |_| nav.close_service(),
                        {tid!("service-back")}
                    }
                }
            }

            match (service, tab) {
                (Service::Dating, 0) => rsx! { DatingDeck {} },
                (Service::Dating, 1) => rsx! { DatingLiked {} },
                (Service::Dating, 2) => rsx! { DatingPeople {} },
                (Service::Social, 0) => rsx! { SocialFeed {} },
                (Service::Blog, 0) => rsx! { BlogPosts {} },
                (Service::News, 0) => rsx! { NewsFeed {} },
                (Service::Auctions, 0) => rsx! { Planned { service: Service::Auctions } },
                (Service::InPost, 0) => rsx! { Planned { service: Service::InPost } },
                _ => rsx! { ServiceAbout { service } },
            }
        }
    }
}

#[component]
fn DatingDeck() -> Element {
    let state = use_context::<Signal<State>>();
    let blocked = state().blocked_demo.clone();
    let profiles: Vec<&'static DemoProfile> = DEMO
        .iter()
        .filter(|profile| !blocked.iter().any(|id| id == profile.id))
        .collect();

    let index = use_signal(|| 0usize);
    let last_liked = use_signal(|| false);
    let drag = use_signal(|| (0.0f64, 0.0f64));
    let dragging = use_signal(|| false);
    let start = use_signal(|| (0.0f64, 0.0f64));

    let current = profiles.get(index()).copied();

    // Sygnały są `Copy`, więc kopiujemy je do wnętrza domknięć: dzięki temu
    // są one `Fn` (nie `FnMut`) i można ich użyć w kilku miejscach RSX.
    let like = move |profile_id: &'static str| {
        let mut state = state;
        let mut index = index;
        let mut last_liked = last_liked;
        let mut drag = drag;
        let mut st = state.write();
        if !st.liked_demo.iter().any(|id| id == profile_id) {
            st.liked_demo.push(profile_id.to_string());
        }
        drop(st);
        last_liked.set(true);
        drag.set((0.0, 0.0));
        index.set(index() + 1);
    };
    let pass = move || {
        let mut index = index;
        let mut last_liked = last_liked;
        let mut drag = drag;
        last_liked.set(false);
        drag.set((0.0, 0.0));
        index.set(index() + 1);
    };
    let block = move |profile_id: &'static str| {
        let mut state = state;
        let mut drag = drag;
        let mut st = state.write();
        if !st.blocked_demo.iter().any(|id| id == profile_id) {
            st.blocked_demo.push(profile_id.to_string());
        }
        drop(st);
        drag.set((0.0, 0.0));
        // Lista jest filtrowana po `blocked_demo`, więc bieżący profil znika
        // sam - przesunięcie indeksu pominęłoby następny.
    };

    let (dx, dy) = drag();
    let rotation = (dx / 22.0).clamp(-14.0, 14.0);
    let transition = if dragging() {
        "none"
    } else {
        "transform 190ms cubic-bezier(.2,.8,.2,1)"
    };
    let card_style =
        format!("transform: translate({dx}px, {dy}px) rotate({rotation}deg); transition: {transition};");
    let like_opacity = (dx / 90.0).clamp(0.0, 1.0);
    let nope_opacity = (-dx / 90.0).clamp(0.0, 1.0);

    let Some(profile) = current else {
        return rsx! {
            div { class: "empty",
                div { class: "empty-glyph", "♥" }
                h2 { {tid!("discover-end-title")} }
                p { {tid!("discover-end-body")} }
                if last_liked() {
                    p { class: "liked-note", {tid!("discover-liked-note")} }
                }
                button {
                    class: "btn btn-primary",
                    r#type: "button",
                    onclick: move |_| {
                        let mut index = index;
                        let mut last_liked = last_liked;
                        index.set(0);
                        last_liked.set(false);
                    },
                    {tid!("discover-again")}
                }
            }
        };
    };
    let pid = profile.id;

    rsx! {
        div { class: "deck",
            div { class: "swipe-wrap",
                div {
                    class: "deck-card swipe-card",
                    style: "{card_style}",
                    onpointerdown: move |e: PointerEvent| {
                        let mut start = start;
                        let mut dragging = dragging;
                        let c = e.client_coordinates();
                        start.set((c.x, c.y));
                        dragging.set(true);
                    },
                    onpointermove: move |e: PointerEvent| {
                        if !dragging() {
                            return;
                        }
                        let mut drag = drag;
                        let c = e.client_coordinates();
                        let (sx, sy) = start();
                        drag.set((c.x - sx, (c.y - sy) * 0.35));
                    },
                    onpointerup: move |_| {
                        let mut drag = drag;
                        let mut dragging = dragging;
                        let dx = drag().0;
                        dragging.set(false);
                        if dx > 90.0 {
                            like(pid);
                        } else if dx < -90.0 {
                            pass();
                        } else {
                            drag.set((0.0, 0.0));
                        }
                    },
                    onpointercancel: move |_| {
                        let mut drag = drag;
                        let mut dragging = dragging;
                        dragging.set(false);
                        drag.set((0.0, 0.0));
                    },
                    // Zwolnienie poza kartą nie dostarcza pointerup (brak
                    // przechwycenia wskaźnika) - resetujemy stan na wyjściu.
                    onpointerleave: move |_| {
                        let mut drag = drag;
                        let mut dragging = dragging;
                        dragging.set(false);
                        drag.set((0.0, 0.0));
                    },

                    div { class: "swipe-stamp like", style: "opacity: {like_opacity};", "♥" }
                    div { class: "swipe-stamp nope", style: "opacity: {nope_opacity};", "✕" }

                    div { class: "deck-cover av-{profile.seed % 6}",
                        Avatar { name: profile.name.to_string(), seed: profile.seed, size: "xl".to_string() }
                    }
                    div { class: "deck-body",
                        div { class: "deck-name",
                            "{profile.name}, {profile.age}"
                            span { class: "deck-city", "{profile.city}" }
                        }
                        p { class: "deck-bio", "{profile.bio}" }
                        div { class: "tags",
                            for tag in profile.tags {
                                span { key: "{tag}", class: "tag", "#{tag}" }
                            }
                        }
                    }
                }
            }
            div { class: "deck-actions",
                button {
                    class: "btn btn-ghost btn-round block-btn",
                    r#type: "button",
                    title: tid!("discover-block"),
                    onclick: move |_| block(pid),
                    "🚫"
                }
                button {
                    class: "btn btn-ghost btn-round",
                    r#type: "button",
                    onclick: move |_| pass(),
                    {tid!("discover-pass")}
                }
                button {
                    class: "btn btn-primary btn-round",
                    r#type: "button",
                    onclick: move |_| like(pid),
                    {tid!("discover-like")}
                }
            }
            p { class: "deck-progress",
                {tid!("discover-progress", current: (index() + 1).to_string(), total: profiles.len().to_string())}
            }
            p { class: "hint center", {tid!("discover-swipe-hint")} }
        }
    }
}

#[component]
fn DatingPeople() -> Element {
    rsx! {
        div { class: "stack",
            article { class: "info-card",
                span { class: "info-icon", "◉" }
                div {
                    h2 { {tid!("people-meet-title")} }
                    p { {tid!("people-meet-body")} }
                    span { class: "tag", "P2P • MLS • WebRTC" }
                }
            }
            article { class: "info-card",
                span { class: "info-icon", "⛨" }
                div {
                    h2 { {tid!("people-block-title")} }
                    p { {tid!("people-block-body")} }
                    span { class: "tag", {tid!("people-block-tag")} }
                }
            }
            p { class: "hint center", {tid!("people-note")} }
        }
    }
}

#[component]
fn DatingLiked() -> Element {
    let state = use_context::<Signal<State>>();
    let liked = state().liked_demo.clone();
    let profiles: Vec<&DemoProfile> = DEMO.iter().filter(|p| liked.iter().any(|id| id == p.id)).collect();

    if profiles.is_empty() {
        return rsx! {
            div { class: "empty",
                div { class: "empty-glyph", "✧" }
                p { {tid!("discover-liked-empty")} }
            }
        };
    }
    rsx! {
        div { class: "stack",
            for profile in profiles {
                div { key: "{profile.id}", class: "row",
                    Avatar { name: profile.name.to_string(), seed: profile.seed, size: "md".to_string() }
                    div { class: "row-main",
                        div { class: "row-top", span { class: "row-name", "{profile.name}, {profile.age}" } }
                        div { class: "row-sub", "{profile.city}" }
                    }
                }
            }
            p { class: "hint center", {tid!("discover-liked-note")} }
        }
    }
}

#[component]
fn SocialFeed() -> Element {
    rsx! {
        div { class: "stack",
            article { class: "info-card",
                span { class: "info-icon", "◈" }
                div {
                    h2 { {tid!("communities-nostr-title")} }
                    p { {tid!("communities-nostr-body")} }
                    span { class: "tag", "Nostr • NIP-01 / kind 0" }
                }
            }
            article { class: "info-card",
                span { class: "info-icon", "◉" }
                div {
                    h2 { {tid!("communities-groups-title")} }
                    p { {tid!("communities-groups-body")} }
                    span { class: "tag", "MLS / NIP-28 / NIP-29" }
                }
            }
            p { class: "hint center", {tid!("communities-note")} }
        }
    }
}

struct DemoPost {
    title: &'static str,
    date: &'static str,
    tag: &'static str,
    body: &'static str,
}

/// Wpisy tylko demonstracyjne - treści lokalne, nie z żadnego serwera.
const DEMO_POSTS: &[DemoPost] = &[
    DemoPost {
        title: "Jak działa prywatna rozmowa w FearlessChat",
        date: "2026-12-18",
        tag: "bezpieczeństwo",
        body: "Każda rozmowa 1:1 to osobna grupa MLS: klucze powstają na urządzeniach, a mixnet Nym przenosi tylko zaszyfrowane koperty. Nikt po drodze nie widzi treści ani kto z kim pisze.\n\nPraktyczne rady:\n- wymieniaj adres przez QR albo souls://\n- nie wklejaj adresu publicznie\n- sprawdź plakietkę E2EE w nagłówku czatu",
    },
    DemoPost {
        title: "Portfel i karty: co już jest, a co dopiero będzie",
        date: "2026-12-12",
        tag: "produkt",
        body: "Możesz dodać własne karty (numer + ważność) i nadać im etykiety. Nic nie jest wysyłane do żadnej bramki płatniczej - to lokalna organizacja dokumentów.\n\nPłatności Lightning (NWC/LNURL) wymagają integracji i decyzji prawnych, dlatego na razie nie ma salda ani przycisku „wyślij”.",
    },
    DemoPost {
        title: "Historie, które znikają",
        date: "2026-12-05",
        tag: "funkcje",
        body: "W Czatach możesz dodać historię z czasem życia od 15 minut do 7 dni. Po upływie czasu historia znika automatycznie przy następnym otwarciu listy.",
    },
    DemoPost {
        title: "Prywatność domyślnie, nie w opcjach",
        date: "2026-11-28",
        tag: "filozofia",
        body: "Nie zbieramy kont, numerów telefonu ani metadanych rozmów. Baza to jeden plik na Twoim urządzeniu - możesz go skopiować lub usunąć w każdej chwili.\n\nW ustawieniach prywatności możesz zablokować GIF-y od obcych i ograniczyć animacje.",
    },
];

#[component]
fn BlogPosts() -> Element {
    let mut open = use_signal(|| Option::<usize>::None);
    let post = open().and_then(|index| DEMO_POSTS.get(index));
    rsx! {
        div { class: "stack",
            p { class: "hint", {tid!("service-demo-note")} }
            for (index, item) in DEMO_POSTS.iter().enumerate() {
                article { key: "{index}", class: "info-card blog-card",
                    span { class: "info-icon", "✍" }
                    div {
                        div { class: "blog-meta",
                            span { class: "tag", "#{item.tag}" }
                            span { class: "hint", "{item.date}" }
                        }
                        h2 { "{item.title}" }
                        p { class: "blog-excerpt",
                            { item.body.split('\n').next().unwrap_or("").chars().take(140).collect::<String>() }
                        }
                        button {
                            class: "btn btn-soft btn-sm",
                            r#type: "button",
                            onclick: move |_| open.set(Some(index)),
                            {tid!("blog-read-more")}
                        }
                    }
                }
            }
        }

        if let Some(item) = post {
            Modal {
                title: item.title.to_string(),
                on_close: move |_| open.set(None),
                div { class: "blog-full",
                    div { class: "blog-meta",
                        span { class: "tag", "#{item.tag}" }
                        span { class: "hint", "{item.date}" }
                    }
                    for line in item.body.split('\n') {
                        if line.trim().is_empty() {
                            div { class: "md-gap" }
                        } else if let Some(rest) = line.strip_prefix("- ") {
                            div { class: "md-li",
                                span { class: "md-bullet", "•" }
                                span { "{rest}" }
                            }
                        } else {
                            p { class: "md-p", "{line}" }
                        }
                    }
                }
            }
        }
    }
}

struct DemoNews {
    title: &'static str,
    source: &'static str,
    time: &'static str,
    summary: &'static str,
    tag: &'static str,
}

/// Nagłówki tylko demonstracyjne - podgląd układu, nie prawdziwe wiadomości.
const DEMO_NEWS: &[DemoNews] = &[
    DemoNews {
        title: "Nowa wersja FearlessChat: historie i portfel",
        source: "FearlessChat",
        time: "2 godz.",
        summary: "Historie z wyborem czasu życia, karty w portfelu i sekcja Wszystko w ustawieniach.",
        tag: "aplikacja",
    },
    DemoNews {
        title: "Mixnet Nym: więcej węzłów w Europie Środkowej",
        source: "Sieć",
        time: "5 godz.",
        summary: "Więcej węzłów to krótsza droga pakietów i lepsza niezawodność wysyłki.",
        tag: "sieć",
    },
    DemoNews {
        title: "MLS 1.0 - standard szyfrowania grup przyjęty szeroko",
        source: "Krypto",
        time: "wczoraj",
        summary: "Protokół używany w FearlessChat do rozmów 1:1 i przyszłych grup.",
        tag: "bezpieczeństwo",
    },
    DemoNews {
        title: "Jak rozpoznać fałszywe zaproszenie?",
        source: "Poradnik",
        time: "2 dni",
        summary: "Sprawdzaj kod QR i adres osoby, z którą rozmawiasz. Nie klikaj linków souls:// z nieznanych źródeł.",
        tag: "bezpieczeństwo",
    },
];

#[component]
fn NewsFeed() -> Element {
    rsx! {
        div { class: "stack",
            p { class: "hint", {tid!("service-demo-note")} }
            for (index, item) in DEMO_NEWS.iter().enumerate() {
                article { key: "{index}", class: "info-card news-card",
                    span { class: "info-icon", "📰" }
                    div {
                        div { class: "blog-meta",
                            span { class: "tag", "#{item.tag}" }
                            span { class: "hint", "{item.source} · {item.time}" }
                        }
                        h2 { "{item.title}" }
                        p { "{item.summary}" }
                    }
                }
            }
        }
    }
}

#[component]
fn Planned(service: Service) -> Element {
    rsx! {
        div { class: "empty",
            div { class: "empty-glyph", {icon(service.icon_name(), 22)} }
            h2 { {tid!("service-planned-title")} }
            p { {tid!("service-planned-body")} }
            span { class: "tag", {tid!("service-soon")} }
        }
    }
}

#[component]
fn ServiceAbout(service: Service) -> Element {
    rsx! {
        div { class: "card",
            h2 { class: "section-title", {tid!("service-about-title")} }
            p { class: "muted", {tid!(service.desc_key())} }
            p { class: "hint", {tid!("service-about-body")} }
        }
    }
}
