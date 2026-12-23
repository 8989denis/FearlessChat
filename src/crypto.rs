//! Warstwa E2EE oparta na MLS (OpenMLS).
//!
//! Każda tożsamość ma własny magazyn MLS (klucz podpisujący Ed25519, grupy,
//! KeyPackages), a każda rozmowa z kontaktem to osobna grupa MLS. Handshake
//! (KeyPackage → Welcome) idzie przez mixnet, więc nie potrzebujemy serwera
//! wymiany kluczy.
//!
//! Stan MLS trzymamy jako migawkę magazynu w `Identity::mls_storage`
//! (surowe pary klucz→wartość), a identyfikator grupy w `Contact::mls_group_id`.
//! Dzięki temu cała kryptografia jest odtwarzalna z lokalnego pliku bazy.

use crate::model::{Contact, State};
use openmls::prelude::{
    tls_codec::{Deserialize as _, Serialize as _},
    *,
};
use openmls_basic_credential::SignatureKeyPair;
use openmls_rust_crypto::OpenMlsRustCrypto;

pub const CIPHERSUITE: Ciphersuite =
    Ciphersuite::MLS_128_DHKEMX25519_CHACHA20POLY1305_SHA256_Ed25519;

pub const ERR_NO_IDENTITY: &str = "no-identity";
pub const ERR_NO_CONTACT: &str = "no-contact";
pub const ERR_NO_GROUP: &str = "no-group";
pub const ERR_MLS: &str = "mls-error";

/// Sesja MLS jednej tożsamości: magazyn + klucz podpisujący + credential.
struct Session {
    provider: OpenMlsRustCrypto,
    signer: SignatureKeyPair,
    credential: CredentialWithKey,
}

