//! Protokół rozmowy nad transportem: handshake MLS i dostarczanie wiadomości.
//!
//! Handshake (obie strony muszą być online, bo mixnet nie przechowuje wiadomości):
//! 1. A dodaje kontakt i wysyła `hello` ze swoim KeyPackage.
//! 2. B zapisuje go, odpowiada `hello` i (jeśli ma mniejszy klucz) tworzy grupę
//!    oraz wysyła `welcome`.
//! 3. A dołącza do grupy; od tej chwili wiadomości idą jako `mls`.
//! 4. Wiadomości napisane przed ustanowieniem grupy czekają jako `Pending`
//!    i są szyfrowane po dołączeniu.

// W trybie web cała ścieżka sieciowa jest wyłączona - to nie martwy kod.
#![cfg_attr(not(feature = "native"), allow(dead_code))]

use crate::crypto;
use crate::model::{Attachment, Contact, Delivery, State};
use crate::nav::{Navigation, Tab};
use crate::network::{Kind, NetCommand};
use crate::state::{NET_LAST_ERROR, send_mixnet_command};
use dioxus::prelude::*;

/// Znacznik ładunku MLS: zwykły tekst albo plik.
pub const PAYLOAD_TEXT: u8 = 0;
pub const PAYLOAD_FILE: u8 = 1;

#[derive(Clone, Debug, PartialEq)]
pub enum ChatPayload {
    Text(String),
    File(Attachment),
}

impl ChatPayload {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            ChatPayload::Text(text) => {
                let mut out = vec![PAYLOAD_TEXT];
                out.extend_from_slice(text.as_bytes());
                out
            }
            ChatPayload::File(attachment) => {
                let mut out = vec![PAYLOAD_FILE];
                out.extend_from_slice(&postcard::to_allocvec(attachment).unwrap_or_default());
                out
            }
        }
    }

    pub fn decode(bytes: &[u8]) -> Option<ChatPayload> {
        let (tag, rest) = bytes.split_first()?;
        match *tag {
            PAYLOAD_TEXT => Some(ChatPayload::Text(
                String::from_utf8_lossy(rest).to_string(),
            )),
            PAYLOAD_FILE => postcard::from_bytes(rest).ok().map(ChatPayload::File),
            _ => None,
        }
    }
}

/// Ukryty znacznik treści: rozmowa grupowa / kanał nadawczy.
/// Format: `\u{1}grp\u{1}<klucz>\u{1}<nazwa>\u{1}<treść>`.
/// Ukryty znacznik treści: rozmowa grupowa / kanał nadawczy.
/// Wersja 2 niesie adresy członków, żeby każdy członek mógł pisać do całej grupy.
/// Format: `\u{1}gr2\u{1}<klucz>\u{1}<nazwa>\u{1}<adresy>\u{1}<treść>`.
pub const GROUP_PREFIX: &str = "\u{1}gr2\u{1}";
pub const CHANNEL_PREFIX: &str = "\u{1}ch2\u{1}";
/// Stara wersja (bez adresów) - tylko odczyt.
const GROUP_PREFIX_V1: &str = "\u{1}grp\u{1}";
const CHANNEL_PREFIX_V1: &str = "\u{1}chn\u{1}";

#[derive(Clone, Debug, PartialEq)]
pub struct GroupText {
    pub channel: bool,
    pub key: String,
    pub name: String,
    pub addresses: Vec<String>,
    pub body: String,
}

pub fn encode_group_text(
    channel: bool,
    key: &str,
    name: &str,
    addresses: &[String],
    body: &str,
) -> String {
    let prefix = if channel { CHANNEL_PREFIX } else { GROUP_PREFIX };
    format!("{prefix}{key}\u{1}{name}\u{1}{}\u{1}{body}", addresses.join(";"))
}

