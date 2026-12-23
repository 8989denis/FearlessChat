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
use crate::model::{Attachment, Contact, Delivery, GroupInvite, State, StoryMessage};
use crate::nav::{Navigation, Tab};
use crate::network::{Kind, NetCommand};
use crate::state::{NET_LAST_ERROR, send_mixnet_command};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dioxus::prelude::*;

/// Znacznik ładunku MLS: zwykły tekst, plik albo kawałek większej całości.
pub const PAYLOAD_TEXT: u8 = 0;
pub const PAYLOAD_FILE: u8 = 1;
pub const PAYLOAD_CHUNK: u8 = 2;

/// Maksymalna treść jednego kawałka. Cały pakiet Sphinx ma około 32 KB, z czego
/// reszta to nagłówki MLS, kawałka i mixnetu - 24 KB zostawia bezpieczny zapas.
pub const CHUNK_DATA: usize = 24 * 1024;

/// Jeden kawałek wiadomości większej niż pakiet mixnetu.
#[derive(Clone, Debug, PartialEq)]
pub struct Chunk {
    /// Identyfikator całego transferu (wspólny dla wszystkich kawałków).
    pub id: [u8; 16],
    /// Numer kawałka, od 0.
    pub index: u32,
    /// Łączna liczba kawałków.
    pub total: u32,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChatPayload {
    Text(String),
    File(Attachment),
    Chunk(Chunk),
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
            ChatPayload::Chunk(chunk) => {
                let mut out = Vec::with_capacity(25 + chunk.data.len());
                out.push(PAYLOAD_CHUNK);
                out.extend_from_slice(&chunk.id);
                out.extend_from_slice(&chunk.index.to_le_bytes());
                out.extend_from_slice(&chunk.total.to_le_bytes());
                out.extend_from_slice(&chunk.data);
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
            PAYLOAD_CHUNK => {
                if rest.len() < 24 {
                    return None;
                }
                let mut id = [0u8; 16];
                id.copy_from_slice(&rest[..16]);
                let index = u32::from_le_bytes(rest[16..20].try_into().ok()?);
                let total = u32::from_le_bytes(rest[20..24].try_into().ok()?);
                Some(ChatPayload::Chunk(Chunk {
                    id,
                    index,
                    total,
                    data: rest[24..].to_vec(),
                }))
            }
            _ => None,
        }
    }
}

/// Dzieli zakodowany ładunek na kawałki mieszczące się w jednym pakiecie mixnetu.
/// Małe ładunki wracają bez zmian (kompatybilnie ze starszymi odbiorcami).
fn split_into_chunks(encoded: &[u8]) -> Vec<Vec<u8>> {
    if encoded.len() <= CHUNK_DATA {
        return vec![encoded.to_vec()];
    }
    let id = transfer_id();
    let total = encoded.len().div_ceil(CHUNK_DATA) as u32;
    encoded
        .chunks(CHUNK_DATA)
        .enumerate()
        .map(|(index, data)| {
            ChatPayload::Chunk(Chunk {
                id,
                index: index as u32,
                total,
                data: data.to_vec(),
            })
            .encode()
        })
        .collect()
}

