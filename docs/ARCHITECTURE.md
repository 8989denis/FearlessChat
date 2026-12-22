# SoulsChat — architektura i plan

Dokument opisuje docelowy kształt aplikacji, obecny stan oraz świadome kompromisy.
Aplikacja ma być **local-first**: dane i tożsamości żyją na urządzeniu użytkownika,
a komunikacja nie wymaga serwera, który trzeba utrzymywać.

> Zasada: **żadnej funkcji nie udajemy**. To, czego nie da się zrobić uczciwie
> (płatności, weryfikacja dowodem, anonimowość gwarantowana), jest opisane jako
> etap z dependencies prawnymi/technicznymi — nie jako działająca atrapa.

## 1. Mapa produktu

| Moduł | Rola | Transport / dane | Status |
|---|---|---|---|
| **Czaty** | prywatne rozmowy 1:1 | Nym mixnet (tekst), lokalna historia | MVP działa lokalnie; wysyłka przez Nym po połączeniu |
| **Kontakty / tożsamości** | wiele tożsamości, przełączanie, książka adresowa | lokalnie | MVP |
| **Iskra (randki)** | deck profili, dopasowania, czat | docelowo Nym + opt-in katalog | hub Odkrywaj: talia, polubienia, info; patrz roadmapa |
| **Społeczności** | publiczne profile, feedy, grupy | Nostr relays + Blossom (media) | hub Odkrywaj: opis kanałów; implementacja w toku |
| **Portfel** | płatności P2P (tipy, płatności) | Lightning (NWC/LNURL) | projekt; wymaga decyzji prawnych |
| **Weryfikacja** | plakietka „verified” | credentiale (OpenID4VC/SD-JWT) od issuera | projekt; wymaga partnera (np. mObywatel/eIDAS) |

## 2. Zasady techniczne

1. **Dane lokalne.** Każda tożsamość ma własny profil, kontakty i historię rozmów.
   Wszystko jest w **jednym binarnym pliku bazy** `souls.db` (nagłówek `SCDB`
   + wersja formatu + `postcard`), zapisywanym atomowo. Docelowo szyfrowanie
   całości (Argon2id + AEAD); dziś plik nie jest szyfrowany hasłem.
   Zmiana layoutu danych podnosi `FORMAT_VERSION`; niezgodna baza nie jest
   nadpisywana, tylko odkładana jako `souls.db.corrupt` (migracje w M1).
   Wyjątki poza kontrolą aplikacji: klient Nym trzyma własne poświadczenia
   w podkatalogu `nym-client`, a uszkodzona baza jest odkładana jako
   `souls.db.corrupt` zamiast być nadpisana.
2. **Otwarte protokoły.** Tożsamość publiczna = para kluczy (Nostr/secp256k1),
   profil = NIP-01 kind 0, przenoszalny przez `npub`/`nsec` lub eksport/import.
   Prywatne rozmowy nie idą przez publiczne relaye — idą przez mixnet.
3. **Mixnet to nie magazyn.** Nym nie ma store-and-forward. Wiadomość do offline
   odbiorcy wymaga **skrzynki** (mailbox) na zawsze dostępnym węźle — najlepiej
   self-hosted/community, nigdy centralnym dla całej sieci. Do czasu jej powstania
   wiadomość czeka w kolejce nadawcy i jest wysyłana po połączeniu.
4. **Media poza mixnetem.** Mixnet ma małą przepustowość i duże opóźnienia.
   Zdjęcia/pliki: szyfrowane po stronie klienta, trzymane na Blossom/IPFS lub
   wysyłane bezpośrednio (WebRTC) — przez mixnet leci tylko link/hash + klucz.
5. **Bez serwera, ale nie bez infrastruktury.** „Brak serwera” oznacza brak
   własnego backendu aplikacji. Zostają: węzły mixnetu, relaye Nostr, ewentualna
   skrzynka offline — wybierane przez użytkownika, wymienne.
6. **Wiele tożsamości = wiele osobowości.** Każda tożsamość ma osobne kontakty,
   historię i profil; można je łączyć z jednym urządzeniem (lokalny keystore).
   Domyślnie brak łączenia tożsamości (unlinkability).

## 3. Warstwy