pub fn decode_group_text(text: &str) -> Option<GroupText> {
    let (channel, rest, v2) = if let Some(rest) = text.strip_prefix(GROUP_PREFIX) {
        (false, rest, true)
    } else if let Some(rest) = text.strip_prefix(CHANNEL_PREFIX) {
        (true, rest, true)
    } else if let Some(rest) = text.strip_prefix(GROUP_PREFIX_V1) {
        (false, rest, false)
    } else {
        let rest = text.strip_prefix(CHANNEL_PREFIX_V1)?;
        (true, rest, false)
    };
    if v2 {
        let mut parts = rest.splitn(4, '\u{1}');
        let key = parts.next()?.to_string();
        let name = parts.next()?.to_string();
        let addresses = parts
            .next()
            .unwrap_or_default()
            .split(';')
            .filter(|a| !a.is_empty())
            .map(str::to_string)
            .collect();
        let body = parts.next().unwrap_or_default().to_string();
        Some(GroupText { channel, key, name, addresses, body })
    } else {
        let mut parts = rest.splitn(3, '\u{1}');
        Some(GroupText {
            channel,
            key: parts.next()?.to_string(),
            name: parts.next()?.to_string(),
            addresses: Vec::new(),
            body: parts.next().unwrap_or_default().to_string(),
        })
    }
}

/// Czy kontakt to rozmowa ze sobą? (notatki albo własny adres Nym)
pub fn is_self_contact(state: &State, contact: &Contact) -> bool {
    contact.is_self
        // Notatnik: brak adresu i to nie grupa/kanał (stare bazy bez flagi).
        || (contact.address.is_empty() && !contact.is_group && !contact.is_channel)
        || (!contact.address.is_empty()
            && state.mixnet_address.as_deref() == Some(contact.address.as_str()))
}

fn active_identity(state: &State) -> Option<String> {
    state.active_identity_id().cloned()
}

fn my_key(state: &State, identity_id: &str) -> Vec<u8> {
    state
        .identities
        .iter()
        .find(|i| i.id == identity_id)
        .map(|i| i.mls_key.clone())
        .unwrap_or_default()
}

fn my_name(state: &State) -> String {
    state
        .active_identity()
        .map(|i| i.name.clone())
        .unwrap_or_default()
}

/// Czy adres w ogóle wygląda na adres Nym? Filtr oczywistych śmieci,
/// żeby użytkownik nie widział srogiego błędu parsera sieci.
/// Czy to adres Nym, na który da się wysłać wiadomość?
///
/// Adres w tej wersji SDK ma postać `identity.encryption@gateway` – pytamy
/// o to samo `Recipient`, które potem wysyła wiadomość (a nie własny prefiks).
/// Na web (bez mixnetu) zostaje łagodny test kształtu.
fn valid_address(address: &str) -> bool {
    let a = address.trim();
    if a.is_empty() || a.chars().any(char::is_whitespace) {
        return false;
    }
    #[cfg(feature = "native")]
    {
        a.parse::<nym_sdk::mixnet::Recipient>().is_ok()
    }
    #[cfg(not(feature = "native"))]
    {
        a.len() >= 40 && a.contains('.') && a.contains('@')
    }
}

fn contact_target(state: &State, contact_id: &str) -> Option<String> {
    state
        .contacts
        .iter()
        .find(|c| c.id == contact_id)
        .map(|c| c.address.clone())
}

fn send(kind: Kind, to: &str, payload: &[u8], from_name: &str) -> bool {
    send_mixnet_command(NetCommand::Send {
        message_id: None,
        to: to.to_string(),
        kind,
        payload: payload.to_vec(),
        from_name: from_name.to_string(),
    })
}

/// Wysyła sygnał obecności do kontaktu (`pong` = odpowiedź na jego ping).
fn send_ping(state: &Signal<State>, contact_id: &str, pong: bool) {
    let (address, name) = {
        let snapshot = state();
        (
            contact_target(&snapshot, contact_id).unwrap_or_default(),
            my_name(&snapshot),
        )
    };
    if !valid_address(&address) {
        return;
    }
    let payload: &[u8] = if pong { b"pong" } else { b"ping" };
    send(Kind::Ping, &address, payload, &name);
}

/// Wysyła nasz KeyPackage (`hello`). Zwraca `false`, gdy sieć nie działa.
pub fn send_hello(state: &mut Signal<State>, identity_id: &str, contact_id: &str) -> bool {
    let key_package = {
        let mut guard = state.write();
        match crypto::key_package(&mut guard, identity_id) {
            Ok(kp) => kp,
            Err(_) => return false,
        }
    };
    let (address, name) = {
        let snapshot = state();
        (
            contact_target(&snapshot, contact_id).unwrap_or_default(),
            my_name(&snapshot),
        )
    };
    if !valid_address(&address) {
        return false;
    }
    let sent = send(Kind::Hello, &address, &key_package, &name);
    if sent
        && let Some(contact) = state
            .write()
            .contacts
            .iter_mut()
            .find(|c| c.id == contact_id)
        {
            contact.mls_hello_sent = true;
        }
    sent
}

