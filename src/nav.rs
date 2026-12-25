//! Lekka nawigacja wewnątrz aplikacji: 5 głównych zakładek, otwarty czat
//! i opcjonalnie aktywna usługa z huba Odkrywaj (wtedy dolny pasek pokazuje
//! jej własne ikony, a Odkrywaj wraca do huba).

use crate::model::Service;
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Chats,
    Contacts,
    Discover,
    Communities,
    Me,
}

#[derive(Clone, Copy)]
pub struct Navigation {
    pub tab: Signal<Tab>,
    pub chat: Signal<Option<String>>,
    pub active_service: Signal<Option<Service>>,
    pub service_tab: Signal<usize>,
    /// Baza odblokowana hasłem (ekran blokady przy starcie).
    pub unlocked: Signal<bool>,
    /// Blokada aplikacji PIN-em (niezależna od szyfrowania bazy).
    pub app_locked: Signal<bool>,
}

impl Navigation {
    pub fn new() -> Self {
        Self {
            tab: Signal::new(Tab::Chats),
            chat: Signal::new(None),
            active_service: Signal::new(None),
            service_tab: Signal::new(0),
            unlocked: Signal::new(true),
            app_locked: Signal::new(false),
        }
    }

    pub fn open_chat(&mut self, contact_id: String) {
        crate::devlog::log(format!("ui: open_chat id={contact_id}"));
        self.tab.set(Tab::Chats);
        self.chat.set(Some(contact_id));
    }

    pub fn go(&mut self, tab: Tab) {
        crate::devlog::log(format!("ui: tab -> {tab:?}"));
        self.chat.set(None);
        if tab != Tab::Discover {
            self.active_service.set(None);
            self.service_tab.set(0);
        }
        self.tab.set(tab);
    }

    pub fn open_service(&mut self, service: Service) {
        crate::devlog::log(format!("ui: open_service id={}", service.id()));
        self.chat.set(None);
        self.tab.set(Tab::Discover);
        self.service_tab.set(0);
        self.active_service.set(Some(service));
    }

    pub fn close_service(&mut self) {
        crate::devlog::log("ui: close_service".to_string());
        self.service_tab.set(0);
        self.active_service.set(None);
        self.tab.set(Tab::Discover);
        self.chat.set(None);
    }

    pub fn tab(&self) -> Tab {
        (self.tab)()
    }

    pub fn chat(&self) -> Option<String> {
        (self.chat)()
    }

    pub fn active_service(&self) -> Option<Service> {
        (self.active_service)()
    }

    pub fn service_tab(&self) -> usize {
        (self.service_tab)()
    }

    pub fn is_chat_open(&self) -> bool {
        self.tab() == Tab::Chats && self.chat().is_some()
    }

    pub fn unlocked(&self) -> bool {
        (self.unlocked)()
    }

    pub fn app_locked(&self) -> bool {
        (self.app_locked)()
    }
}

pub fn use_navigation() -> Navigation {
    use_context::<Navigation>()
}