/// Unikalny identyfikator transferu: czas w nanosekundach plus licznik procesu.
fn transfer_id() -> [u8; 16] {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut id = [0u8; 16];
    id[..8].copy_from_slice(&nanos.to_le_bytes());
    id[8..].copy_from_slice(&counter.to_le_bytes());
    id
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

/// Ukryty znacznik treści: relacja (story) rozesłana kontaktom.
/// Format: `\u{1}str\u{1}<id>\u{1}<ts>\u{1}<ttl>\u{1}<treść>`.
pub const STORY_PREFIX: &str = "\u{1}str\u{1}";

/// Koduje zaproszenie do grupy (Welcome MLS jedzie w środku).
fn encode_invite(invite: &GroupInvite) -> String {
    format!(
        "{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}\u{1}{}",
        invite.id,
        invite.group_id,
        invite.name,
        if invite.channel { 1 } else { 0 },
        invite.key,
        invite.addresses.join(";"),
        invite.from_name,
        invite.welcome,
    )
}

/// Odczytuje zaproszenie z koperty.
fn decode_invite(text: &str) -> Option<GroupInvite> {
    let mut parts = text.splitn(8, '\u{1}');
    Some(GroupInvite {
        id: parts.next()?.to_string(),
        group_id: parts.next()?.to_string(),
        name: parts.next()?.to_string(),
        channel: parts.next()? == "1",
        key: parts.next()?.to_string(),
        addresses: parts
            .next()?
            .split(';')
            .filter(|a| !a.is_empty())
            .map(str::to_string)
            .collect(),
        from_name: parts.next()?.to_string(),
        welcome: parts.next()?.to_string(),
    })
}

/// Koduje relację do wysłania (treść może zawierać dowolne znaki).
fn encode_story_text(story: &StoryMessage) -> String {
    format!(
        "{STORY_PREFIX}{}\u{1}{}\u{1}{}\u{1}{}",
        story.id, story.ts, story.ttl, story.body
    )
}

/// Odczytuje znacznik relacji: (id nadawcy, czas, TTL, treść).
fn decode_story_text(text: &str) -> Option<(String, i64, u64, String)> {
    let rest = text.strip_prefix(STORY_PREFIX)?;
    let mut parts = rest.splitn(4, '\u{1}');
    let id = parts.next()?.to_string();
    let ts = parts.next()?.parse().ok()?;
    let ttl = parts.next()?.parse().ok()?;
    let body = parts.next()?.to_string();
    Some((id, ts, ttl, body))
}

/// Hidden content marker: a poll.
/// Format: `\u{1}pol\u{1}<uid>\u{1}<question>\u{1}<option>\u{2}<option>...`.
pub const POLL_PREFIX: &str = "\u{1}pol\u{1}";

/// Hidden content marker: a vote in a poll.
/// Format: `\u{1}vot\u{1}<uid>\u{1}<option index>\u{1}<voter name>`.
const VOTE_PREFIX: &str = "\u{1}vot\u{1}";

/// Treść ankiety: pytanie i opcje. Głosy jadą osobnymi wiadomościami, więc
/// sama ankieta jest niezmienna, a licznik liczy się z całej historii.
#[derive(Clone, Debug, PartialEq)]
pub struct PollText {
    pub uid: String,
    pub question: String,
    pub options: Vec<String>,
}

impl PollText {
    pub fn encode(&self) -> String {
        format!(
            "{POLL_PREFIX}{}\u{1}{}\u{1}{}",
            self.uid,
            self.question,
            self.options.join("\u{2}")
        )
    }

    pub fn decode(text: &str) -> Option<Self> {
        let rest = text.strip_prefix(POLL_PREFIX)?;
        let mut parts = rest.splitn(3, '\u{1}');
        let uid = parts.next()?.to_string();
        let question = parts.next()?.to_string();
        let options: Vec<String> = parts.next()?.split('\u{2}').map(str::to_string).collect();
        (!uid.is_empty() && !question.is_empty() && options.len() >= 2).then_some(Self {
            uid,
            question,
            options,
        })
    }
}

/// Koduje głos w ankiecie; nazwa głosującego jedzie razem, bo w grupie
/// nadawcy nie da się ustalić z samego kontaktu.
pub fn encode_vote_text(uid: &str, option: usize, voter: &str) -> String {
    format!("{VOTE_PREFIX}{uid}\u{1}{option}\u{1}{voter}")
}

pub fn decode_vote_text(text: &str) -> Option<(String, usize, String)> {
    let rest = text.strip_prefix(VOTE_PREFIX)?;
    let mut parts = rest.splitn(3, '\u{1}');
    Some((
        parts.next()?.to_string(),
        parts.next()?.parse().ok()?,
        parts.next()?.to_string(),
    ))
}

/// Klucz mojego głosu w liczniku (nie zderza się z imieniem innego głosującego).
pub const MY_VOTE: &str = "\u{1}me";

/// Ostatni głos każdego głosującego: klucz głosującego → numer opcji.
pub fn poll_tally(state: &State, uid: &str) -> std::collections::HashMap<String, usize> {
    let mut votes = std::collections::HashMap::new();
    for message in &state.messages {
        let Some((poll, option, voter)) = decode_vote_text(&message.body) else {
            continue;
        };
        if poll != uid {
            continue;
        }
        let key = if message.outgoing {
            MY_VOTE.to_string()
        } else if voter.trim().is_empty() {
            message.contact_id.clone()
        } else {
            voter
        };
        votes.insert(key, option);
    }
    votes
}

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
        || (contact.address.is_empty() && !contact.is_collective())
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

/// Presence probe for a conversation that is open on screen: the peer answers
/// with a pong, so both sides refresh their online dot and last seen.
pub fn ping_presence(state: Signal<State>, contact_id: &str) {
    let target = state().contact(contact_id).is_some_and(|contact| {
        !contact.is_self && !contact.is_collective() && !contact.address.is_empty()
    });
    if target {
        send_ping(&state, contact_id, false);
    }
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

/// Przyjmuje zaproszenie: tworzy grupę lokalnie i dołącza do MLS.
/// Zaproszenie zostaje tylko wtedy, gdy dołączenie się uda (albo można je
/// ponowić) - nieudane dołączenie nie może zostawić martwej grupy.
pub fn accept_invite(mut state: Signal<State>, invite_id: &str) {
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let invite = {
        let snapshot = state();
        let extensions = snapshot.extensions_ref();
        let Some(invite) = extensions.invites.iter().find(|i| i.id == invite_id) else {
            return;
        };
        invite.clone()
    };
    let Ok(welcome) = STANDARD.decode(&invite.welcome) else {
        *NET_LAST_ERROR.write() =
            Some("Nieprawidłowe zaproszenie do grupy".to_string());
        return;
    };
    let contact_id = {
        let mut guard = state.write();
        let contact_id = guard.create_group_contact(
            &identity_id,
            &invite.name,
            Vec::new(),
            invite.addresses.clone(),
            invite.channel,
        );
        if let Some(contact) = guard.contacts.iter_mut().find(|c| c.id == contact_id) {
            contact.group_key = invite.key.clone();
            if contact.is_channel() {
                // W kanale pisze właściciel - zaproszony nim nie jest.
                contact.owner = invite.from_name.clone();
            }
        }
        contact_id
    };
    let joined = {
        let mut guard = state.write();
        crate::crypto::join_group(&mut guard, &identity_id, &contact_id, &welcome)
    };
    match joined {
        Ok(()) => {
            let mut guard = state.write();
            let mut extensions = guard.extensions();
            extensions.invites.retain(|i| i.id != invite_id);
            guard.set_extensions(&extensions);
            *NET_LAST_ERROR.write() = None;
        }
        Err(code) => {
            // Nieudane dołączenie: usuwamy pustą grupę, zaproszenie zostaje,
            // żeby użytkownik mógł spróbować jeszcze raz.
            state.write().remove_contact(&contact_id);
            *NET_LAST_ERROR.write() =
                Some(format!("Nie udało się dołączyć do grupy ({code})"));
        }
    }
}

/// Odrzuca zaproszenie (nic nie dołącza).
pub fn decline_invite(mut state: Signal<State>, invite_id: &str) {
    let mut guard = state.write();
    let mut extensions = guard.extensions();
    extensions.invites.retain(|i| i.id != invite_id);
    guard.set_extensions(&extensions);
}

/// Rozsyła nową relację wszystkim kontaktom z gotową grupą MLS.
///
/// Relacja jedzie zaszyfrowana przez mixnet (bez serwera) i jest zapisywana
/// lokalnie u odbiorcy; duże relacje (zdjęcia) dzielimy na kawałki. Kontakty
/// bez gotowej grupy dostaną ją przy następnym otwarciu rozmowy.
pub fn send_story(state: Signal<State>, story_id: &str) {
    let Some(story) = state
        .read()
        .story_messages
        .iter()
        .find(|s| s.id == story_id)
        .cloned()
    else {
        return;
    };
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let targets: Vec<Contact> = {
        let snapshot = state();
        snapshot
            .contacts_for(&identity_id)
            .into_iter()
            .filter(|c| !c.is_self && crypto::is_ready(c))
            .cloned()
            .collect()
    };
    for contact in targets {
        deliver_story(state, &identity_id, &contact, &story);
    }
}

/// Dosyła aktywne relacje jednemu kontaktowi - gdy się odezwał (ping), mōgł
/// ich niy dostać, bo był offline w chwili publikacyje.
fn sync_stories_to(state: &mut Signal<State>, contact_id: &str) {
    let Some(identity_id) = active_identity(&state()) else {
        return;
    };
    let stories: Vec<StoryMessage> = {
        let snapshot = state();
        let Some(self_contact) = snapshot
            .contacts_for(&identity_id)
            .into_iter()
            .find(|c| c.is_self)
        else {
            return;
        };
        snapshot
            .active_stories(&self_contact.id)
            .into_iter()
            .cloned()
            .collect()
    };
    if stories.is_empty() {
        return;
    }
    let Some(contact) = state().contact(contact_id).cloned() else {
        return;
    };
    if !crypto::is_ready(&contact) {
        return;
    }
    for story in stories {
        deliver_story(*state, &identity_id, &contact, &story);
    }
}

/// Wysyła jedną relację do jednego kontaktu (grupa wspólnym kluczym albo 1:1).
fn deliver_story(
    mut state: Signal<State>,
    identity_id: &str,
    contact: &Contact,
    story: &StoryMessage,
) {
    let text = encode_story_text(story);
    let sender_name = my_name(&state());
    let my_address = crate::state::NET_ADDRESS();
    {
        if contact.is_group() {
            // Grupa ze wspólnym kluczem MLS: jeden szyfrogram dla wszystkich.
            if contact.mls_group_id.is_empty() {
                return;
            }
            for chunk in split_into_chunks(text.as_bytes()) {
                let encrypted = {
                    let mut guard = state.write();
                    match crypto::encrypt_in_group(
                        &mut guard,
                        &identity_id,
                        &contact.mls_group_id,
                        &chunk,
                    ) {
                        Ok(payload) => payload,
                        Err(_) => break,
                    }
                };
                for address in &contact.member_addresses {
                    if !valid_address(address) || address == &my_address {
                        continue;
                    }
                    send(Kind::Mls, address, &encrypted, &sender_name);
                }
            }
        } else if valid_address(&contact.address) {
            for chunk in split_into_chunks(text.as_bytes()) {
                let encrypted = {
                    let mut guard = state.write();
                    match crypto::encrypt(&mut guard, &identity_id, &contact.id, &chunk) {
                        Ok(payload) => payload,
                        Err(_) => break,
                    }
                };
                send(Kind::Mls, &contact.address, &encrypted, &sender_name);
            }
        }
    }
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
                c.is_collective(),
                c.is_channel(),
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
    let (pending, unreadable): (Vec<(String, ChatPayload)>, usize) = {
        let snapshot = state();
        let mut pending = Vec::new();
        let mut unreadable = 0;
        for m in snapshot.pending_for(contact_id) {
            let payload = match &m.attachment {
                Some(attachment) => match crate::media::resolved(attachment) {
                    Some(attachment) => ChatPayload::File(attachment),
                    // Plik zaginął albo nie zgadza się z hashem - nie wysyłamy
                    // pustej załącznika i zostawiamy wiadomość w poczekalni.
                    None => {
                        unreadable += 1;
                        continue;
                    }
                },
                None => ChatPayload::Text(m.body.clone()),
            };
            pending.push((m.id.clone(), payload));
        }
        (pending, unreadable)
    };
    if unreadable > 0 {
        *NET_LAST_ERROR.write() =
            Some("Nie można odczytać załącznika z dysku".to_string());
    }
    if pending.is_empty() {
        return;
    }
    use std::sync::atomic::Ordering;
    if SENDING.swap(true, Ordering::Relaxed) {
        return;
    }
    let name = my_name(&state());
    let mut sender = *state;
    let contact = contact_id.to_string();
    // Wysyłka w tle: UI nie zamarza przy dużych plikach, a dymek pokazuje
    // postęp (ile z całości już poszło).
    spawn(async move {
        for (message_id, payload) in pending {
            let encoded = payload.encode();
            let total = encoded.len() as u64;
            // Duży plik nie mieści się w jednym pakiecie Sphinx - dzielimy go
            // na kawałki; każdy szyfrujemy osobno, a status dostarczenia
            // ustawia dopiero ostatni kawałek.
            let chunks = split_into_chunks(&encoded);
            let last = chunks.len() - 1;
            let mut sent = 0u64;
            for (index, chunk) in chunks.into_iter().enumerate() {
                sent += chunk.len() as u64;
                crate::state::SEND_PROGRESS
                    .write()
                    .insert(message_id.clone(), (sent, total));
                let payload = {
                    let mut guard = sender.write();
                    match crypto::encrypt(&mut guard, &identity_id, &contact, &chunk) {
                        Ok(payload) => payload,
                        Err(_) => break,
                    }
                };
                send_mixnet_command(NetCommand::Send {
                    message_id: (index == last).then(|| message_id.clone()),
                    to: address.clone(),
                    kind: Kind::Mls,
                    payload,
                    from_name: name.clone(),
                });
                yield_thread().await;
            }
            crate::state::SEND_PROGRESS.write().remove(&message_id);
        }
        SENDING.store(false, Ordering::Relaxed);
    });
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
            // Każdy kawałek szyfrujemy osobno (duża wiadomość nie mieści się
            // w jednym pakiecie Sphinx), ale wysyłamy do wszystkich członków.
            let mut queued = 0usize;
            for chunk in split_into_chunks(text.as_bytes()) {
                let encrypted = {
                    let mut guard = state.write();
                    match crypto::encrypt_in_group(&mut guard, identity_id, mls_group_id, &chunk)
                    {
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
                    if send_mixnet_command(NetCommand::Send {
                        message_id: None,
                        to: address.clone(),
                        kind: Kind::Mls,
                        payload: encrypted.clone(),
                        from_name: sender_name.clone(),
                    }) {
                        queued += 1;
                    }
                }
            }
            // Znaczek „wysłano” tylko wtedy, gdy cokolwiek naprawdę wyszło:
            // brak ważnego adresu zostawia wiadomość w poczekalni do ponowienia.
            if queued > 0 {
                state.write().set_delivery(&message_id, Delivery::Sent);
            }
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
            'members: for member in members {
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
                for chunk in split_into_chunks(text.as_bytes()) {
                    let encrypted = {
                        let mut guard = state.write();
                        match crypto::encrypt(&mut guard, identity_id, member, &chunk) {
                            Ok(payload) => payload,
                            Err(_) => continue 'members,
                        }
                    };
                    send_mixnet_command(NetCommand::Send {
                        message_id: None,
                        to: address.clone(),
                        kind: Kind::Mls,
                        payload: encrypted,
                        from_name: sender_name.clone(),
                    });
                }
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
            .filter(|c| c.is_collective())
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
            .filter(|c| c.is_collective())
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
                    && !c.is_collective()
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
                .map(|c| c.is_collective())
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
                    && !c.is_collective()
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
        // Zmieniać grupę może tylko jej członek: sam klucz grupy jedzie jawnym
        // tekstem w każdej wiadomości grupy, więc nie jest dowodem przynależności.
        let sender_is_member = {
            let snapshot = state();
            match (
                snapshot.contact(sender_contact_id),
                snapshot.contact(&existing_id),
            ) {
                (Some(sender), Some(contact)) => {
                    contact.members.contains(&sender.id)
                        || (!sender.address.is_empty()
                            && contact.member_addresses.contains(&sender.address))
                }
                _ => false,
            }
        };
        if sender_is_member && ((needs_key && !group_id.is_empty()) || missing) {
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

    // Pusty klucz albo wiadomość przyszła kanałem 1:1 (grupa MLS należy do
    // zwykłego kontaktu) nie tworzy nowej grupy - to zwykła wiadomość od
    // nadawcy, nie dowód istnienia grupy. Chroni to m.in. czat ze sobą.
    let is_direct_channel = {
        let snapshot = state();
        snapshot.contacts.iter().any(|c| {
            c.identity_id == identity_id
                && !c.is_collective()
                && c.mls_group_id.as_slice() == group_id
        })
    };
    if group.key.is_empty() || is_direct_channel {
        return sender_contact_id.to_string();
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
            Some(c) if c.is_collective() => (
                c.members.clone(),
                c.member_addresses.clone(),
                c.name.clone(),
                c.is_channel(),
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
    // Zaproszenie zamiast natychmiastowego Welcome: członek decyduje sam,
    // a nazwa, klucz i adresy grupy jadą razem z nim.
    let invite = GroupInvite {
        id: crate::model::new_id("inv"),
        group_id: group_contact_id.to_string(),
        name: name.clone(),
        channel,
        key: key.clone(),
        addresses: addresses.clone(),
        from_name: sender_name.clone(),
        welcome: STANDARD.encode(&welcome),
    };
    let text = encode_invite(&invite);
    for address in &addresses {
        if valid_address(address) {
            send(Kind::Invite, address, text.as_bytes(), &sender_name);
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
            Some(c) if c.is_collective() => (
                c.mls_group_id.clone(),
                c.member_addresses.clone(),
                c.group_key.clone(),
                c.name.clone(),
                c.is_channel(),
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
    if group_id.is_empty() {
        // Kanał serwera powstaje bez członków i bez grupy MLS. Pierwsze dodanie
        // osób zakłada grupę z całym składem (start_group rozsyła zaproszenia) -
        // inaczej nie byłoby czego później rozszerzać.
        {
            let mut guard = state.write();
            if let Some(contact) = guard.contacts.iter_mut().find(|c| c.id == group_contact_id) {
                for member in &new_members {
                    if !contact.members.contains(member) {
                        contact.members.push(member.clone());
                    }
                }
                for address in &new_addresses {
                    if !contact.member_addresses.contains(address) {
                        contact.member_addresses.push(address.clone());
                    }
                }
            }
        }
        start_group(state, group_contact_id);
        let initialized = state
            .peek()
            .contact(group_contact_id)
            .map(|c| !c.mls_group_id.is_empty())
            .unwrap_or(false);
        if !initialized {
            *NET_LAST_ERROR.write() = Some("Nie udało się utworzyć grupy MLS".to_string());
        }
        return;
    }
    let created = {
        let mut guard = state.write();
        crate::crypto::add_group_members(&mut guard, &identity_id, &group_id, &new_members)
    };
    let Ok((commit, welcome)) = created else {
        *NET_LAST_ERROR.write() = Some(crypto::mls_error_message(&"błąd-dodawania-uczestników".to_string(), "add-group-members"));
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

    // Zablokowany kontakt: wiadomości są po cichu odrzucane.
    if state.peek().extensions_ref().blocked.contains(&contact_id) {
        return;
    }

    // Any received envelope proves the contact is alive: refresh the online
    // dot and last seen before decrypting (a ping or pong counts too).
    state
        .write()
        .touch_contact(&contact_id, ts.unwrap_or_else(crate::model::now));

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
                    // KeyPackage MLS jest jednorazowy: po dołączeniu wysyłamy
                    // świeży, żeby rozmówca mógł nas dodać do kolejnej grupy.
                    send_hello(&mut state, &identity_id, &contact_id);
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
                            Some(crypto::mls_error_message(&format!("{code}"), "join-group"));
                    }
                }
            }
        }
        Kind::Ping => {
            // Rozmówca jest online: wyślij zaległe, dosyśl relacje i odpowiedz „pong”.
            flush_pending(&mut state, &contact_id);
            sync_stories_to(&mut state, &contact_id);
            if payload != b"pong" {
                send_ping(&state, &contact_id, true);
            }
        }
        Kind::Invite => {
            // Zaproszenie czeka w powiadomieniach, aż użytkownik je przyjmie.
            let Some(invite) = decode_invite(&String::from_utf8_lossy(&payload)) else {
                return;
            };
            let mut guard = state.write();
            let mut extensions = guard.extensions();
            if !extensions.invites.iter().any(|i| i.id == invite.id) {
                extensions.invites.push(invite);
                guard.set_extensions(&extensions);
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
                    handle_chat_payload(
                        &mut state,
                        &nav,
                        &identity_id,
                        &contact_id,
                        &message_group,
                        &bytes,
                        ts,
                    );
                }
                Ok(None) => {}
                Err(code) => {
                    *NET_LAST_ERROR.write() =
                        Some(crypto::mls_error_message(&format!("{code}"), "decrypt-message"));
                }
            }
            // Kontakt właśnie się odezwał - jest online, więc opróżnij poczekalnię.
            flush_pending(&mut state, &contact_id);
        }
    }
}

/// Górne granice bufora składania kawałków (ochrona pamięci telefonu).
/// Limity dotyczą CAŁEGO bufora, nie pojedynczego transferu - inaczej kilka
/// równoległych transferów mnożyło zajętość pamięci.
const MAX_TRANSFER_BYTES: usize = 32 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;
const MAX_TRANSFER_CHUNKS: u32 = 4096;
const MAX_TRANSFERS: usize = 4;
const TRANSFER_TTL: std::time::Duration = std::time::Duration::from_secs(300);

/// Odbierane kawałki: (czat nadawcy, identyfikator transferu) → bufor.
static CHUNKS: std::sync::Mutex<
    Option<std::collections::HashMap<(String, [u8; 16]), IncomingChunks>>,
> = std::sync::Mutex::new(None);

struct IncomingChunks {
    total: u32,
    parts: Vec<Option<Vec<u8>>>,
    received: u32,
    bytes: usize,
    started: std::time::Instant,
}

impl IncomingChunks {
    /// Przyjmuje część, pilnując limitu bajtów tego transferu.
    /// Zwraca `false`, gdy część przekracza limit (transfer jest wtedy
    /// odrzucany przez wołającego).
    fn accept(&mut self, index: u32, data: Vec<u8>, max_bytes: usize) -> bool {
        let Some(slot) = self.parts.get_mut(index as usize) else {
            return false;
        };
        if slot.is_some() {
            return true; // duplikat - już mamy tę część
        }
        if self.bytes + data.len() > max_bytes {
            return false;
        }
        self.bytes += data.len();
        *slot = Some(data);
        self.received += 1;
        true
    }

    /// Składa całość: pierwsza część staje się buforem wyniku, kolejne są
    /// dopisywane i od razu zwalniane (bez drugiej pełnej kopii transferu).
    fn assemble(self) -> Option<Vec<u8>> {
        if self.received != self.total {
            return None;
        }
        let mut parts = self.parts.into_iter();
        let mut full = parts.next()??;
        for part in parts {
            full.extend_from_slice(&part?);
        }
        Some(full)
    }
}

/// Dokłada kawałek do bufora; gdy transfer jest kompletny, zwraca całość.
/// Niekompletne transfery wygasają po [`TRANSFER_TTL`], a bufor ma twarde
/// granice pamięci - złośliwy nadawca nie może wyczerpać pamięci urządzenia.
fn push_chunk(key: &str, chunk: Chunk) -> Option<Vec<u8>> {
    if chunk.total == 0
        || chunk.total > MAX_TRANSFER_CHUNKS
        || chunk.index >= chunk.total
        || chunk.data.len() > CHUNK_DATA
    {
        return None;
    }
    let map_key = (key.to_string(), chunk.id);
    let mut guard = CHUNKS.lock().ok()?;
    let map = guard.get_or_insert_with(std::collections::HashMap::new);
    map.retain(|_, transfer| transfer.started.elapsed() < TRANSFER_TTL);
    if !map.contains_key(&map_key) {
        if map.len() >= MAX_TRANSFERS
            && let Some(oldest) = map
                .iter()
                .min_by_key(|(_, transfer)| transfer.started)
                .map(|(key, _)| key.clone())
        {
            // Najstarszy transfer przepada - i tak się nie złoży.
            map.remove(&oldest);
        }
        map.insert(
            map_key.clone(),
            IncomingChunks {
                total: chunk.total,
                parts: vec![None; chunk.total as usize],
                received: 0,
                bytes: 0,
                started: std::time::Instant::now(),
            },
        );
    }
    if map.get(&map_key).map(|transfer| transfer.total) != Some(chunk.total) {
        map.remove(&map_key);
        return None;
    }
    // Globalny budżet pamięci: suma buforów wszystkich transferów.
    let used: usize = map.values().map(|transfer| transfer.bytes).sum();
    let (duplicate, after) = match map.get(&map_key) {
        Some(entry) => (
            entry
                .parts
                .get(chunk.index as usize)
                .map(|part| part.is_some())
                .unwrap_or(false),
            entry.bytes + chunk.data.len(),
        ),
        None => return None,
    };
    if !duplicate && (used + chunk.data.len() > MAX_TOTAL_BYTES || after > MAX_TRANSFER_BYTES) {
        map.remove(&map_key);
        return None;
    }
    let complete = {
        let entry = map.get_mut(&map_key)?;
        if !duplicate {
            entry.accept(chunk.index, chunk.data, MAX_TRANSFER_BYTES);
        }
        entry.received == entry.total
    };
    if complete {
        return map.remove(&map_key)?.assemble();
    }
    None
}

/// Wysyłka w tle już trwa? Kolejne flush-e wracają - wiadomości zostają
/// w bazie i pójdą przy następnej okazji (bez dublowania kawałków).
static SENDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Oddaje sterowanie wątkowi UI między kawałkami (na web nie ma wysyłki).
async fn yield_thread() {
    #[cfg(feature = "native")]
    tokio::task::yield_now().await;
}

/// Przetwarza odszyfrowany ładunek: tekst, plik albo kawałek dużej całości.
fn handle_chat_payload(
    state: &mut Signal<State>,
    nav: &Navigation,
    identity_id: &str,
    contact_id: &str,
    message_group: &Option<Vec<u8>>,
    bytes: &[u8],
    ts: Option<i64>,
) {
    match ChatPayload::decode(bytes) {
        Some(ChatPayload::Text(text)) => {
            if let Some(group) = decode_group_text(&text) {
                let gid = message_group.clone().unwrap_or_default();
                let group_contact =
                    route_group(state, identity_id, contact_id, &group, &gid);
                // Pusta treść = wiadomość systemowa o składzie grupy.
                if !group.body.is_empty() {
                    // Relacja w grupie: zapisz przy grupie zamiast wiadomości.
                    if let Some((id, story_ts, ttl, body)) = decode_story_text(&group.body) {
                        state
                            .write()
                            .add_received_story(&group_contact, &id, &body, story_ts, ttl);
                    } else {
                        state
                            .write()
                            .receive_from_contact(&group_contact, &group.body, ts);
                        notify_incoming(state, &group_contact, &group.body);
                        if nav.chat() == Some(group_contact.clone()) && nav.tab() == Tab::Chats {
                            state.write().mark_read(&group_contact);
                        }
                    }
                }
            } else if let Some((id, story_ts, ttl, body)) = decode_story_text(&text) {
                // Relacja od osoby: ląduje w pasku relacji, nie w czacie.
                state
                    .write()
                    .add_received_story(contact_id, &id, &body, story_ts, ttl);
            } else {
                state
                    .write()
                    .receive_from_contact(contact_id, &text, ts);
                notify_incoming(state, contact_id, &text);
                if nav.chat() == Some(contact_id.to_string()) && nav.tab() == Tab::Chats {
                    state.write().mark_read(contact_id);
                }
            }
        }
        Some(ChatPayload::File(attachment)) => {
            let name = attachment.name.clone();
            state
                .write()
                .receive_attachment_from_contact(contact_id, attachment, ts);
            notify_incoming(state, contact_id, &name);
            if nav.chat() == Some(contact_id.to_string()) && nav.tab() == Tab::Chats {
                state.write().mark_read(contact_id);
            }
        }
        Some(ChatPayload::Chunk(chunk)) => {
            // Złożona całość nie może być znowu kawałkiem (ochrona przed pętlą).
            if let Some(full) = push_chunk(contact_id, chunk)
                && full.first() != Some(&PAYLOAD_CHUNK)
            {
                handle_chat_payload(state, nav, identity_id, contact_id, message_group, &full, ts);
            }
        }
        None => {
            *NET_LAST_ERROR.write() = Some("Nieznany format wiadomości".to_string());
        }
    }
}

/// Powiadomienie systemowe o nowej wiadomości.
///
/// Czy aplikacja jest na pierwszym planie, wie tylko Kotlin (most pokazuje
/// powiadomienie wyłącznie w tle). Tutaj pomijamy je, gdy użytkownik wyłączył
/// powiadomienia w ustawieniach. Na innych platformach mostu nie ma i wywołanie
/// jest puste.
fn notify_incoming(state: &Signal<State>, contact_id: &str, body: &str) {
    if state.peek().extensions_ref().notifications == Some(false) {
        return;
    }
    let title = state
        .peek()
        .contact(contact_id)
        .map(|c| c.name.clone())
        .unwrap_or_default();
    let preview: String = body.chars().take(140).collect();
    crate::platform::notify(&title, &preview, contact_id);
}


#[cfg(test)]
mod tests {
    use super::*;

    fn reassemble(parts: Vec<Vec<u8>>) -> Option<Vec<u8>> {
        let mut done = None;
        for part in parts {
            if let Some(ChatPayload::Chunk(chunk)) = ChatPayload::decode(&part) {
                if let Some(full) = push_chunk("test-chat", chunk) {
                    done = Some(full);
                }
            }
        }
        done
    }

    #[test]
    fn small_payload_is_not_chunked() {
        let encoded = ChatPayload::Text("hej".into()).encode();
        assert_eq!(split_into_chunks(&encoded), vec![encoded.clone()]);
        assert_eq!(ChatPayload::decode(&encoded), Some(ChatPayload::Text("hej".into())));
    }

    #[test]
    fn big_payload_splits_and_reassembles() {
        let data: Vec<u8> = (0..CHUNK_DATA * 2 + 123).map(|i| (i % 251) as u8).collect();
        let encoded = ChatPayload::File(Attachment {
            name: "duzy.bin".into(),
            mime: "application/octet-stream".into(),
            data,
        })
        .encode();
        let parts = split_into_chunks(&encoded);
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.len() <= CHUNK_DATA + 25));
        assert_eq!(reassemble(parts), Some(encoded));
    }

    #[test]
    fn out_of_order_and_duplicates_are_ok() {
        let encoded = ChatPayload::Text("x".repeat(CHUNK_DATA * 2)).encode();
        let mut parts = split_into_chunks(&encoded);
        parts.swap(0, 2);
        parts.insert(1, parts[2].clone()); // duplikat
        assert_eq!(reassemble(parts), Some(encoded));
    }

    #[test]
    fn broken_chunk_is_rejected() {
        assert_eq!(
            ChatPayload::decode(&[PAYLOAD_CHUNK, 1, 2, 3]),
            None
        );
        let chunk = Chunk { id: [7; 16], index: 5, total: 2, data: vec![1] };
        assert_eq!(push_chunk("test-chat", chunk), None);
    }

    #[test]
    fn chunk_memory_is_bounded_per_transfer() {
        let mut transfer = IncomingChunks {
            total: 3,
            parts: vec![None; 3],
            received: 0,
            bytes: 0,
            started: std::time::Instant::now(),
        };
        assert!(transfer.accept(0, vec![0; 8], 16));
        assert!(transfer.accept(1, vec![0; 8], 16));
        // Trzecia część przekroczyłaby limit bajtów transferu.
        assert!(!transfer.accept(2, vec![0; 8], 16));
        // Duplikat nie zajmuje pamięci drugi raz.
        assert!(transfer.accept(0, vec![0; 8], 16));
        assert_eq!(transfer.bytes, 16);
    }

    #[test]
    fn assembling_uses_one_buffer_and_needs_all_parts() {
        let complete = IncomingChunks {
            total: 2,
            parts: vec![Some(b"ab".to_vec()), Some(b"cd".to_vec())],
            received: 2,
            bytes: 4,
            started: std::time::Instant::now(),
        };
        assert_eq!(complete.assemble(), Some(b"abcd".to_vec()));
        let incomplete = IncomingChunks {
            total: 2,
            parts: vec![Some(vec![1]), None],
            received: 1,
            bytes: 1,
            started: std::time::Instant::now(),
        };
        assert_eq!(incomplete.assemble(), None);
    }

    #[test]
    fn poll_text_roundtrips_and_tallies_latest_votes() {
        let poll = PollText {
            uid: "poll-1".into(),
            question: "Kawa czy herbata?".into(),
            options: vec!["Kawa".into(), "Herbata".into()],
        };
        let encoded = poll.encode();
        assert_eq!(PollText::decode(&encoded), Some(poll.clone()));
        assert_eq!(PollText::decode("zwykły tekst"), None);

        // A vote message carries the poll id, the option and the voter.
        let vote = encode_vote_text("poll-1", 1, "Ola");
        assert_eq!(
            decode_vote_text(&vote),
            Some(("poll-1".into(), 1, "Ola".into()))
        );

        let mut state = crate::model::State::default();
        let identity = state.add_identity("Me");
        let contact = state.create_contact(&identity, "Ola", "nymt1testaddress1234", "").unwrap();
        let send = |state: &mut crate::model::State, body: &str, outgoing: bool| {
            state.add_message(
                &identity,
                &contact,
                body,
                outgoing,
                crate::model::Delivery::Local,
                Some(1),
            );
        };
        send(&mut state, &vote, false);
        send(&mut state, &encode_vote_text("poll-1", 0, "Ola"), false);
        send(&mut state, &encode_vote_text("poll-1", 1, "Ola"), false);
        send(&mut state, &encode_vote_text("poll-1", 0, "Me"), true);
        send(&mut state, &encode_vote_text("poll-2", 0, "Ola"), false);

        let tally = poll_tally(&state, "poll-1");
        // The latest vote of each voter wins; other polls are ignored.
        assert_eq!(tally.get("Ola"), Some(&1));
        assert_eq!(tally.get(MY_VOTE), Some(&0));
        assert_eq!(tally.len(), 2);
    }
}