/// Jeśli mam już KeyPackage rozmówcy i to ja jestem inicjatorem, tworzę grupę
/// i wysyłam Welcome.
pub fn maybe_create_group(state: &mut Signal<State>, identity_id: &str, contact_id: &str) {
    let (ready, peer_key) = {
        let snapshot = state();
        match snapshot.contact(contact_id) {
            Some(c) => (crypto::is_ready(c), c.mls_peer_key.clone()),
            None => return,
        }
    };
    if ready {
        return;
    }
    let my = my_key(&state(), identity_id);
    if !crypto::is_initiator(&my, &peer_key) {
        return;
    }

    let welcome = {
        let mut guard = state.write();
        match crypto::create_group(&mut guard, identity_id, contact_id) {
            Ok(welcome) => welcome,
            Err(_) => return,
        }
    };
    let (address, name) = {
        let snapshot = state();
        (
            contact_target(&snapshot, contact_id).unwrap_or_default(),
            my_name(&snapshot),
        )
    };
    send(Kind::Welcome, &address, &welcome, &name);
    if let Some(contact) = state
        .write()
        .contacts
        .iter_mut()
        .find(|c| c.id == contact_id)
    {
        contact.mls_welcome = welcome;
    }
    flush_pending(state, contact_id);
}

/// Szyfruje i wysyła wszystkie oczekujące wiadomości kontaktu (jeśli grupa gotowa).
pub fn flush_pending(state: &mut Signal<State>, contact_id: &str) {
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    // Grupa/kanał: rozsyłamy treść do każdego członka jego własnym szyfrowanym kanałem.
    let group = {
        let snapshot = state();
        snapshot.contact(contact_id).map(|c| {
            (
                c.is_group || c.is_channel,
                c.is_channel,
                c.members.clone(),
                c.group_key.clone(),
                c.name.clone(),
                c.mls_group_id.clone(),
                c.member_addresses.clone(),
                c.owner.clone(),
            )
        })
    };
    if let Some((true, channel, members, key, name, mls_group_id, addresses, owner)) = group {
        flush_group(
            state,
            contact_id,
            &identity_id,
            &members,
            &key,
            &name,
            channel,
            &mls_group_id,
            &addresses,
            &owner,
        );
        return;
    }
    let (ready, address) = {
        let snapshot = state();
        match snapshot.contact(contact_id) {
            Some(c) => (crypto::is_ready(c), c.address.clone()),
            None => return,
        }
    };
    if !ready || !valid_address(&address) {
        return;
    }
    let pending: Vec<(String, ChatPayload)> = {
        let snapshot = state();
        snapshot
            .pending_for(contact_id)
            .into_iter()
            .map(|m| {
                let payload = match &m.attachment {
                    Some(attachment) => ChatPayload::File(crate::media::resolved(attachment)),
                    None => ChatPayload::Text(m.body.clone()),
                };
                (m.id.clone(), payload)
            })
            .collect()
    };
    let name = my_name(&state());
    for (message_id, payload) in pending {
        let encoded = payload.encode();
        let payload = {
            let mut guard = state.write();
            match crypto::encrypt(&mut guard, &identity_id, contact_id, &encoded) {
                Ok(payload) => payload,
                Err(_) => break,
            }
        };
        send_mixnet_command(NetCommand::Send {
            message_id: Some(message_id),
            to: address.clone(),
            kind: Kind::Mls,
            payload,
            from_name: name.clone(),
        });
    }
}

