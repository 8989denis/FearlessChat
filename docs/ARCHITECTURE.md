# FearlessChat - architecture and plan

This document describes the intended shape of the app, what exists today and the
deliberate trade-offs. The app is **local-first**: data and identities live on
the user's device and communication does not require a server we have to
maintain.

> Rule: **we never fake a feature**. What cannot be done honestly (payments,
> government-ID verification, guaranteed anonymity) is described as a stage with
> legal/technical dependencies - never as a working mock.

## 1. Product map

| Module | Role | Transport / data | Status |
|---|---|---|---|
| **Chats** | private 1:1 conversations | Nym mixnet (text), local history | MVP works locally; sending through Nym once connected |
| **Contacts / identities** | many identities, switching, address book | local | MVP |
| **Spark (dating)** | profile deck, matches, chat | eventually Nym + opt-in directory | Discover hub: deck, likes, info; see roadmap |
| **Communities** | public profiles, feeds, groups | Nostr relays + Blossom (media) | Discover hub: channel descriptions; implementation in progress |
| **Wallet** | P2P payments (tips, payments) | Lightning (NWC/LNURL) | design; needs legal decisions |
| **Verification** | "verified" badge | credentials (OpenID4VC/SD-JWT) from an issuer | design; needs a partner (e.g. mObywatel/eIDAS) |

## 2. Technical principles

1. **Local data.** Every identity has its own profile, contacts and history.
   Everything lives in **one binary database file** `souls.db` (header `SCDB`
   + format version + `postcard`), written atomically. The whole file can be
   encrypted with a password (ChaCha20-Poly1305 + iterated HKDF-SHA256); the key
   is kept only in memory for the session. A layout change bumps
   `FORMAT_VERSION`; an incompatible database is never overwritten, it is moved
   aside as `souls.db.corrupt` (v4 databases migrate automatically).
   Large media is not kept in the database: it lives in `media/` next to it and
   the message holds a small SHA-256 reference (`src/media.rs`).
2. **Open protocols.** Public identity = key pair, profile = NIP-01 kind 0,
   portable through `npub`/`nsec` or export/import. Private conversations do
   not go through public relays - they go through the mixnet.
3. **The mixnet is not a storage.** Nym has no store-and-forward. A message to
   an offline recipient needs a **mailbox** on an always-available node -
   preferably self-hosted/community, never central for the whole network.
   Until it exists, the message waits in the sender's queue.
4. **Media outside the mixnet.** The mixnet has low throughput and high
   latency. Photos/files: client-side encrypted, on Blossom/IPFS or sent
   directly (WebRTC) - only a link/hash + key goes through the mixnet.
5. **No server, but not without infrastructure.** "No server" means no
   application backend of our own. What remains: mixnet nodes, Nostr relays,
   an optional offline mailbox - chosen by the user, replaceable.
6. **Many identities = many personalities.** Every identity has separate
   contacts, history and profile; they can be combined on one device (local
   keystore). By default nothing links identities (unlinkability).

## 3. Layers

```
┌──────────────────────────────────────────────────────────┐
│ Dioxus 0.7 UI (desktop WebView / Android / web preview)   │
├──────────────────────────────────────────────────────────┤
│ views/          Chats, Contacts, Spark, Communities,      │
│                 Wallet, Profile/Settings                  │
├──────────────────────────────────────────────────────────┤
│ state.rs        global signals: network status, bridge    │
│                 thread ↔ UI                              │
│ store.rs        State: identities/contacts/messages       │
│                 + load/save (native: souls.db, web: LS)   │
├──────────────────────────────────────────────────────────┤
│ crypto.rs       MLS (OpenMLS): keys, groups, E2EE          │
│ messaging.rs    hello/welcome/mls handshake, queue         │
│ network.rs      NymClient (native) / stub (web)            │
│                 binary envelope, statuses                  │
├──────────────────────────────────────────────────────────┤
│ platform        data directory (store::data_dir), keys     │
└──────────────────────────────────────────────────────────┘
```

### Message envelope (v2)

The envelope is binary (`postcard`), no JSON:
`v: u8`, `kind: u8` (1 hello / 2 welcome / 3 mls), `from: String`
(sender Nym address), `name: String`, `ts: i64`, `payload: Vec<u8>`
(KeyPackage / Welcome / MLS message).

- `from` is only the Nym return address. **MLS authenticates the identity**
  (signature of the credential key), not the envelope.
