# FearlessChat — funkcje i jak działa

Krótki opis tego, co aplikacja ma dziś i jak przepływają dane. Szczegóły techniczne: [ARCHITECTURE.md](ARCHITECTURE.md), [CODE_MAP.md](CODE_MAP.md), model zagrożeń: [threat-model.md](threat-model.md).

## Co mamy (funkcje)

### Tożsamość i kontakty
- Wiele tożsamości lokalnych (przełączanie w Me).
- Brak kont/telefonu/e-maila — tożsamość to klucz na urządzeniu.
- Dodawanie kontaktu przez adres Nym lub QR (`souls://chat/<adres>`).
- Weryfikacja bezpieczeństwa (fingerprint/safety number), kontakt zaufany.

### Czaty i wiadomości
- Czaty 1:1.
- Grupy MLS (wspólny klucz grupowy, jeden szyfrogram do członków).
- Kanały (tylko właściciel publikuje).
- Status dostarczenia, odpowiedź/cytat, edycja, usuwanie.
- Notatki do siebie (self chat, bez sieci).
- Załączniki: obrazy, GIF, wideo, audio, pliki; podgląd tekstu/JSON.
- Podgląd pełnoekranowy mediów (zoom, eksport klatki).
- Relacje/stories (tekst lub foto/wideo, TTL).
- Ankiety (polls) w czacie.
- Reakcje/pinezki/forward (zależnie od widoku; patrz issues/roadmap dla braków).

### Prywatność i bezpieczeństwo
- Szyfrowanie end-to-end: MLS (OpenMLS).
- Transport anonimowy: Nym mixnet (Sphinx).
- Local-first: dane i historia na urządzeniu.
- Opcjonalne szyfrowanie bazy hasłem (ChaCha20-Poly1305 + HKDF-SHA256).
- Blokada aplikacji PIN-em (sprawdzanie pełnej długości PIN + limit prób).
- Tryb bezpiecznego ekranu (FLAG_SECURE na Androidzie).
- Brak telemetrii/analityki/trackerów.

### Media i wydajność
- Duże media przechowywane poza bazą jako pliki (referencja SHA-256 w DB).
- Kompresja obrazów w osobnym workerze WASM (Rust): AVIF (małe/średnie), WebP lossless, JPEG fallback.
- Chunkowanie payloadów pod limit pakietu mixnet (~32 KB, dane 24 KB).

### UX / platformy
- Desktop, Android, Web (Dioxus 0.7).
- Motywy, akcent, rozmiar czcionki (px), tapeta czatu.
- Eksport/import bazy.
- Android: minimalne uprawnienia (kamera/mikrofon/powiadomienia; pliki przez SAF).

## Jak działa (skrót)

1. **Tożsamość**: urządzenie tworzy tożsamość MLS i publikuje key package.
2. **Kontakt**: dodajesz adres Nym/QR.
3. **Handshake**: MLS ustala wspólny sekret (Welcome/handshake).
4. **Wysyłka**: wiadomość jest szyfrowana (MLS) i wysyłana przez Nym mixnet jako envelope.
5. **Odbiór**: envelope jest dekodowany, treść odszyfrowana, stan zapisany lokalnie.
6. **Zapis**: `State` (model) → `store.rs` (Postcard) → `souls.db` (+ `media/` dla dużych załączników).

## Ograniczenia / rzeczy w roadmapie

Otwarte zadania są w Issues (np. potwierdzenia odczytu, reakcje, przypięcia, wyciszanie, znikające wiadomości, backupy, multi-device sync, połączenia audio/video, push Android, link previews, blokowanie/zgłoszenia). Zobacz: `gh issue list --state open`.