/// Wysyła oczekujące wiadomości grupy.
///
/// Z wspólnym kluczem MLS szyfrujemy RAZ i wysyłamy ten sam szyfrogram
/// wszystkim członkom - każdy ma ten sam klucz grupy. Stare grupy (fan-out,
/// bez wspólnego klucza) działają dalej pojedynczo.
#[allow(clippy::too_many_arguments)]
fn flush_group(
    state: &mut Signal<State>,
    group_id: &str,
    identity_id: &str,
    members: &[crate::model::Id],
    key: &str,
    name: &str,
    channel: bool,
    mls_group_id: &[u8],
    addresses: &[String],
    owner: &str,
) {
    // W kanale pisze tylko właściciel (owner pusty = to ja).
    if channel && !owner.is_empty() {
        return;
    }
    let shared_key = !mls_group_id.is_empty();
    let pending: Vec<String> = {
        let snapshot = state();
        snapshot
            .pending_for(group_id)
            .iter()
            .map(|m| m.id.clone())
            .collect()
    };
    // Grupa bez członków (na razie tylko ja) jest lokalna - nic nie wychodzi.
    if !shared_key && members.is_empty() {
        for message_id in &pending {
            state.write().set_delivery(message_id, Delivery::Local);
        }
        return;
    }
    let sender_name = my_name(&state());
    for message_id in pending {
        let body = {
            let snapshot = state();
            match snapshot.messages.iter().find(|m| m.id == message_id) {
                Some(message) => message.body.clone(),
                None => continue,
            }
        };
        let text = encode_group_text(channel, key, name, addresses, &body);
        if shared_key {
            let encrypted = {
                let mut guard = state.write();
                match crypto::encrypt_in_group(&mut guard, identity_id, mls_group_id, text.as_bytes()) {
                    Ok(payload) => payload,
                    Err(_) => break,
                }
            };
            let my_address = crate::state::NET_ADDRESS();
            for address in addresses {
                // Do siebie samego nie wysyłamy.
                if !valid_address(address) || address == &my_address {
                    continue;
                }
                send_mixnet_command(NetCommand::Send {
                    message_id: None,
                    to: address.clone(),
                    kind: Kind::Mls,
                    payload: encrypted.clone(),
                    from_name: sender_name.clone(),
                });
            }
            state.write().set_delivery(&message_id, Delivery::Sent);
        } else {
            // Stara ścieżka: osobny szyfrogram dla każdego członka.
            let mut delivered = {
                let snapshot = state();
                snapshot
                    .messages
                    .iter()
                    .find(|m| m.id == message_id)
                    .map(|m| m.sent_to.clone())
                    .unwrap_or_default()
            };
            for member in members {
                if delivered.contains(member) {
                    continue;
                }
                let (ready, address) = {
                    let snapshot = state();
                    match snapshot.contact(member) {
                        Some(c) => (crypto::is_ready(c), c.address.clone()),
                        None => continue,
                    }
                };
                if !ready || !valid_address(&address) {
                    ensure_handshake(*state, member);
                    continue;
                }
                let encrypted = {
                    let mut guard = state.write();
                    match crypto::encrypt(&mut guard, identity_id, member, text.as_bytes()) {
                        Ok(payload) => payload,
                        Err(_) => continue,
                    }
                };
                send_mixnet_command(NetCommand::Send {
                    message_id: None,
                    to: address,
                    kind: Kind::Mls,
                    payload: encrypted,
                    from_name: sender_name.clone(),
                });
                delivered.push(member.clone());
            }
            let all_delivered = members.iter().all(|m| delivered.contains(m));
            if let Some(message) = state
                .write()
                .messages
                .iter_mut()
                .find(|m| m.id == message_id)
            {
                message.sent_to = delivered;
                if all_delivered {
                    message.delivery = Delivery::Sent;
                }
            }
        }
    }
}

/// Dba o to, żeby handshake był rozpoczęty, a oczekujące wiadomości wysłane.
/// Wywoływane po dodaniu kontaktu i przy wysyłaniu wiadomości.
pub fn ensure_handshake(mut state: Signal<State>, contact_id: &str) {
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let self_chat = {
        let snapshot = state();
        snapshot
            .contact(contact_id)
            .map(|c| is_self_contact(&snapshot, c))
            .unwrap_or(false)
    };
    if self_chat {
        // Rozmowa ze sobą: nic nie wychodzi z urządzenia.
        let mut guard = state.write();
        if let Some(contact) = guard.contacts.iter_mut().find(|c| c.id == contact_id) {
            contact.is_self = true;
        }
        let pending: Vec<String> = guard
            .pending_for(contact_id)
            .iter()
            .map(|m| m.id.clone())
            .collect();
        for id in pending {
            guard.set_delivery(&id, Delivery::Local);
        }
        return;
    }
    // Grupa/kanał: najpierw doprowadź handshake każdego członka, potem rozsyłaj.
    let members = {
        let snapshot = state();
        snapshot
            .contact(contact_id)
            .filter(|c| c.is_group || c.is_channel)
            .map(|c| c.members.clone())
    };
    if let Some(members) = members {
        for member in members {
            ensure_handshake(state, &member);
        }
        flush_pending(&mut state, contact_id);
        return;
    }

    let (ready, hello_sent, has_peer) = {
        let snapshot = state();
        match snapshot.contact(contact_id) {
            Some(c) => (
                crypto::is_ready(c),
                c.mls_hello_sent,
                !c.mls_peer_package.is_empty(),
            ),
            None => return,
        }
    };
    if !ready && !hello_sent {
        send_hello(&mut state, &identity_id, contact_id);
    }
    if !ready && has_peer {
        maybe_create_group(&mut state, &identity_id, contact_id);
    }
    flush_pending(&mut state, contact_id);
}