- Foreign or unknown data is ignored; the old format is no longer accepted.
- `hello` = our KeyPackage, `welcome` = invitation to the MLS group,
  `mls` = encrypted application message.
- The old v1 envelope (`text`) is recognized but **rejected** as a conversation:
  we do not show unencrypted messages as chat.
- Text limit: 4000 characters (soft UI limit); the rest goes through media.

### E2EE (MLS / OpenMLS)

- Every identity has its own MLS store (Ed25519 signature key + groups +
  KeyPackages); every conversation with a contact is its own MLS group.
- Ciphersuite: `MLS_128_DHKEMX25519_CHACHA20POLY1305_SHA256_Ed25519`
  (X25519 + ChaCha20-Poly1305 + Ed25519). A hybrid post-quantum suite
  (ML-KEM-768 + X25519) is planned - OpenMLS already supports it behind a
  feature flag that we still have to enable.
- Handshake: A sends `hello` with its KeyPackage, B answers with its own.
  The side with the smaller public key creates the group (deterministic, no
  race of two groups) and sends `welcome`, the other side joins.
- Messages written before the group exists wait as `Pending` and are encrypted
  after joining.
- MLS state is stored in the local database as a store snapshot (base64), so
  cryptography survives restarts.
- MVP limits: the mixnet stores nothing (both sides must be online), no key
  rotation for multiple devices. This is M1/M3 work.

### Identity and verification

- Main MLS key (Ed25519) + local keystore; eventually also secp256k1/Nostr for
  profile portability.
- `verified` is a **credential**, not a profile flag: an issuer (e.g.
  government/eIDAS) signs an attestation ("this key belongs to an adult
  citizen"), and the user discloses only the needed fields (selective
  disclosure).
- Without an issuer there is no verification. That is why the badge is shown
  as "in preparation", not as achieved.
- ID verification means processing personal data; it requires GDPR, an
  agreement with the issuer and a security review. We do not do it "the short
  way" in the client.

### Payments

- Non-custodial only: Lightning Network, the user's wallet via **Nostr Wallet
  Connect (NIP-47)** or LNURL; the app never holds funds.
- Barriers: regulation (VASP/KYC/AML when intermediating), taxes, app stores,
  payment error handling. Start with tips/invoices, not a "bank in the app".
- No fake balances in the UI.

## 4. Security and privacy - threat model

| Threat | Today | Target |
|---|---|---|
| network eavesdropping | Nym mixnet + MLS E2EE | + key rotation, groups |
| metadata (who, when) | Nym hides IP and route; time correlation possible | padding, delays, batching |
| phone theft | optional password encryption of the local DB | SQLCipher/Argon2id + system biometrics |
| impersonation | MLS authenticates the sender in a group | TOFU/QR with key fingerprint |
| spam/sybil | none | cost/allowlist, rate limits, blocking |
| malicious media | none | sandboxing, limits, client-side scanning |
| relay/mailbox provider | none | many choices, E2EE content, minimal metadata |
| law | no payments/verification | legal advice before shipping |

## 5. Roadmap

### M0 - cleanup (done)
- [x] project copy, git history preserved,
- [x] UI/network split; web without Nym (stub), native Nym,
- [x] local state (identities, contacts, messages) with persistence,
- [x] many identities and switching,
- [x] per-contact chat, delivery statuses,
- [x] contacts with a Nym address + QR of our own address,
- [x] 5-module shell + honest module statuses,
- [x] i18n (12+ languages),
- [x] 1:1 E2EE through MLS (OpenMLS): handshake through the mixnet,
- [x] services hub in Discover + themes and language choice,
- [x] self chat (notes) by default for every identity, no network,
- [x] chat: Markdown (no dependencies), emoji, file attachments (mixnet limit),
- [x] one binary database file (`souls.db`, `postcard`, versioned format),
- [x] architecture and protocol documentation.

### M1 - durability and trust
- [x] local DB encryption with a password (ChaCha20-Poly1305 + iterated HKDF),
- [x] export/import of conversations as one file (optionally encrypted),
- [x] unit tests for store/protocol; CI,
- [ ] QR with the MLS key fingerprint; TOFU and key-change warning,
- [ ] identity export/import (file + QR), backups UI.

