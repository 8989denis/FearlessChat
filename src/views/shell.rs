use crate::model::State;
use crate::nav::{Navigation, Tab, use_navigation};
use crate::views::{
    AddContactModal, Chats, Communities, Contacts, Discover, Me, Navbar, Onboarding,
};
use dioxus::prelude::*;
use dioxus_i18n::prelude::I18n;
use dioxus_i18n::tid;
use std::sync::atomic::{AtomicU32, Ordering};

/// Korzeń aplikacji po inicjalizacji i18n. Trzyma lokalny stan, nawigację,
/// motyw i uruchamia sieć. Ekran pierwszego uruchomienia zasłania resztę,
/// dopóki nie istnieje żadna tożsamość.
#[component]
pub fn Shell() -> Element {
    let mut state = use_context_provider(|| Signal::new(crate::model::State::default()));
    let mut nav = use_context_provider(Navigation::new);
    let mut loaded = use_signal(|| false);
    let mut i18n = use_context::<I18n>();

    // Dane lokalne czytamy dopiero po zamontowaniu: serwer nie ma dostępu do
    // magazynu urządzenia, a pierwszy render klienta musi zgadzać się z SSR.
    use_effect(move || {
        if loaded() || !nav.unlocked() {
            return;
        }
        // Baza zaszyfrowana, a brak klucza w tej sesji? Najpierw ekran blokady.
        if crate::store::is_encrypted() && !crate::store::has_session() {
            nav.unlocked.set(false);
            return;
        }
        let mut restored = crate::store::load();
        // Każda tożsamość ma domyślnie rozmowę ze sobą (notatki, bez sieci).
        let identity_ids: Vec<String> =
            restored.identities.iter().map(|i| i.id.clone()).collect();
        for id in identity_ids {
            restored.ensure_self_contact(&id);
        }
        // FLAG_SECURE: aktywność Androida czyta znacznik z katalogu danych.
        crate::store::apply_secure_screen(restored.extensions().secure_screen.unwrap_or(true));

        // Język: zapisany wybór, a jeśli go nie ma — język systemowy.
        // Dopiero po hydratacji, żeby SSR i pierwszy render klienta były zgodne.
        let selected = restored
            .language
            .as_deref()
            .and_then(|code| code.parse().ok())
            .or_else(|| sys_locale::get_locale().and_then(|l| l.parse().ok()));
        if let Some(language) = selected {
            i18n.set_language(language);
        }
        // Legacy PIN (bez szyfrowania bazy): blokada na starcie.
        // Gdy baza jest zaszyfrowana PIN-em, startowy lock obsługuje LockScreen.
        if restored.extensions().app_pin.is_some() && !crate::store::is_encrypted() {
            nav.app_locked.set(true);
        }
        state.set(restored);
        loaded.set(true);
    });

    // Zapis dopiero po odczycie - inaczej pierwszy render nadpisałby zapisane
    // dane domyślnym stanem. Zapis jest opóźniony (debounce): duży stan z mediami
    // nie blokuje UI przy każdej drobnej zmianie, a ostatnia zmiana zawsze wygrywa.
    use_effect(move || {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SAVE_GEN: AtomicU64 = AtomicU64::new(0);

        let state = state;
        // Nie zapisujemy, gdy baza jest zablokowana - inaczej nadpisalibyśmy
        // zaszyfrowany plik wersją jawną.
        if !loaded() || !nav.unlocked() {
            // Unieważnij zadania w tle: po zablokowaniu bazy nie ma już klucza
            // sesji, a oczekujący zapis zapisałby stan jawnie.
            SAVE_GEN.fetch_add(1, Ordering::Relaxed);
            return;
        }
        // Zaszyfrowana baza musi być samowystarczalna (media w środku),
        // a jawna ma zostać mała: duże media trzymamy na dysku obok niej.
        let encrypted = crate::store::has_session();
        if !encrypted {
            #[allow(deprecated)] // write_silent avoids re-triggering this effect; peek() has no mut access
            crate::media::externalize(&mut state.write_silent());
        }
        let mut snapshot = crate::model::State::clone(&state.read());
        if encrypted {
            crate::media::inline_all(&mut snapshot);
        }
        let generation = SAVE_GEN.fetch_add(1, Ordering::Relaxed) + 1;
        // Numer zapisu bierzemy już teraz: nowszy zapis wygra nawet wtedy, gdy
        // to (starsze) zadanie wykona się później.
        let save_seq = crate::store::next_save_seq();
        let mut eval = document::eval(&format!(
            "setTimeout(() => dioxus.send('{generation}'), 300);"
        ));
        spawn(async move {
            if let Ok(done) = eval.recv::<String>().await
                && done == generation.to_string() && SAVE_GEN.load(Ordering::Relaxed) == generation
                // Stan mógł się zmienić w czasie oczekiwania: zablokowanie bazy
                // albo zmiana hasła oznacza, że ten snapshot jest nieaktualny.
                && nav.unlocked()
                && crate::store::has_session() == encrypted {
                    match crate::store::save(&snapshot, save_seq) {
                        // GC liczymy na żywym stanie (z referencjami do plików),
                        // nie na snapshocie z mediami w środku - inaczej kasujemy
                        // pliki, do których aplikacja nadal się odwołuje.
                        Ok(true) => crate::media::gc(&state.read()),
                        // Nowszy stan już zapisany - nie ruszamy mediów.
                        Ok(false) => {}
                        Err(error) => {
                            // Błąd zapisu nie ginie: pasek sieci pokazuje go
                            // użytkownikowi, a media zostają na dysku.
                            crate::devlog::log(format!("store: {error}"));
                            *crate::state::NET_LAST_ERROR.write() = Some(error);
                        }
                    }
                }
        });
    });

    // Głęboki link `souls://chat/<adres>` z linii poleceń otwiera modal
    // dodawania kontaktu z wypełnionym adresem.
    let pending_invite = use_signal(crate::state::take_startup_invite);
    let mut pending_invite = pending_invite;
    let mut invite_open = use_signal(|| pending_invite().is_some());

    // Telefon/przeglądarka: sprzętowy przycisk „wstecz” ma wracać w aplikacji
    // (zamknąć czat, wrócić do zakładki Czaty), a nie zabijać jej od razu.
    // WryActivity na Androidzie woła webView.goBack(), więc prowadzimy historię
    // przeglądarki zgodnie z naszą nawigacją i reagujemy na `popstate`.
    use_hook(move || {
        let mut nav = nav;
        // Przeglądarka: zapytaj raz o zgodę na powiadomienia (na komputerze
        // powiadomienia idą natywnie przez system, bez Notification API).
        if cfg!(target_arch = "wasm32") {
            let _ = document::eval(
                "if (window.Notification && Notification.permission === 'default') Notification.requestPermission();",
            );
        }
        spawn(async move {
            let mut eval = document::eval(
                r#"
                window.__soulsHist = window.__soulsHist || { depth: 0, ignore: 0 };
                window.__soulsSetDepth = window.__soulsSetDepth || ((d) => {
                    const h = window.__soulsHist;
                    if (d > h.depth) {
                        for (let i = h.depth; i < d; i++) history.pushState({ soulsDepth: i + 1 }, '');
                        h.depth = d;
                    } else if (d < h.depth) {
                        h.ignore += 1;
                        h.depth = d;
                        history.go(-1);
                    }
                });
                if (!window.__soulsBackBound) {
                    window.__soulsBackBound = true;
                    window.addEventListener('popstate', (event) => {
                        const h = window.__soulsHist;
                        const state = event.state || {};
                        h.depth = state.soulsDepth || 0;
                        if (h.ignore > 0) { h.ignore -= 1; return; }
                        dioxus.send('back');
                    });
                }
                // Powiadomienia (Android): dotknięcie powiadomienia otwiera czat.
                window.__openChat = (id) => dioxus.send('open:' + id);
                "#,
            );
            while let Ok(event) = eval.recv::<String>().await {
                if let Some(id) = event.strip_prefix("open:") {
                    nav.open_chat(id.to_string());
                } else if nav.chat.peek().is_some() {
                    nav.chat.set(None);
                } else if *nav.tab.peek() != Tab::Chats {
                    nav.tab.set(Tab::Chats);
                }
            }
        });
    });

    // Głębokość historii: otwarty czat = 2, inna zakładka = 1, główny ekran = 0.
    use_effect(move || {
        let depth = if nav.chat().is_some() {
            2
        } else if nav.tab() != Tab::Chats {
            1
        } else {
            0
        };
        let _ = document::eval(&format!(
            "window.__soulsSetDepth && window.__soulsSetDepth({depth});"
        ));
    });

    use_hook(move || crate::state::init_network(state, nav));

    // Autoplay wszystkich wideo (muted) - profil/relacje/czaty mają odtwarzać się od razu.
    use_hook(move || {
        spawn(async move {
            let _ = document::eval(
                r#"
                (function(){
                  if (window.__autoPlayAll) return;
                  window.__autoPlayAll = true;
                  const kick = () => {
                    document.querySelectorAll('video').forEach(v => {
                      try {
                        v.controls = false;
                        v.muted = true;
                        v.defaultMuted = true;
                        v.playsInline = true;
                        v.setAttribute('muted', '');
                        v.setAttribute('playsinline', '');
                        v.setAttribute('webkit-playsinline', '');
                        const p = v.play();
                        if (p && p.catch) p.catch(() => {});
                      } catch(e) {}
                    });
                  };
                  kick();
                  setTimeout(kick, 50);
                  setTimeout(kick, 200);
                  setTimeout(kick, 600);
                  setTimeout(kick, 1200);
                  document.addEventListener('visibilitychange', () => { if (!document.hidden) kick(); });
                  const obs = new MutationObserver(() => kick());
                  obs.observe(document.documentElement, { childList: true, subtree: true, attributes: true, attributeFilter: ['src'] });
                  setInterval(kick, 800);
                })();
                "#,
            ).await;
        });
    });

    // Android: własny most plikowy z MainActivity. WebView na telefonie nie
    // woła onShowFileChooser, więc klik na <input type=file> przejmujemy i
    // otwieramy picker przez window.FearlessAndroid.pickFile(). Wybrany plik
    // wraca ścieżką w katalogu aplikacji - do konsumenta po id pola
    // (czat, tapeta, relacja, QR kontaktu) przez globalny PICKED_FILE.
    use_hook(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                window.__fileSink = (path, name, mime) =>
                    dioxus.send((window.__filePurpose || 'file-input') + '' + path + '' + name + '' + mime);
                if (!window.__filePickerBound && window.FearlessAndroid) {
                    window.__filePickerBound = true;
                    document.addEventListener('click', (event) => {
                        const el = event.target;
                        if (el && el.tagName === 'INPUT' && el.type === 'file') {
                            event.preventDefault();
                            window.__filePurpose = el.id || 'file-input';
                            window.FearlessAndroid.pickFile(el.accept || '');
                        }
                    }, true);
                }
                "#,
            );
            while let Ok(picked) = eval.recv::<String>().await {
                let mut parts = picked.split('\u{1}');
                let (Some(purpose), Some(path), Some(name), Some(mime)) =
                    (parts.next(), parts.next(), parts.next(), parts.next())
                else {
                    continue;
                };
                *crate::state::PICKED_FILE.write() = Some((
                    purpose.to_string(),
                    path.to_string(),
                    name.to_string(),
                    mime.to_string(),
                ));
            }
        });
    });

    // Linux: WebKitGTK domyślnie blokuje kamerę i mikrofon. Włączamy strumień
    // mediów i zezwalamy na żądanie uprawnienia - inaczej podgląd połączeń
    // kończy się komunikatem „Could not start camera/microphone”.
    #[cfg(all(feature = "desktop", target_os = "linux"))]
    use_hook(|| {
        use dioxus::desktop::window;
        use webkit2gtk::glib::ObjectExt;
        use webkit2gtk::{
            PermissionRequestExt, SettingsExt, UserMediaPermissionRequest, WebViewExt,
        };
        use dioxus::desktop::wry::WebViewExtUnix;
        let webview = window().webview.webview();
        if let Some(settings) = webview.settings() {
            settings.set_enable_media_stream(true);
            settings.set_enable_mediasource(true);
            settings.set_enable_webrtc(true);
        }
        webview.connect_permission_request(|_, request| {
            if request.is::<UserMediaPermissionRequest>() {
                request.allow();
                return true;
            }
            false
        });
    });

    let has_identity = !state.read().identities.is_empty();
    let theme = state.read().theme;
    let accent = state.read().accent.clone();
    let reduce_motion = state.read().reduce_motion;
    let extensions = state.read().extensions();
    let high_contrast = extensions.high_contrast.unwrap_or(false);
    let large_targets = extensions.large_targets.unwrap_or(false);
    // Automatyczna blokada PIN-em po bezczynności. Timer działa w webview
    // (wspólnie dla Androida, desktopu i webu), a próg ustawia efekt niżej.
    use_hook(move || {
        let mut nav = nav;
        spawn(async move {
            let mut eval = document::eval(
                r#"
                if (!window.__lockWatch) {
                    window.__lastActivity = Date.now();
                    ['pointerdown', 'keydown', 'wheel', 'touchstart'].forEach((type) =>
                        document.addEventListener(type, () => window.__lastActivity = Date.now(), { passive: true }));
                    // Powrót z tła: gdy blokada PIN jest włączona, zablokuj od razu,
                    // żeby podgląd w przełączniku zadań nie pokazał rozmów.
                    document.addEventListener('visibilitychange', () => {
                        if (document.hidden) {
                            window.__hiddenAt = Date.now();
                        } else if (window.__hiddenAt) {
                            window.__hiddenAt = 0;
                            if ((window.__lockTimeout || 0) > 0) dioxus.send('lock');
                        }
                    });
                    // Every 4 s: maybe lock after idle time; every 2 min: a
                    // presence probe for the open conversation.
                    window.__presenceTicks = 0;
                    window.__lockWatch = setInterval(() => {
                        const timeout = window.__lockTimeout || 0;
                        if (timeout > 0 && Date.now() - window.__lastActivity > timeout * 1000) {
                            dioxus.send('lock');
                        }
                        window.__presenceTicks = (window.__presenceTicks + 1) % 30;
                        if (window.__presenceTicks === 0) dioxus.send('presence');
                    }, 4000);
                }
                "#
            );
            while let Ok(event) = eval.recv::<String>().await {
                match event.as_str() {
                    "presence" => {
                        if nav.app_locked() || !crate::state::NET_STATUS().is_ready() {
                            continue;
                        }
                        if let Some(chat_id) = nav.chat() {
                            crate::messaging::ping_presence(state, &chat_id);
                        }
                    }
                    _ => nav.app_locked.set(true),
                }
            }
        });
    });

    // Próg blokady ustawiamy tylko przy zmianie konfiguracji - zwykły ruch
    // w aplikacji (nowa wiadomość, przewinięcie) nie może zerować licznika.
    let mut last_lock_config = use_signal(|| (false, 0u64));
    use_effect(move || {
        let extensions = state.read().extensions();
        let timeout = if extensions.app_pin.is_some() {
            extensions.auto_lock_secs.unwrap_or(0)
        } else {
            0
        };
        let config = (extensions.app_pin.is_some(), timeout);
        if last_lock_config() != config {
            last_lock_config.set(config);
            let _ = document::eval(&format!(
                "window.__lockTimeout = {timeout}; window.__lastActivity = Date.now();"
            ));
        }
    });

    let compact = state.read().compact;
    let font_scale = match state.read().font_scale {
        0 => 100,
        value => value,
    };
    let mut root_style = String::new();
    if !accent.is_empty() {
        root_style.push_str(&format!("--accent: {accent}; --accent-2: {accent};"));
    }
    if font_scale != 100 {
        root_style.push_str(&format!("zoom: {};", font_scale as f64 / 100.0));
    }
    let extra_class = format!(
        "{}{}{}{}{}",
        if reduce_motion { " reduce-motion" } else { "" },
        if high_contrast { " high-contrast" } else { "" },
        if large_targets { " large-targets" } else { "" },
        if compact { " compact" } else { "" },
        match extensions.material.as_deref() {
            Some("matte") => " material-matte",
            Some("glass") => " material-glass",
            Some("frosted") => " material-frosted",
            Some("noir") => " material-noir",
            _ => "",
        }
    );

    rsx! {
        div { class: "root theme-{theme.id()}{extra_class}", style: "{root_style}",
            if !nav.unlocked() {
                AppLock {}
            } else if !has_identity {
                Onboarding {}
            } else {
                div {
                    class: if nav.is_chat_open() { "app chat-open" } else { "app" },
                    div { class: "app-main", TabContent {} }
                    if !nav.is_chat_open() {
                        Navbar {}
                    }
                }
                if invite_open() {
                    AddContactModal {
                        initial_address: pending_invite().unwrap_or_default(),
                        on_close: move |_| {
                            invite_open.set(false);
                            pending_invite.set(None);
                        },
                        on_created: move |contact_id: String| {
                            invite_open.set(false);
                            pending_invite.set(None);
                            crate::messaging::ensure_handshake(state, &contact_id);
                            nav.go(Tab::Chats);
                            nav.open_chat(contact_id);
                        },
                    }
                }
                // Relacje otwarte z dowolnego awatara (lista, czat, pasek).
                crate::components::StoryViewer {}
                if nav.app_locked() {
                    AppLock {}
                }
            }
        }
    }
}