/// Użytkownik prosi o ponowienie handshake (np. druga strona była offline).
pub fn retry(mut state: Signal<State>, contact_id: &str) {
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let members = {
        let snapshot = state();
        snapshot
            .contact(contact_id)
            .filter(|c| c.is_group || c.is_channel)
            .map(|c| c.members.clone())
    };
    if let Some(members) = members {
        let (welcome, addresses) = {
            let snapshot = state();
            snapshot
                .contact(contact_id)
                .map(|c| (c.mls_welcome.clone(), c.member_addresses.clone()))
                .unwrap_or_default()
        };
        if !welcome.is_empty() {
            let name = my_name(&state());
            for address in addresses {
                if valid_address(&address) {
                    send(Kind::Welcome, &address, &welcome, &name);
                }
            }
        }
        for member in members {
            ensure_handshake(state, &member);
        }
        flush_pending(&mut state, contact_id);
        return;
    }
    let (ready, welcome, address) = {
        let snapshot = state();
        match snapshot.contact(contact_id) {
            Some(c) => (crypto::is_ready(c), c.mls_welcome.clone(), c.address.clone()),
            None => return,
        }
    };
    if ready {
        if !welcome.is_empty() {
            let name = my_name(&state());
            send(Kind::Welcome, &address, &welcome, &name);
        }
        flush_pending(&mut state, contact_id);
        return;
    }
    if let Some(contact) = state
        .write()
        .contacts
        .iter_mut()
        .find(|c| c.id == contact_id)
    {
        contact.mls_hello_sent = false;
    }
    send_hello(&mut state, &identity_id, contact_id);
}

/// Po połączeniu z mixnetem podejmij przerwane handshake.
pub fn on_network_ready(mut state: Signal<State>) {
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let targets: Vec<String> = {
        let snapshot = state();
        snapshot
            .contacts
            .iter()
            .filter(|c| {
                c.identity_id == identity_id
                    && !c.is_self
                    && !c.is_group
                    && !c.is_channel
                    && !crypto::is_ready(c)
            })
            .map(|c| c.id.clone())
            .collect()
    };
    for contact_id in targets {
        let is_group = {
            let snapshot = state();
            snapshot
                .contact(&contact_id)
                .map(|c| c.is_group || c.is_channel)
                .unwrap_or(false)
        };
        if is_group {
            let members = state()
                .contact(&contact_id)
                .map(|c| c.members.clone())
                .unwrap_or_default();
            for member in members {
                ensure_handshake(state, &member);
            }
            flush_pending(&mut state, &contact_id);
            continue;
        }
        let (hello_sent, has_peer) = {
            let snapshot = state();
            match snapshot.contact(&contact_id) {
                Some(c) => (c.mls_hello_sent, !c.mls_peer_package.is_empty()),
                None => continue,
            }
        };
        if !hello_sent {
            send_hello(&mut state, &identity_id, &contact_id);
        }
        if has_peer {
            maybe_create_group(&mut state, &identity_id, &contact_id);
        }
    }

    // Ktoś ma zaległe wiadomości? Zapukaj (ping) - jak jest online, odpowie
    // i wtedy wyślemy poczekalnię.
    let waiting: Vec<String> = {
        let snapshot = state();
        snapshot
            .contacts
            .iter()
            .filter(|c| {
                c.identity_id == identity_id
                    && !c.address.is_empty()
                    && !c.is_group
                    && !c.is_channel
                    && snapshot
                        .messages
                        .iter()
                        .any(|m| m.contact_id == c.id && m.outgoing && m.delivery == Delivery::Pending)
            })
            .map(|c| c.id.clone())
            .collect()
    };
    for contact_id in waiting {
        send_ping(&state, &contact_id, false);
    }
}