```
┌──────────────────────────────────────────────────────────┐
│ Dioxus 0.7 UI (desktop WebView / Android / web preview)  │
├──────────────────────────────────────────────────────────┤
│ views/            Czaty, Kontakty, Iskra, Społeczności,   │
│                   Portfel, Profil/Ustawienia              │
├──────────────────────────────────────────────────────────┤
│ state.rs          sygnały globalne: sesja, status sieci,  │
│                   aktywna tożsamość, czaty                │
│ store.rs          AppState: identities/contacts/messages  │
│                   + load/save (native: souls.db, web: LS) │
├──────────────────────────────────────────────────────────┤
│ crypto.rs         MLS (OpenMLS): klucze, grupy, E2EE      │
│ messaging.rs      handshake hello/welcome/mls, kolejka    │
│ network.rs        NymClient (natywnie) / stub (web)       │
│                   binarna koperta, statusy                │
├──────────────────────────────────────────────────────────┤
│ platforma         katalog danych (directories), klucze    │
└──────────────────────────────────────────────────────────┘
```

### Koperta wiadomości (v2)

Koperta jest binarna (`postcard`), bez JSON:
`v: u8`, `kind: u8` (1 hello / 2 welcome / 3 mls), `from: String`
(adres Nym nadawcy), `name: String`, `ts: i64`, `payload: Vec<u8>`
(KeyPackage / Welcome / wiadomość MLS).

- `from` to tylko adres zwrotny Nym. **Tożsamość uwierzytelnia MLS** (podpis
  klucza z credentialu), a nie koperta.
- Obce lub nieznane dane są ignorowane; nie ma już akceptacji starego formatu.
- `hello` = nasz KeyPackage, `welcome` = zaproszenie do grupy MLS,
  `mls` = zaszyfrowana wiadomość aplikacyjna.
- Stara koperta v1 (`text`) jest rozpoznawana, ale **odrzucana** jako rozmowa:
  nie pokazujemy niezaszyfrowanych wiadomości jako czatu.
- Limit tekstu: 4000 znaków (miękki limit UI); reszta przez media.

### E2EE (MLS / OpenMLS)

- Każda tożsamość ma własny magazyn MLS (klucz podpisujący Ed25519 + grupy +
  KeyPackages); każda rozmowa z kontaktem to osobna grupa MLS.
- Ciphersuite: `MLS_128_DHKEMX25519_CHACHA20POLY1305_SHA256_Ed25519`
  (X25519 + ChaCha20-Poly1305 + Ed25519).
- Handshake: A wysyła `hello` ze swoim KeyPackage, B odpowiada swoim.
  Grupę tworzy strona z mniejszym kluczem publicznym (deterministyczne,
  brak wyścigu dwóch grup), wysyła `welcome`, druga strona dołącza.
- Wiadomości napisane przed ustanowieniem grupy czekają jako `Pending`
  i są szyfrowane po dołączeniu.
- Stan MLS jest zapisany w lokalnym pliku jako migawka magazynu (base64),
  więc kryptografia odtwarza się po restarcie.
- Ograniczenia MVP: mixnet nie przechowuje wiadomości (obie strony muszą być
  online), brak rotacji kluczy przy wielu urządzeniach, lokalna baza nie jest
  jeszcze szyfrowana hasłem. To etapy M1/M3.

### Tożsamość i weryfikacja

- Klucz główny MLS (Ed25519) + lokalny keystore; docelowo także secp256k1/Nostr
  dla przenośności profilu.
- `verified` to **credential**, nie flaga w profilu: issuer (np. rządowy/eIDAS)
  podpisuje atestację („ten klucz należy do osoby pełnoletniej, obywatel PL”),
  użytkownik ujawnia tylko potrzebne pola (selective disclosure).
- Bez issuera nie ma weryfikacji. Dlatego w UI plakietka jest opisana jako
  „w przygotowaniu”, a nie pokazywana jako osiągnięta.
- Weryfikacja dowodu = przetwarzanie danych osobowych; wymaga RODO, umowy
  z issuerem i testu bezpieczeństwa. Nie robimy tego „na skróty” w kliencie.

### Płatności

- Tylko non-custodial: Lightning Network, portfel użytkownika przez **Nostr Wallet
  Connect (NIP-47)** lub LNURL; aplikacja nigdy nie trzyma środków.