fn snapshot(provider: &OpenMlsRustCrypto) -> Vec<(Vec<u8>, Vec<u8>)> {
    provider
        .storage()
        .values
        .read()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

fn restore(provider: &OpenMlsRustCrypto, storage: &[(Vec<u8>, Vec<u8>)]) {
    let mut values = provider.storage().values.write().unwrap();
    for (key, value) in storage {
        values.insert(key.clone(), value.clone());
    }
}

fn load_session(state: &State, identity_id: &str) -> Result<Session, String> {
    let identity = state
        .identities
        .iter()
        .find(|i| i.id == identity_id)
        .ok_or(ERR_NO_IDENTITY)?;
    let provider = OpenMlsRustCrypto::default();
    restore(&provider, &identity.mls_storage);
    let signer = SignatureKeyPair::read(
        provider.storage(),
        &identity.mls_key,
        CIPHERSUITE.signature_algorithm(),
    )
    .ok_or_else(|| mls_error_message("no-signer", "load-session"))?;
    let credential = CredentialWithKey {
        credential: BasicCredential::new(identity.id.as_bytes().to_vec()).into(),
        signature_key: identity.mls_key.clone().into(),
    };
    Ok(Session {
        provider,
        signer,
        credential,
    })
}

fn save_session(state: &mut State, identity_id: &str, session: &Session) {
    if let Some(identity) = state.identities.iter_mut().find(|i| i.id == identity_id) {
        identity.mls_storage = snapshot(&session.provider);
    }
}

/// Tworzy klucz MLS tożsamości, jeśli jeszcze go nie ma. Wywoływane przy
/// pierwszej operacji kryptograficznej.
pub fn ensure_identity(state: &mut State, identity_id: &str) -> Result<(), String> {
    let Some(identity) = state.identities.iter_mut().find(|i| i.id == identity_id) else {
        return Err(ERR_NO_IDENTITY.to_string());
    };
    if !identity.mls_key.is_empty() {
        return Ok(());
    }

    let provider = OpenMlsRustCrypto::default();
    let signer = SignatureKeyPair::new(CIPHERSUITE.signature_algorithm())
        .map_err(|_| ERR_MLS.to_string())?;
    signer
        .store(provider.storage())
        .map_err(|_| ERR_MLS.to_string())?;
    identity.mls_key = signer.public().to_vec();
    identity.mls_storage = snapshot(&provider);
    Ok(())
}

/// Nowy jednorazowy KeyPackage tożsamości (format TLS).
pub fn key_package(state: &mut State, identity_id: &str) -> Result<Vec<u8>, String> {
    ensure_identity(state, identity_id)?;
    let session = load_session(state, identity_id)?;
    let bundle = KeyPackage::builder()
        .build(
            CIPHERSUITE,
            &session.provider,
            &session.signer,
            session.credential.clone(),
        )
        .map_err(|e| mls_error_message(&e.to_string(), "key-package-build"))?;
    let bytes = bundle
        .key_package()
        .tls_serialize_detached()
        .map_err(|_| ERR_MLS.to_string())?;
    save_session(state, identity_id, &session);
    Ok(bytes)
}

/// Publiczny klucz podpisujący zawarty w KeyPackage.
pub fn peer_key_from_package(package: &[u8]) -> Option<Vec<u8>> {
    let mut cursor = package;
    let package_in = KeyPackageIn::tls_deserialize(&mut cursor).ok()?;
    let provider = OpenMlsRustCrypto::default();
    let package = package_in
        .validate(provider.crypto(), ProtocolVersion::Mls10)
        .ok()?;
    Some(package.leaf_node().signature_key().as_slice().to_vec())
}

/// Czy to ja inicjuję grupę? Decyduje porównanie kluczy publicznych, żeby
/// obie strony nie utworzyły grupy równocześnie.
pub fn is_initiator(my_key: &[u8], peer_key: &[u8]) -> bool {
    !peer_key.is_empty() && my_key < peer_key
}

/// Readable MLS error message - shown in the UI when a crypto operation fails.
/// Idempotent: re-wrapping an already formatted message keeps the innermost
/// context instead of stacking "MLS error (...)" layers.
pub fn mls_error_message(code: &str, context: &str) -> String {
    if code.starts_with("MLS error") {
        code.to_string()
    } else {
        format!("MLS error ({context}): {code}")
    }
}

/// Tworzy grupę MLS z kontaktem i zwraca Welcome do wysłania.
/// Kontakt musi mieć już zapisany KeyPackage rozmówcy.
pub fn create_group(
    state: &mut State,
    identity_id: &str,
    contact_id: &str,
) -> Result<Vec<u8>, String> {
    ensure_identity(state, identity_id)?;
    let session = load_session(state, identity_id)?;

    let contact = state
        .contacts
        .iter()
        .find(|c| c.id == contact_id)
        .ok_or(ERR_NO_CONTACT)?;
    let package_in = KeyPackageIn::tls_deserialize(&mut contact.mls_peer_package.as_slice())
        .map_err(|_| ERR_MLS.to_string())?;
    let package = package_in
        .validate(session.provider.crypto(), ProtocolVersion::Mls10)
        .map_err(|_| ERR_MLS.to_string())?;

    let config = MlsGroupCreateConfig::builder()
        .ciphersuite(CIPHERSUITE)
        .use_ratchet_tree_extension(true)
        .build();
    let mut group = MlsGroup::new(
        &session.provider,
        &session.signer,
        &config,
        session.credential.clone(),
    )
    .map_err(|_| ERR_MLS.to_string())?;

    let (_commit, welcome, _group_info) = group
        .add_members(&session.provider, &session.signer, &[package])
        .map_err(|e| mls_error_message(&e.to_string(), "create-group-add-members"))?;
    group
        .merge_pending_commit(&session.provider)
        .map_err(|_| ERR_MLS.to_string())?;

    let welcome_bytes = welcome
        .tls_serialize_detached()
        .map_err(|_| ERR_MLS.to_string())?;
    let group_id = group.group_id().as_slice().to_vec();

    if let Some(contact) = state.contacts.iter_mut().find(|c| c.id == contact_id) {
        contact.mls_group_id = group_id;
        // KeyPackage MLS jest jednorazowy - po zużyciu nie może wrócić do gry.
        contact.mls_peer_package.clear();
        contact.mls_peer_key.clear();
    }
    save_session(state, identity_id, &session);
    Ok(welcome_bytes)
}

/// Tworzy grupę MLS z wieloma członkami naraz. Zwraca (id grupy, Welcome).
/// To jest prawdziwy wspólny klucz: jeden szyfrogram dla wszystkich członków.
pub fn create_group_multi(
    state: &mut State,
    identity_id: &str,
    contact_ids: &[String],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    ensure_identity(state, identity_id)?;
    let session = load_session(state, identity_id)?;

    let mut packages = Vec::new();
    for contact_id in contact_ids {
        let contact = state
            .contacts
            .iter()
            .find(|c| &c.id == contact_id)
            .ok_or(ERR_NO_CONTACT)?;
        if contact.mls_peer_package.is_empty() {
            return Err(ERR_MLS.to_string());
        }
        let package_in = KeyPackageIn::tls_deserialize(&mut contact.mls_peer_package.as_slice())
            .map_err(|_| ERR_MLS.to_string())?;
        let package = package_in
            .validate(session.provider.crypto(), ProtocolVersion::Mls10)
            .map_err(|_| ERR_MLS.to_string())?;
        packages.push(package);
    }

    let config = MlsGroupCreateConfig::builder()
        .ciphersuite(CIPHERSUITE)
        .use_ratchet_tree_extension(true)
        .build();
    let mut group = MlsGroup::new(
        &session.provider,
        &session.signer,
        &config,
        session.credential.clone(),
    )
    .map_err(|_| ERR_MLS.to_string())?;

    let (_commit, welcome, _group_info) = group
        .add_members(&session.provider, &session.signer, &packages)
        .map_err(|e| mls_error_message(&e.to_string(), "create-group-multi-add-members"))?;
    group
        .merge_pending_commit(&session.provider)
        .map_err(|e| mls_error_message(&e.to_string(), "create-group-multi-merge"))?;

    let welcome_bytes = welcome
        .tls_serialize_detached()
        .map_err(|e| mls_error_message(&e.to_string(), "create-group-multi-serialize"))?;
    let group_id = group.group_id().as_slice().to_vec();
    save_session(state, identity_id, &session);
    // Zużyte KeyPackage nie mogą być użyte drugi raz (MLS wymaga jednorazowości).
    for contact_id in contact_ids {
        if let Some(contact) = state.contacts.iter_mut().find(|c| &c.id == contact_id) {
            contact.mls_peer_package.clear();
            contact.mls_peer_key.clear();
        }
    }
    Ok((group_id, welcome_bytes))
}

/// Dodaje nowych członków do istniejącej grupy MLS.
/// Zwraca (commit dla obecnych członków, Welcome dla nowych).
pub fn add_group_members(
    state: &mut State,
    identity_id: &str,
    group_id: &[u8],
    contact_ids: &[String],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let session = load_session(state, identity_id)?;
    let mut group = load_group(&session, group_id)?;
    let mut packages = Vec::new();
    for contact_id in contact_ids {
        let contact = state
            .contacts
            .iter()
            .find(|c| &c.id == contact_id)
            .ok_or(ERR_NO_CONTACT)?;
        if contact.mls_peer_package.is_empty() {
            return Err(ERR_MLS.to_string());
        }
        let package_in =
            KeyPackageIn::tls_deserialize(&mut contact.mls_peer_package.as_slice())
                .map_err(|_| ERR_MLS.to_string())?;
        let package = package_in
            .validate(session.provider.crypto(), ProtocolVersion::Mls10)
            .map_err(|_| ERR_MLS.to_string())?;
        packages.push(package);
    }
    let (commit, welcome, _group_info) = group
        .add_members(&session.provider, &session.signer, &packages)
        .map_err(|e| mls_error_message(&e.to_string(), "add-group-members-add"))?;
    group
        .merge_pending_commit(&session.provider)
        .map_err(|e| mls_error_message(&e.to_string(), "add-group-members-merge"))?;
    let commit_bytes = commit
        .tls_serialize_detached()
        .map_err(|e| mls_error_message(&e.to_string(), "add-group-members-serialize-commit"))?;
    let welcome_bytes = welcome
        .tls_serialize_detached()
        .map_err(|e| mls_error_message(&e.to_string(), "add-group-members-serialize-welcome"))?;
    save_session(state, identity_id, &session);
    // Zużyte KeyPackage nie mogą być użyte drugi raz (MLS wymaga jednorazowości).
    for contact_id in contact_ids {
        if let Some(contact) = state.contacts.iter_mut().find(|c| &c.id == contact_id) {
            contact.mls_peer_package.clear();
            contact.mls_peer_key.clear();
        }
    }
    Ok((commit_bytes, welcome_bytes))
}

/// Dołącza do grupy na podstawie Welcome.
pub fn join_group(
    state: &mut State,
    identity_id: &str,
    contact_id: &str,
    welcome_bytes: &[u8],
) -> Result<(), String> {
    ensure_identity(state, identity_id)?;
    let session = load_session(state, identity_id)?;

    let message = MlsMessageIn::tls_deserialize(&mut &welcome_bytes[..])
        .map_err(|_| ERR_MLS.to_string())?;
    let welcome = match message.extract() {
        MlsMessageBodyIn::Welcome(welcome) => welcome,
        _ => return Err(ERR_MLS.to_string()),
    };
    let staged = StagedWelcome::new_from_welcome(
        &session.provider,
        &MlsGroupJoinConfig::default(),
        welcome,
        None,
    )
    .map_err(|e| mls_error_message(&e.to_string(), "join-group-staged"))?;
    let group = staged
        .into_group(&session.provider)
        .map_err(|e| mls_error_message(&e.to_string(), "join-group-into-group"))?;
    let group_id = group.group_id().as_slice().to_vec();

    if let Some(contact) = state.contacts.iter_mut().find(|c| c.id == contact_id) {
        // Welcome grupowy nie może nadpisać grupy bezpośredniego czatu.
        if contact.mls_group_id.is_empty() {
            contact.mls_group_id = group_id;
        }
    }
    save_session(state, identity_id, &session);
    Ok(())
}

fn load_group(session: &Session, group_id: &[u8]) -> Result<MlsGroup, String> {
    let group_id = GroupId::from_slice(group_id);
    MlsGroup::load(session.provider.storage(), &group_id)
        .map_err(|_| ERR_MLS.to_string())?
        .ok_or(ERR_NO_GROUP.to_string())
}

/// Szyfruje ładunek (tekst/plik) w grupie MLS kontaktu. Zwraca wiadomość MLS.
pub fn encrypt(
    state: &mut State,
    identity_id: &str,
    contact_id: &str,
    payload: &[u8],
) -> Result<Vec<u8>, String> {
    let group_id = state
        .contacts
        .iter()
        .find(|c| c.id == contact_id)
        .map(|c| c.mls_group_id.clone())
        .ok_or_else(|| mls_error_message("no-group-id", "encrypt"))?;
    encrypt_in_group(state, identity_id, &group_id, payload)
}

/// Szyfruje raz we wspólnej grupie MLS (identyfikator grupy).
pub fn encrypt_in_group(
    state: &mut State,
    identity_id: &str,
    group_id: &[u8],
    payload: &[u8],
) -> Result<Vec<u8>, String> {
    let session = load_session(state, identity_id)?;
    let mut group = load_group(&session, group_id)?;
    let message = group
        .create_message(&session.provider, &session.signer, payload)
        .map_err(|e| mls_error_message(&e.to_string(), "encrypt-in-group-create-message"))?;
    let bytes = message
        .tls_serialize_detached()
        .map_err(|e| mls_error_message(&e.to_string(), "encrypt-in-group-serialize"))?;
    save_session(state, identity_id, &session);
    Ok(bytes)
}

/// Odszyfrowuje wiadomość MLS kontaktu. `Ok(None)` oznacza wiadomość
/// kontrolną (commit/proposal), `Ok(Some(ładunek))` treść rozmowy.
pub fn decrypt(
    state: &mut State,
    identity_id: &str,
    contact_id: &str,
    payload: &[u8],
) -> Result<Option<Vec<u8>>, String> {
    let group_id = state
        .contacts
        .iter()
        .find(|c| c.id == contact_id)
        .map(|c| c.mls_group_id.clone())
        .ok_or_else(|| mls_error_message("no-group-id", "decrypt"))?;
    decrypt_in_group(state, identity_id, &group_id, payload)
}

/// Identyfikator grupy ukryty w wiadomości MLS (do routingu grup).
pub fn message_group_id(payload: &[u8]) -> Option<Vec<u8>> {
    let message = MlsMessageIn::tls_deserialize(&mut &payload[..]).ok()?;
    let protocol = message.try_into_protocol_message().ok()?;
    Some(protocol.group_id().as_slice().to_vec())
}

/// Odszyfrowuje wiadomość w grupie o podanym identyfikatorze.
pub fn decrypt_in_group(
    state: &mut State,
    identity_id: &str,
    group_id: &[u8],
    payload: &[u8],
) -> Result<Option<Vec<u8>>, String> {
    let session = load_session(state, identity_id)?;
    let mut group = load_group(&session, group_id)?;

    let message = MlsMessageIn::tls_deserialize(&mut &payload[..])
        .map_err(|e| mls_error_message(&e.to_string(), "decrypt-in-group-deserialize"))?;
    let protocol = message
        .try_into_protocol_message()
        .map_err(|e| mls_error_message(&e.to_string(), "decrypt-in-group-try-into"))?;
    let processed = group
        .process_message(&session.provider, protocol)
        .map_err(|e| mls_error_message(&e.to_string(), "decrypt-in-group-process"))?;

    let out = match processed.into_content() {
        ProcessedMessageContent::ApplicationMessage(app) => Some(app.into_bytes()),
        ProcessedMessageContent::StagedCommitMessage(commit) => {
            group
                .merge_staged_commit(&session.provider, *commit)
                .map_err(|e| mls_error_message(&e.to_string(), "decrypt-in-group-merge-staged"))?;
            None
        }
        ProcessedMessageContent::ProposalMessage(proposal) => {
            group
                .store_pending_proposal(session.provider.storage(), *proposal)
                .map_err(|e| mls_error_message(&e.to_string(), "decrypt-in-group-store-proposal"))?;
            None
        }
        _ => None,
    };
    save_session(state, identity_id, &session);
    Ok(out)
}

/// Pomocniczo: czy kontakt ma już ustanowioną grupę MLS.
pub fn is_ready(contact: &Contact) -> bool {
    !contact.mls_group_id.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_states() -> (State, State, String, String) {
        let mut alice = State::default();
        let mut bob = State::default();
        alice.add_identity("Alice");
        bob.add_identity("Bob");
        let alice_id = alice.active_identity_id().unwrap().clone();
        let bob_id = bob.active_identity_id().unwrap().clone();
        let alice_addr = "nymt1alicealicealicealice";
        let bob_addr = "nymt1bobbobbobbobbobbobb";
        // Alice ma kontakt z Bobem, Bob z Alicą (jak po wymianie adresów).
        let ac = alice
            .create_contact(&alice_id, "Bob", bob_addr, "")
            .unwrap();
        let bc = bob
            .create_contact(&bob_id, "Alice", alice_addr, "")
            .unwrap();
        (alice, bob, ac, bc)
    }

    /// Pełny handshake: wymiana KeyPackages, utworzenie grupy, Welcome, join.
    fn handshake(alice: &mut State, bob: &mut State, ac: &str, bc: &str) -> (String, String) {
        let alice_id = alice.active_identity_id().unwrap().clone();
        let bob_id = bob.active_identity_id().unwrap().clone();

        let alice_kp = key_package(alice, &alice_id).unwrap();
        let bob_kp = key_package(bob, &bob_id).unwrap();

        alice
            .contacts
            .iter_mut()
            .find(|c| c.id == ac)
            .unwrap()
            .mls_peer_package = bob_kp.clone();
        alice
            .contacts
            .iter_mut()
            .find(|c| c.id == ac)
            .unwrap()
            .mls_peer_key = peer_key_from_package(&bob_kp).unwrap();
        bob.contacts
            .iter_mut()
            .find(|c| c.id == bc)
            .unwrap()
            .mls_peer_package = alice_kp.clone();
        bob.contacts
            .iter_mut()
            .find(|c| c.id == bc)
            .unwrap()
            .mls_peer_key = peer_key_from_package(&alice_kp).unwrap();

        // Inicjator wyłoniony przez porównanie kluczy.
        let alice_is_initiator = is_initiator(
            &alice.identities[0].mls_key,
            &alice.contact(ac).unwrap().mls_peer_key,
        );
        let (creator_state, creator_id, creator_c, joiner_state, joiner_id, joiner_c) =
            if alice_is_initiator {
                (alice, alice_id.clone(), ac, bob, bob_id.clone(), bc)
            } else {
                (bob, bob_id.clone(), bc, alice, alice_id.clone(), ac)
            };

        let welcome = create_group(creator_state, &creator_id, creator_c).unwrap();
        join_group(joiner_state, &joiner_id, joiner_c, &welcome).unwrap();
        (alice_id, bob_id)
    }

    #[test]
    fn handshake_and_bidirectional_messages() {
        let (mut alice, mut bob, ac, bc) = two_states();
        let (alice_id, bob_id) = handshake(&mut alice, &mut bob, &ac, &bc);

        assert!(is_ready(alice.contact(&ac).unwrap()));
        assert!(is_ready(bob.contact(&bc).unwrap()));

        let payload = encrypt(&mut alice, &alice_id, &ac, "cześć Bob".as_bytes()).unwrap();
        let text = decrypt(&mut bob, &bob_id, &bc, &payload).unwrap();
        assert_eq!(text.as_deref(), Some("cześć Bob".as_bytes()));

        let payload = encrypt(&mut bob, &bob_id, &bc, "cześć Alice".as_bytes()).unwrap();
        let text = decrypt(&mut alice, &alice_id, &ac, &payload).unwrap();
        assert_eq!(text.as_deref(), Some("cześć Alice".as_bytes()));
    }

    #[test]
    fn state_survives_binary_roundtrip() {
        let (mut alice, mut bob, ac, bc) = two_states();
        let (alice_id, bob_id) = handshake(&mut alice, &mut bob, &ac, &bc);

        // Zapis i odczyt stanu (jak plik bazy na dysku).
        let bytes = postcard::to_allocvec(&alice).unwrap();
        let mut restored: State = postcard::from_bytes(&bytes).unwrap();

        let payload = encrypt(&mut restored, &alice_id, &ac, "po restarcie".as_bytes()).unwrap();
        let text = decrypt(&mut bob, &bob_id, &bc, &payload).unwrap();
        assert_eq!(text.as_deref(), Some("po restarcie".as_bytes()));
    }

    #[test]
    fn multi_member_group_shares_one_key() {
        // Trzy osoby, jeden wspólny klucz grupy MLS.
        let mut alice = State::default();
        let mut bob = State::default();
        let mut carol = State::default();
        alice.add_identity("Alice");
        bob.add_identity("Bob");
        carol.add_identity("Carol");
        let alice_id = alice.active_identity_id().unwrap().clone();
        let bob_id = bob.active_identity_id().unwrap().clone();
        let carol_id = carol.active_identity_id().unwrap().clone();

        let bc = bob.create_contact(&bob_id, "Alice", "nymt1alicealicealicealice", "").unwrap();
        let cc = carol.create_contact(&carol_id, "Alice", "nymt1alicealicealicealice", "").unwrap();
        let ab = alice.create_contact(&alice_id, "Bob", "nymt1bobbobbobbobbobbobb", "").unwrap();
        let ac = alice.create_contact(&alice_id, "Carol", "nymt1carolcarolcarolcarolcarol", "").unwrap();

        // Wymiana KeyPackage (jak po handshake).
        let bob_kp = key_package(&mut bob, &bob_id).unwrap();
        let carol_kp = key_package(&mut carol, &carol_id).unwrap();
        let alice_kp = key_package(&mut alice, &alice_id).unwrap();
        alice.contacts.iter_mut().find(|c| c.id == ab).unwrap().mls_peer_package = bob_kp.clone();
        alice.contacts.iter_mut().find(|c| c.id == ac).unwrap().mls_peer_package = carol_kp.clone();
        bob.contacts.iter_mut().find(|c| c.id == bc).unwrap().mls_peer_package = alice_kp.clone();
        carol.contacts.iter_mut().find(|c| c.id == cc).unwrap().mls_peer_package = alice_kp;

        // Alice tworzy grupę z Bobem i Carol, Welcome jest ten sam dla obu.
        let (group_id, welcome) = create_group_multi(&mut alice, &alice_id, &[ab, ac]).unwrap();
        join_group(&mut bob, &bob_id, &bc, &welcome).unwrap();
        join_group(&mut carol, &carol_id, &cc, &welcome).unwrap();

        // Jeden szyfrogram - obaj odczytują i widzą to samo.
        let payload = encrypt_in_group(&mut alice, &alice_id, &group_id, b"czesc wszystkim").unwrap();
        assert_eq!(
            decrypt_in_group(&mut bob, &bob_id, &group_id, &payload).unwrap().unwrap(),
            b"czesc wszystkim".to_vec()
        );
        assert_eq!(
            decrypt_in_group(&mut carol, &carol_id, &group_id, &payload).unwrap().unwrap(),
            b"czesc wszystkim".to_vec()
        );
        // Identyfikator grupy da się wyciągnąć z wiadomości (routing).
        assert_eq!(message_group_id(&payload).unwrap(), group_id);

        // Bob odpowiada - Alice i Carol też odczytują.
        let reply = encrypt_in_group(&mut bob, &bob_id, &group_id, b"hej od Boba").unwrap();
        assert!(decrypt_in_group(&mut alice, &alice_id, &group_id, &reply).unwrap().is_some());
        assert!(decrypt_in_group(&mut carol, &carol_id, &group_id, &reply).unwrap().is_some());
    }

    #[test]
    fn wrong_group_cannot_decrypt() {
        let (mut alice, mut bob, ac, bc) = two_states();
        let (alice_id, _bob_id) = handshake(&mut alice, &mut bob, &ac, &bc);

        // Trzecia osoba z własną tożsamością i kontaktem nie odszyfruje.
        let mut eve = State::default();
        eve.add_identity("Eve");
        let eve_id = eve.active_identity_id().unwrap().clone();
        let ec = eve
            .create_contact(&eve_id, "Alice", "nymt1alicealicealicealice", "")
            .unwrap();
        let payload = encrypt(&mut alice, &alice_id, &ac, "tajne".as_bytes()).unwrap();
        assert!(decrypt(&mut eve, &eve_id, &ec, &payload).is_err());
    }
}