/// Znajduje (albo tworzy) lokalną grupę/kanał dla odebranej wiadomości.
/// Uzupełnia wspólny klucz MLS i listę adresów członków.
fn route_group(
    state: &mut Signal<State>,
    identity_id: &str,
    sender_contact_id: &str,
    group: &GroupText,
    group_id: &[u8],
) -> String {
    let existing = {
        let snapshot = state();
        snapshot.group_by_key(identity_id, &group.key).map(|c| {
            (
                c.id.clone(),
                c.mls_group_id.is_empty(),
                c.member_addresses.clone(),
            )
        })
    };
    if let Some((existing_id, needs_key, known_addresses)) = existing {
        let missing = group
            .addresses
            .iter()
            .any(|a| !known_addresses.contains(a));
        if (needs_key && !group_id.is_empty()) || missing {
            let mut guard = state.write();
            if let Some(contact) = guard.contacts.iter_mut().find(|c| c.id == existing_id) {
                if contact.mls_group_id.is_empty() && !group_id.is_empty() {
                    contact.mls_group_id = group_id.to_vec();
                }
                for address in &group.addresses {
                    if !contact.member_addresses.contains(address) {
                        contact.member_addresses.push(address.clone());
                    }
                }
            }
        }
        return existing_id;
    }

    let mut guard = state.write();
    let name = if group.name.trim().is_empty() {
        if group.channel { "Kanał".to_string() } else { "Grupa".to_string() }
    } else {
        group.name.clone()
    };
    let contact = Contact {
        id: crate::model::new_id("ct"),
        identity_id: identity_id.to_string(),
        name,
        address: String::new(),
        note: String::new(),
        seed: crate::model::avatar_seed(),
        verified: false,
        unread: 0,
        created_at: crate::model::now(),
        mls_peer_key: Vec::new(),
        mls_peer_package: Vec::new(),
        mls_group_id: group_id.to_vec(),
        mls_hello_sent: false,
        mls_welcome: Vec::new(),
        is_self: false,
        wallpaper: String::new(),
        is_group: !group.channel,
        is_channel: group.channel,
        group_key: group.key.clone(),
        members: vec![sender_contact_id.to_string()],
        member_addresses: group.addresses.clone(),
        owner: if group.channel { sender_contact_id.to_string() } else { String::new() },
    };
    let id = contact.id.clone();
    guard.contacts.push(contact);
    id
}

/// Tworzy wspólną grupę MLS dla kontaktu-grupy i rozsyła Welcome wszystkim.
/// Wywoływane po utworzeniu grupy w UI (członkowie muszą mieć gotowy MLS).
pub fn start_group(mut state: Signal<State>, group_contact_id: &str) {
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let (members, addresses, name, channel, key) = {
        let snapshot = state();
        match snapshot.contact(group_contact_id) {
            Some(c) if c.is_group || c.is_channel => (
                c.members.clone(),
                c.member_addresses.clone(),
                c.name.clone(),
                c.is_channel,
                c.group_key.clone(),
            ),
            _ => return,
        }
    };
    if members.is_empty() {
        return;
    }
    let created = {
        let mut guard = state.write();
        crate::crypto::create_group_multi(&mut guard, &identity_id, &members)
    };
    let Ok((group_id, welcome)) = created else {
        return;
    };
    {
        let mut guard = state.write();
        if let Some(contact) = guard.contacts.iter_mut().find(|c| c.id == group_contact_id) {
            contact.mls_group_id = group_id.clone();
            contact.mls_welcome = welcome.clone();
        }
    }
    let sender_name = my_name(&state());
    for address in &addresses {
        if valid_address(address) {
            send(Kind::Welcome, address, &welcome, &sender_name);
        }
    }
    // Pierwsza wiadomość systemowa przekazuje członkom skład grupy.
    let info = encode_group_text(channel, &key, &name, &addresses, "");
    let encrypted = {
        let mut guard = state.write();
        crate::crypto::encrypt_in_group(&mut guard, &identity_id, &group_id, info.as_bytes())
    };
    if let Ok(payload) = encrypted {
        for address in &addresses {
            if valid_address(address) {
                send_mixnet_command(NetCommand::Send {
                    message_id: None,
                    to: address.clone(),
                    kind: Kind::Mls,
                    payload: payload.clone(),
                    from_name: sender_name.clone(),
                });
            }
        }
    }
}