- Bariery: regulacje (VASP/KYC/AML przy pośrednictwie), podatki, App Store,
  obsługa błędów płatności. Start: tipy/invoice, nie „bank w aplikacji”.
- Żadnych fałszywych sald w UI.

## 4. Bezpieczeństwo i prywatność — model zagrożeń

| Zagrożenie | Dziś | Docelowo |
|---|---|---|
| podsłuch sieci | Nym mixnet + E2EE MLS (1:1) | + rotacja kluczy, grupy |
| metadata (kto, kiedy) | Nym ukrywa IP i trasę; korelacja czasowa możliwa | padding, opóźnienia, batche |
| kradzież telefonu | brak szyfrowania lokalnego pliku | SQLCipher/Argon2id + biometria systemowa |
| podszycie się | MLS uwierzytelnia nadawcę w grupie | TOFU/QR z fingerprintem klucza |
| spam/sybil | brak | koszt/allowlista, rate limit, blokady |
| złośliwe media | brak obsługi | sandbox, limity, skanowanie po stronie klienta |
| dostawca relay/skrzynki | brak | wybór wielu, treść E2EE, minimalne metadane |
| prawo | brak płatności/weryfikacji | konsultacja prawna przed wdrożeniem |

## 5. Roadmapa

### M0 — porządki (ten etap)
- [x] kopia projektu, zachowanie historii git,
- [x] rozdzielenie UI i sieci; web bez Nym (stub), natywnie Nym,
- [x] lokalny stan (tożsamości, kontakty, wiadomości) z zapisem,
- [x] wiele tożsamości i przełączanie,
- [x] czat per kontakt (koniec globalnych wiadomości), statusy wysyłki,
- [x] kontakty z adresem Nym + QR własnego adresu,
- [x] shell 5 modułów + uczciwe statusy modułów,
- [x] i18n PL/EN dla nowych ekranów,
- [x] E2EE 1:1 przez MLS (OpenMLS): handshake przez mixnet, szyfrowanie wiadomości,
- [x] hub usług w Odkrywaj (kontekstowy dolny pasek) + motywy (6) i wybór języka,
- [x] rozmowa ze sobą (notatki) domyślnie dla każdej tożsamości, bez sieci,
- [x] czat: Markdown (bez zależności), emoji, załączniki plikowe (limit mixnetu),
- [x] jeden binarny plik bazy (`souls.db`, `postcard`, wersjonowany format),
- [x] dokumentacja architektury i protokołu.

### M1 — trwałość i zaufanie
- SQLite (rusqlite) + migracje; szyfrowanie lokalne (Argon2id + ChaCha20-Poly1305).
- QR z fingerprintem klucza MLS; TOFU i ostrzeżenie o zmianie klucza.
- Eksport/import tożsamości (plik + QR), kopie zapasowe.
- Testy jednostkowe store/protokołu; CI.

### M2 — tożsamość publiczna (Nostr)
- secp256k1, `npub`/`nsec`, kind 0, NIP-05, publikacja na wybranych relayach.
- Eksport profilu do Nostr i import z Nostr; wiele tożsamości bez łączenia.
- Media: szyfrowane pliki na Blossom; przez mixnet tylko wskaźnik.

### M3 — offline i niezawodność
- Skrzynka (mailbox) jako osobny, wymienny proces/węzeł; store-and-forward.
- Kolejka wychodząca z retry, potwierdzenia dostarczenia, idempotencja.
- Wersjonowanie protokołu, migracje, obsługa wielu urządzeń.

### M4 — Iskra (randki)
- Profil randkowy jako osobna, opcjonalna warstwa nad tożsamością.
- Odkrywanie: (a) invite/QR, (b) opt-in katalog na relayu, (c) rekomendacje
  po stronie klienta bez wysyłania całej bazy.
- Dopasowanie = podpisane „tak” obu stron; czat przez mixnet; blokady/report.

### M5 — Społeczności
- Publiczne feedy i grupy (NIP-28/29 lub MLS dla E2EE grup).
- Profile społeczności, moderacja lokalna/community, brak globalnej cenzury.
- Media E2EE: szyfrowane pliki na Blossom, klucz przez MLS.

### M6 — Portfel
- NWC (NIP-47) / LNURL; płatności i tipy; stany błędów; brak custody.
- Konsultacja prawna i decyzja o zakresie (czy w ogóle pośredniczymy).