### M2 - public identity (Nostr)
- secp256k1, `npub`/`nsec`, kind 0, NIP-05, publishing to chosen relays.
- Export profile to Nostr and import from Nostr; many identities without linking.
- Media: encrypted files on Blossom; only a pointer through the mixnet.

### M3 - offline and reliability
- Mailbox as a separate, replaceable process/node; store-and-forward.
- Outgoing queue with retry, delivery acknowledgements, idempotency.
- Protocol versioning, migrations, multi-device support.

### M4 - Spark (dating)
- Dating profile as a separate, optional layer over an identity.
- Discovery: (a) invite/QR, (b) opt-in directory on a relay, (c) client-side
  recommendations without uploading the whole database.
- Match = signed "yes" from both sides; chat through the mixnet; blocking/reporting.

### M5 - Communities
- Public feeds and groups (NIP-28/29 or MLS for E2EE groups).
- Community profiles, local/community moderation, no global censorship.
- E2EE media: encrypted files on Blossom, key through MLS.

### M6 - Wallet
- NWC (NIP-47) / LNURL; payments and tips; error states; no custody.
- Legal advice and a decision on scope (do we intermediate at all?).

### M7 - Verification
- Issuer and format choice (OpenID4VC/SD-JWT), ZKP/selective disclosure.
- Badge only after signature validation; privacy policy; GDPR.

### M8 - Mobile
- [x] Android build (arm64) with real device testing,
- [x] minimal permissions (camera/microphone requested on use, notifications on 13+; files via SAF, no storage permissions),
- [x] back button navigation,
- [ ] iOS, keystore/Keychain, background life, notifications (without leaking
  content), battery, foreground service for the mixnet.

## 6. Decisions that belong to you

1. **Verification:** which issuer? (mObywatel, eIDAS, our own partner) - without
   it the badge stays a design.
2. **Payments:** does the app only display invoices (no regulation) or does it
   intermediate (VASP/KYC)?
3. **Dating discovery:** invite-only (more private) or an opt-in directory
   (more convenient, more metadata)?
4. **Offline mailbox:** self-hosted for the community or a commercial service?
5. **License and model:** AGPL-3.0-or-later (as now) + donations/tips?
6. **App Store:** Apple/Google policies on crypto and content - plan B
   (APK/F-Droid).

## 7. What is deliberately missing (yet)

- real government-ID verification and payments,
- P2P audio/video calls (WebRTC + STUN/TURN plan in §8),
- guaranteed anonymity (the mixnet hides the route, not user mistakes),
- message storage for offline recipients (both sides must be online),
- E2EE for community media (1:1 chats and groups/channels already use MLS),
- multi-device sync.

## 8. Transport and mailbox plan

### Transport choice: mixnet vs P2P
- **Today:** Nym mixnet only. The contact address is a Nym address
  (`identity.encryption@gateway`), not an IP.
- **Why not plain P2P right away:** a direct connection needs a reachable
  address (IP:port), NAT traversal (STUN/TURN) and a socket kept in real time.
  The mixnet deliberately hides IPs, so P2P would reveal the peer's network
  address.
- **Plan:** a `Transport` layer with two implementations:
  1. `MixnetTransport` (exists),
  2. `DirectTransport` (LAN/self-hosted relay, optional, with an explicit
     "use direct connection" switch and an IP-exposure warning).
  Choice per conversation in settings; mixnet by default.

### Offline mailbox (store-and-forward)
- The mixnet stores nothing. Proposal: **a mailbox on a relay** (self-hosted
  or community): the sender deposits an encrypted envelope, the recipient
  fetches it when online.
- The envelope is already MLS-encrypted, so the relay sees only size and time.
- Presence: the recipient sends a short "I'm online" to the relay, the sender
  then delivers the backlog. No constant pinging (battery).

### Media and history
- Attachments are stored **binarily**; large ones on disk (`media/`) with a
  SHA-256 reference in the database. Base64 exists only while rendering.
- History: the last 40 messages are rendered, scrolling up loads more
  (pagination from memory - messages are already decrypted locally).
- Target: paging from the database instead of holding all history in RAM.

### Encryption at rest
- Implemented: optional user password + KDF (iterated HKDF-SHA256) + AEAD
  (ChaCha20-Poly1305) over the database body; the key lives only in the session.
- On desktop, optionally a key from Keychain/DPAPI/TPM as "app lock".
- Without a password the database is binary but **not encrypted** - we do not
  pretend otherwise.