/// Dodaje osoby do istniejącej grupy MLS: commit do obecnych członków,
/// Welcome do nowych, potem zaktualizowana informacja o składzie.
pub fn add_group_members(
    mut state: Signal<State>,
    group_contact_id: &str,
    new_members: Vec<String>,
) {
    if new_members.is_empty() {
        return;
    }
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let info = {
        let snapshot = state();
        match snapshot.contact(group_contact_id) {
            Some(c) if (c.is_group || c.is_channel) && !c.mls_group_id.is_empty() => (
                c.mls_group_id.clone(),
                c.member_addresses.clone(),
                c.group_key.clone(),
                c.name.clone(),
                c.is_channel,
                c.owner.clone(),
                c.members.clone(),
            ),
            _ => return,
        }
    };
    let (group_id, addresses, key, name, channel, owner, mut members) = info;
    if channel && !owner.is_empty() {
        return;
    }
    let new_addresses: Vec<String> = {
        let snapshot = state();
        new_members
            .iter()
            .filter_map(|id| snapshot.contact(id).map(|c| c.address.clone()))
            .collect()
    };
    let created = {
        let mut guard = state.write();
        crate::crypto::add_group_members(&mut guard, &identity_id, &group_id, &new_members)
    };
    let Ok((commit, welcome)) = created else {
        *NET_LAST_ERROR.write() = Some("Nie udało się dodać osób do grupy".to_string());
        return;
    };
    let sender_name = my_name(&state());
    let my_address = crate::state::NET_ADDRESS();
    // Obecni członkowie dostają commit (nowa epoka).
    for address in &addresses {
        if valid_address(address) && address != &my_address {
            send(Kind::Mls, address, &commit, &sender_name);
        }
    }
    // Nowi dostają Welcome.
    for address in &new_addresses {
        if valid_address(address) {
            send(Kind::Welcome, address, &welcome, &sender_name);
        }
    }
    // Aktualizacja składu lokalnie.
    let mut member_addresses = addresses.clone();
    for member in &new_members {
        if !members.contains(member) {
            members.push(member.clone());
        }
    }
    for address in &new_addresses {
        if !member_addresses.contains(address) {
            member_addresses.push(address.clone());
        }
    }
    {
        let mut guard = state.write();
        if let Some(contact) = guard.contacts.iter_mut().find(|c| c.id == group_contact_id) {
            contact.members = members;
            contact.member_addresses = member_addresses.clone();
        }
    }
    // Nowa informacja o składzie (szyfrowana wspólnym kluczem).
    let text = encode_group_text(channel, &key, &name, &member_addresses, "");
    let encrypted = {
        let mut guard = state.write();
        crate::crypto::encrypt_in_group(&mut guard, &identity_id, &group_id, text.as_bytes())
    };
    if let Ok(payload) = encrypted {
        for address in &member_addresses {
            if valid_address(address) && address != &my_address {
                send_mixnet_command(NetCommand::Send {
                    message_id: None,
                    to: address.clone(),
                    kind: Kind::Mls,
                    payload: payload.clone(),
                    from_name: sender_name.clone(),
                });
            }
        }
    }
}