/// Zakładka raz zamontowana zostaje w tle (ukryta), więc przełączanie jest
/// natychmiastowe - bez budowania widoku od nowa i bez utraty stanu.
#[component]
fn TabContent() -> Element {
    let nav = use_navigation();
    let current = nav.tab();
    // Preload wszystkich zakładek na starcie, żeby przełączanie było płynne.
    let visited = use_signal(|| vec![Tab::Chats, Tab::Contacts, Tab::Discover, Tab::Communities, Tab::Me]);

    let all = [
        Tab::Chats,
        Tab::Contacts,
        Tab::Discover,
        Tab::Communities,
        Tab::Me,
    ];
    rsx! {
        for tab in all {
            if visited().contains(&tab) {
                div {
                    key: "{tab:?}",
                    class: if tab == current { "tab-pane" } else { "tab-pane hidden-pane" },
                    {match tab {
                        Tab::Chats => rsx! { Chats {} },
                        Tab::Contacts => rsx! { Contacts {} },
                        Tab::Discover => rsx! { Discover {} },
                        Tab::Communities => rsx! { Communities {} },
                        Tab::Me => rsx! { Me {} },
                    }}
                }
            }
        }
    }
}


/// Maksymalna liczba błędnych wejść przed zablokowaniem PIN-u.
const PIN_MAX_FAILS: u32 = 5;
/// Nieudane próby wejścia PIN-u w tej sesji.
static PIN_FAILS: AtomicU32 = AtomicU32::new(0);