### M7 — Weryfikacja
- Wybór issuera i formatu (OpenID4VC/SD-JWT), ZKP/selective disclosure.
- Plakietka tylko po walidacji podpisu; polityka prywatności; RODO.

### M8 — Mobile
- Android (cargo-ndk), iOS, keystore/Keychain, życie w tle, powiadomienia
  (bez wycieku treści), bateria, ograniczenia systemowe dla mixnetu.

## 6. Decyzje, które należą do Ciebie

1. **Weryfikacja:** który issuer? (mObywatel, eIDAS, własny partner) — bez tego
   plakietka pozostaje projektem.
2. **Płatności:** czy aplikacja tylko wyświetla invoice (brak regulacji), czy
   pośredniczy (VASP/KYC)?
3. **Odkrywanie w randkach:** invite-only (prywatniej) czy opt-in katalog
   (wygodniej, więcej metadanych)?
4. **Skrzynka offline:** self-hosted dla społeczności czy komercyjna usługa?
5. **Licencja i model:** AGPL (jak teraz) + darowizny/tipy?
6. **App Store:** polityka Apple/Google wobec krypto i treści — plan B (APK/F-Droid).

## 7. Czego świadomie nie ma (jeszcze)

- prawdziwej weryfikacji dowodem i płatności,
- rozmów audio/wideo P2P (plan WebRTC + STUN/TURN w §8),
- gwarantowanej anonimowości (mixnet chroni trasę, nie błędy użytkownika),
- przechowywania wiadomości dla offline (obie strony muszą być online),
- szyfrowania lokalnej bazy hasłem (plan M1),
- E2EE mediów i grup społeczności (czaty 1:1 i grupy/kanały są już przez MLS),
- synchronizacji wielu urządzeń.

## 8. Plan transportu i skrzynki (po feedbacku użytkownika)

### Wybór transportu: mixnet vs P2P
- **Dziś:** tylko Nym mixnet. Adres tożsamości to adres Nym (`nymt1…`), nie IP.
- **Dlaczego nie „zwykłe P2P” od razu:** bezpośrednie połączenie wymaga
  osiągalnego adresu (IP:port), przejścia przez NAT (STUN/TURN) i utrzymania
  gniazda w czasie rzeczywistym. Mixnet celowo ukrywa IP, więc P2P ujawniałby
  adres sieciowy rozmówcy.
- **Plan:** warstwa `Transport` z dwiema implementacjami:
  1. `MixnetTransport` (jest),
  2. `DirectTransport` (LAN/self-hosted relay, opcjonalny, wyraźny przełącznik
     „użyj bezpośredniego połączenia” z ostrzeżeniem o ujawnieniu IP).
  Wybór per rozmowa w ustawieniach; domyślnie mixnet.

### Skrzynka offline (store-and-forward)
- Mixnet nie przechowuje wiadomości. Propozycja: **skrzynka na relayu**
  (self-hosted lub społecznościowym): nadawca składa zaszyfrowaną kopertę,
  odbiorca pobiera ją przy połączeniu.
- Koperta jest już zaszyfrowana MLS, więc relay widzi tylko rozmiar i czas.
- Presence: odbiorca wysyła krótki „jestem online” do relayu, nadawca wysyła
  wtedy zaległą pocztę. Bez ciągłego pingu (bateria).

### Media i historia
- Załączniki są już przechowywane **binarnie** w bazie (`Vec<u8>`), nie jako
  JSON/base64. Base64 powstaje tylko na czas wyświetlenia w dymku.
- Historia: render ostatnich 40 wiadomości + „Pokaż starsze” (jak Matrix).
  Wiadomości są już odszyfrowane lokalnie, więc „doczytywanie” to tylko
  tanie wycinanie z pamięci, nie ponowne deszyfrowanie.
- Docelowo: stronicowanie z bazy zamiast trzymania całej historii w RAM.

### Szyfrowanie w spoczynku
- Plan M1: hasło użytkownika + KDF (Argon2id) + AEAD (XChaCha20-Poly1305)
  na pliku bazy; klucz trzymany tylko w pamięci sesji.
- Na desktopie opcjonalnie klucz z Keychain/DPAPI/TPM jako „app lock”.
- Do tego czasu baza jest binarna, ale **niezaszyfrowana** – nie udajemy inaczej.