/// Obsługa koperty przychodzącej z mixnetu.
pub fn handle_incoming(
    mut state: Signal<State>,
    nav: Navigation,
    from: Option<String>,
    name: Option<String>,
    kind: Kind,
    payload: Vec<u8>,
    ts: Option<i64>,
) {
    let address = crate::model::clean_invite(&from.unwrap_or_default());
    crate::devlog::log(format!("recv: {kind:?} od {address} ({} B)", payload.len()));
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };

    // Znajdź kontakt po adresie albo utwórz go (ktoś napisał pierwszy).
    let contact_id = {
        let snapshot = state();
        snapshot
            .contacts
            .iter()
            .find(|c| c.identity_id == identity_id && c.address == address)
            .map(|c| c.id.clone())
    };
    let contact_id = match contact_id {
        Some(id) => id,
        None => {
            if address.is_empty() {
                return;
            }
            let display = name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| format!("Nieznany ({})", crate::model::short_address(&address)));
            match state
                .write()
                .create_contact(&identity_id, &display, &address, "")
            {
                Ok(id) => id,
                Err(_) => return,
            }
        }
    };

    match kind {
        Kind::Hello => {
            let Some(peer_key) = crypto::peer_key_from_package(&payload) else {
                return;
            };
            {
                let mut guard = state.write();
                if let Some(contact) = guard.contacts.iter_mut().find(|c| c.id == contact_id) {
                    contact.mls_peer_package = payload;
                    contact.mls_peer_key = peer_key;
                }
            }
            let should_reply = {
                let snapshot = state();
                snapshot
                    .contact(&contact_id)
                    .map(|c| !c.mls_hello_sent && !crypto::is_ready(c))
                    .unwrap_or(false)
            };
            if should_reply {
                send_hello(&mut state, &identity_id, &contact_id);
            }
            maybe_create_group(&mut state, &identity_id, &contact_id);
        }
        Kind::Welcome => {
            let joined = {
                let mut guard = state.write();
                crypto::join_group(&mut guard, &identity_id, &contact_id, &payload)
            };
            match joined {
                Ok(()) => {
                    if let Some(contact) = state
                        .write()
                        .contacts
                        .iter_mut()
                        .find(|c| c.id == contact_id)
                    {
                        contact.mls_welcome.clear();
                    }
                    *NET_LAST_ERROR.write() = None;
                    flush_pending(&mut state, &contact_id);
                }
                Err(code) => {
                    // Podwójny Welcome grupy bywa błędem - pokazujemy go tylko,
                    // gdy kontakt nie ma jeszcze żadnej grupy 1:1.
                    let has_group = state()
                        .contact(&contact_id)
                        .map(crypto::is_ready)
                        .unwrap_or(false);
                    if !has_group {
                        *NET_LAST_ERROR.write() =
                            Some(format!("Nie udało się dołączyć do grupy MLS ({code})"));
                    }
                }
            }
        }
        Kind::Ping => {
            // Rozmówca jest online: wyślij zaległe i odpowiedz „pong”.
            flush_pending(&mut state, &contact_id);
            if payload != b"pong" {
                send_ping(&state, &contact_id, true);
            }
        }
        Kind::Mls => {
            let message_group = crypto::message_group_id(&payload);
            let attempt = {
                let mut guard = state.write();
                match &message_group {
                    Some(gid) => crypto::decrypt_in_group(&mut guard, &identity_id, gid, &payload),
                    None => crypto::decrypt(&mut guard, &identity_id, &contact_id, &payload),
                }
            };
            // Fallback: stara ścieżka przez kontakt (komunikaty kontrolne).
            let decrypted = match attempt {
                Ok(value) => Ok(value),
                Err(_) => {
                    let mut guard = state.write();
                    crypto::decrypt(&mut guard, &identity_id, &contact_id, &payload)
                }
            };
            match decrypted {
                Ok(Some(bytes)) => {
                    match ChatPayload::decode(&bytes) {
                        Some(ChatPayload::Text(text)) => {
                            if let Some(group) = decode_group_text(&text) {
                                let gid = message_group.clone().unwrap_or_default();
                                let group_contact = route_group(
                                    &mut state,
                                    &identity_id,
                                    &contact_id,
                                    &group,
                                    &gid,
                                );
                                // Pusta treść = wiadomość systemowa o składzie grupy.
                                if !group.body.is_empty() {
                                    state
                                        .write()
                                        .receive_from_contact(&group_contact, &group.body, ts);
                                    if nav.chat() == Some(group_contact.clone())
                                        && nav.tab() == Tab::Chats
                                    {
                                        state.write().mark_read(&group_contact);
                                    }
                                }
                            } else {
                                state
                                    .write()
                                    .receive_from_contact(&contact_id, &text, ts);
                                if nav.chat() == Some(contact_id.clone())
                                    && nav.tab() == Tab::Chats
                                {
                                    state.write().mark_read(&contact_id);
                                }
                            }
                        }
                        Some(ChatPayload::File(attachment)) => {
                            state.write().receive_attachment_from_contact(
                                &contact_id,
                                attachment,
                                ts,
                            );
                            if nav.chat() == Some(contact_id.clone()) && nav.tab() == Tab::Chats {
                                state.write().mark_read(&contact_id);
                            }
                        }
                        None => {
                            *NET_LAST_ERROR.write() =
                                Some("Nieznany format wiadomości".to_string());
                        }
                    }
                }
                Ok(None) => {}
                Err(code) => {
                    *NET_LAST_ERROR.write() =
                        Some(format!("Nie udało się odszyfrować wiadomości ({code})"));
                }
            }
            // Kontakt właśnie się odezwał - jest online, więc opróżnij poczekalnię.
            flush_pending(&mut state, &contact_id);
        }
    }
}