fn pin_fail_count() -> u32 {
    PIN_FAILS.load(Ordering::Relaxed)
}

fn pin_reset_failures() {
    PIN_FAILS.store(0, Ordering::Relaxed);
}

/// Zapisuje błędny PIN (pełna długość, ale nieprawidłowy).
fn record_pin_failure() {
    PIN_FAILS.fetch_add(1, Ordering::Relaxed);
}

/// Czy PIN jest już zablokowany przez za wiele błędów.
fn pin_locked_out() -> bool {
    pin_fail_count() >= PIN_MAX_FAILS
}

/// Blokada aplikacji PIN-em: kropki, klawiatura numeryczna i odblokowanie.
#[component]
fn AppLock() -> Element {
    let state = use_context::<Signal<State>>();
    let mut nav = use_navigation();
    let mut pin = use_signal(String::new);
    let mut error = use_signal(|| false);
    let mut verifying = use_signal(|| false);

    let verify_pin = move |entered: String| {
        if verifying() || pin_locked_out() {
            return;
        }
        let mut state = state;
        let mut nav = nav;
        let mut pin = pin;
        let mut error = error;
        let mut verifying = verifying;
        verifying.set(true);
        spawn(async move {
            let db_locked = crate::store::is_encrypted() && !crate::store::has_session();
            let ext = state.peek().extensions();
            let stored = ext.app_pin.clone().unwrap_or_default();
            let len = ext.app_pin_len.or_else(crate::store::load_pin_len).unwrap_or(0);
            let entered_clone = entered.clone();
            let ok = if entered_clone.len() == len && len > 0 {
                #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
                {
                    let stored2 = stored.clone();
                    let entered2 = entered_clone.clone();
                    if db_locked {
                        tokio::task::spawn_blocking(move || crate::store::unlock(&entered2)).await.unwrap_or(false)
                    } else {
                        tokio::task::spawn_blocking(move || crate::store::pin_matches(&entered2, &stored2, len)).await.unwrap_or(false)
                    }
                }
                #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
                {
                    if db_locked { crate::store::unlock(&entered_clone) } else { crate::store::pin_matches(&entered_clone, &stored, len) }
                }
            } else if len == 0 {
                // Nieznana długość: próbuj (DB-locked) albo porównaj hash (stary PIN bez długości).
                let n = entered_clone.chars().count();
                if !(4..=8).contains(&n) {
                    false
                } else {
                    #[cfg(all(not(target_arch = "wasm32"), feature = "native"))]
                    {
                        let stored2 = stored.clone();
                        let entered2 = entered_clone.clone();
                        if db_locked {
                            tokio::task::spawn_blocking(move || crate::store::unlock(&entered2)).await.unwrap_or(false)
                        } else if !stored2.is_empty() {
                            tokio::task::spawn_blocking(move || crate::store::ct_eq(&crate::store::hash_pin(&entered2), &stored2)).await.unwrap_or(false)
                        } else {
                            false
                        }
                    }
                    #[cfg(not(all(not(target_arch = "wasm32"), feature = "native")))]
                    {
                        if db_locked { crate::store::unlock(&entered_clone) }
                        else if !stored.is_empty() { crate::store::ct_eq(&crate::store::hash_pin(&entered_clone), &stored) }
                        else { false }
                    }
                }
            } else {
                false
            };

            if ok {
                if db_locked {
                    crate::store::store_pin_len(Some(entered_clone.chars().count()));
                    nav.unlocked.set(true);
                }
                pin.set(String::new());
                error.set(false);
                verifying.set(false);
                pin_reset_failures();
                nav.app_locked.set(false);
                let _ = document::eval("window.__lastActivity = Date.now();");
                return;
            }

            let unknown_len = len == 0 && crate::store::is_encrypted() && !crate::store::has_session();
            if len > 0 && entered.chars().count() == len {
                record_pin_failure();
                error.set(true);
                pin.set(String::new());
            } else if unknown_len {
                // Nie znamy długości: nie kasuj PIN-u, spróbuj dalej przy kolejnej cyfrze.
                if entered.chars().count() >= 8 {
                    record_pin_failure();
                    error.set(true);
                    pin.set(String::new());
                } else {
                    error.set(false);
                }
            } else {
                error.set(true);
            }
            verifying.set(false);
        });
    };

    let mut press = move |digit: &str| {
        if verifying() || pin_locked_out() || pin().chars().count() >= 8 {
            return;
        }
        pin.write().push_str(digit);
        error.set(false);
        let entered = pin();
        let ext = state.peek().extensions();
        let len = ext.app_pin_len.or_else(crate::store::load_pin_len);
        if let Some(len) = len {
            if entered.chars().count() == len {
                verify_pin(entered);
            }
        } else {
            // Brak znanej długości (stary PIN / stara baza): spróbuj po 4-8 cyfrach.
            let n = entered.chars().count();
            let db_locked = crate::store::is_encrypted() && !crate::store::has_session();
            let has_pin_hash = ext.app_pin.as_ref().map(|p| !p.is_empty()).unwrap_or(false);
            if (db_locked || has_pin_hash) && (4..=8).contains(&n) {
                verify_pin(entered);
            }
        }
    };

    let ask_biometrics = move || {
        let mut nav = nav;
        spawn(async move {
            let mut eval = document::eval(
                r#"
                window.__biometricResult = (ok) => dioxus.send(ok ? 'ok' : 'no');
                if (window.FearlessAndroid
                    && window.FearlessAndroid.promptDeviceCredential) {
                    window.FearlessAndroid.promptDeviceCredential();
                } else {
                    dioxus.send('no');
                }
                "#,
            );
            if eval.recv::<String>().await.unwrap_or_default() == "ok" {
                nav.app_locked.set(false);
                let _ = document::eval("window.__lastActivity = Date.now();");
            }
        });
    };
    // On Android the system prompt opens by itself - no extra tap.
    use_hook(move || {
        if cfg!(target_os = "android") {
            ask_biometrics();
        }
    });

    rsx! {
        div { class: "lock-screen app-lock",
            div { class: "lock-card pin-card",
                div { class: "lock-glyph", "🔐" }
                h1 { class: "page-title", {tid!("app-locked-title")} }
                p { class: "page-sub", {tid!("app-locked-sub")} }
                div { class: "pin-dots", aria_label: "PIN",
                    for index in 0..pin().chars().count().max(4) {
                        span {
                            key: "{index}",
                            class: if index < pin().chars().count() { "pin-dot filled" } else { "pin-dot" },
                        }
                    }
                }
                if error() {
                    p { class: "error", {tid!("app-pin-wrong")} }
                }
                div { class: "pin-pad",
                    for digit in ["1", "2", "3", "4", "5", "6", "7", "8", "9"] {
                        button {
                            key: "{digit}",
                            class: "pin-key",
                            r#type: "button",
                            onclick: move |_| press(digit),
                            "{digit}"
                        }
                    }
                    button {
                        class: "pin-key ghost",
                        r#type: "button",
                        aria_label: "Unlock",
                        onclick: move |_| {
                            let entered = pin();
                            if !entered.is_empty() { verify_pin(entered); }
                        },
                        "✓"
                    }
                    button {
                        class: "pin-key",
                        r#type: "button",
                        onclick: move |_| press("0"),
                        "0"
                    }
                    button {
                        class: "pin-key ghost",
                        r#type: "button",
                        aria_label: "Backspace",
                        onclick: move |_| {
                            pin.write().pop();
                            error.set(false);
                        },
                        "⌫"
                    }
                }

                // Fingerprint / face / device PIN - the bridge exists on Android.
                if cfg!(target_os = "android") {
                    button {
                        class: "btn btn-soft pin-bio",
                        r#type: "button",
                        onclick: move |_| ask_biometrics(),
                        "🔒 " {tid!("app-unlock-biometric")}
                    }
                }
            }
        }
    }
}
