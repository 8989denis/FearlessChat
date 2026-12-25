locale-name = Polski
settings = Ustawienia

profile = Profil
    .avatar = Zdjęcie profilowe
    .avatar-change = Zmień zdjęcie profilowe
    .avatar-remove = Usuń zdjęcie profilowe
    .status-online = Aktywny teraz

chat-last-seen = { $minutes ->
    [0] Aktywny/a przed chwilą
    [1] Aktywny/a minutę temu
    [few] Aktywny/a { $minutes } minuty temu
   *[other] Aktywny/a { $minutes } minut temu
}

copy = Skopiuj
copied = Skopiowano

account = Konto
appearance = Wygląd

# --- nawigacja ---
nav-chats = Czaty
nav-contacts = Kontakty
nav-discover = Odkrywaj
nav-communities = Społeczności
nav-me = Ja

# --- wspólne ---
common-cancel = Anuluj
common-save = Zapisz
common-back = Wróć

# --- pierwsze uruchomienie ---
onboarding-badge = Prywatnie. Bez serwera. Za darmo.
onboarding-title = Twoja tożsamość należy do Ciebie
onboarding-sub = FearlessChat to lokalny komunikator: dane zostają na tym urządzeniu, a rozmowy idą przez mixnet Nym. Utwórz pierwszą tożsamość, żeby zacząć.
onboarding-name = Jak mamy Cię nazywać?
onboarding-name-ph = np. Alex
onboarding-create = Utwórz tożsamość
onboarding-note = Bez e-maila, numeru telefonu i hasła. Możesz mieć wiele tożsamości i przełączać się między nimi.

# --- czaty ---
chats-title = Czaty
chats-empty-title = Cisza…
chats-empty-body = Nie masz jeszcze żadnej rozmowy. Dodaj kontakt, podając jego adres Nym — swój znajdziesz w zakładce Kontakty.
chats-add = Dodaj kontakt
chats-you-prefix = Ty:

# --- rozmowa ---
chat-private = Prywatny czat przez mixnet
chat-preview-mode = Podgląd bez mixnetu
chat-placeholder = Napisz wiadomość…
chat-send = Wyślij
chat-voice = Głosówka
chat-record-stop = Zakończ nagrywanie
chat-empty = To początek waszej rozmowy. Napisz coś miłego.
chat-delivery-pending = wysyłanie…
chat-delivery-sent = wysłano do mixnetu
chat-delivery-failed = błąd wysyłki
chat-delivery-local = tylko lokalnie (podgląd)

# --- kontakty ---
contacts-title = Kontakty
contacts-your-address = Twój adres Nym
contacts-your-address-hint = Udostępnij ten adres lub kod QR osobie, z którą chcesz rozmawiać. Adres należy do tego urządzenia, nie do konta w chmurze.
contacts-address-loading = Adres pojawi się po połączeniu z mixnetem.
contacts-copy-address = Kopiuj adres
contacts-list-title = Twoje kontakty
contacts-empty = Brak kontaktów w tej tożsamości. Dodaj kogoś po adresie Nym albo poproś o zeskanowanie Twojego kodu QR.
contacts-add = Dodaj kontakt
contacts-delete = Usuń kontakt
contacts-note = Notatka

contact-add-title = Nowy kontakt
contact-name = Imię lub nazwa
contact-name-ph = np. Ola
contact-address = Adres Nym lub zaproszenie
contact-address-ph = souls://chat/… albo sam adres
contact-address-hint = Zaproszenie możesz wkleić w całości — aplikacja wytnie adres.
contact-note-ph = Notatka (opcjonalnie)
contact-err-invalid = To nie wygląda na poprawny adres Nym.
contact-err-duplicate = Taki kontakt już jest w tej tożsamości.

# --- odkrywaj / Iskra ---
discover-title = Odkrywaj
discover-badge = Moduł randek • podgląd
discover-demo-title = Randki bez centralnego serwera
discover-demo-body = Poniżej działający podgląd talii z profilami demonstracyjnymi. W pełnej wersji profile randkowe są opcjonalną warstwą nad tożsamością, a dopasowania i czat działają przez mixnet.
discover-like = Polub
discover-pass = Pomiń
discover-liked-note = Zapisano polubienie (demo). Dopasowania i czat pojawią się po włączeniu modułu.
discover-end-title = Na razie to wszystko
discover-end-body = To był podgląd talii. W prawdziwym module profiles pochodzą od ludzi, którzy świadomie udostępnili swoją kartę.
discover-again = Od nowa
discover-progress = Profil { $current } z { $total }

# --- społeczności ---
communities-title = Społeczności
communities-status = W projektowaniu
communities-lead = Publiczna część FearlessChat oparta na otwartych protokołach — bez serwera, który trzeba utrzymywać.
communities-nostr-title = Przenośny profil (Nostr)
communities-nostr-body = Twoja tożsamość to para kluczy. Profil, obserwujący i wpisy możesz zabrać ze sobą do dowolnej aplikacji obsługującej Nostr — także stąd, bez pytania o zgodę.
communities-groups-title = Grupy i kanały
communities-groups-body = Społeczności moderowane lokalnie przez uczestników, z szyfrowaniem end-to-end dla rozmów prywatnych. Bez globalnego cenzora i bez jednego punktu awarii.
communities-media-title = Media
communities-media-body = Zdjęcia i pliki nie mieszczą się w mixnecie. Będą szyfrowane na urządzeniu i trzymane poza nim — przez mixnet przejdzie tylko wskaźnik i klucz.
communities-note = Dokładny zakres i kolejność prac opisuje docs/ARCHITECTURE.md.

# --- portfel ---
wallet-title = Portfel
wallet-status = W projektowaniu
wallet-lead = Płatności P2P bez pośrednika — planowane jako non-custodial Lightning (Nostr Wallet Connect / LNURL). Aplikacja nigdy nie przechowuje Twoich środków.
wallet-lightning-title = Płatności i tipy
wallet-lightning-body = Płacenie i przyjmowanie płatności przez Twój własny portfel Lightning. Bez salda w FearlessChat, bez blokowania środków.
wallet-legal-title = Zanim to włączy się na poważnie
wallet-legal-body = Pośrednictwo w płatnościach to obowiązki regulacyjne (KYC/AML), podatki i zasady sklepów z aplikacjami. Najpierw decyzja prawna, potem kod — żadnych atrap salda.
wallet-note = Szczegóły i otwarte decyzje: docs/ARCHITECTURE.md, sekcja „Płatności”.
wallet-row = Portfel
wallet-row-sub = Płatności P2P — wkrótce

# --- ja / profil ---
me-title = Ja
me-identity = Twoja tożsamość
me-identities = Tożsamości
me-add-identity = Dodaj tożsamość
me-edit = Edytuj profil
me-name = Imię lub nazwa
me-bio = O sobie
me-bio-ph = Kilka słów o sobie (opcjonalnie)
me-save = Zapisz profil
me-saved = Zapisano
me-verified = Zweryfikowana
me-not-verified = Niezweryfikowana
me-verification-title = Weryfikacja tożsamości
me-verification-status = W przygotowaniu
me-verification-body = Plakietka „verified” pojawi się tylko po sprawdzeniu dowodu przez zaufanego wystawcę (np. mObywatel / eIDAS) i będzie podpisana kryptograficznie. Sam wpis w profilu niczego nie potwierdza, więc na razie jej nie pokazujemy.
me-network = Połączenie
me-address-none = Adres Nym jeszcze nie jest gotowy.
me-local-title = Twoje dane zostają tutaj
me-local-body = Tożsamości, kontakty i historia rozmów są zapisane tylko na tym urządzeniu. Nie ma serwera FearlessChat, konta w chmurze ani kopii poza Twoją kontrolą.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + Nym mixnet

# --- dodawanie tożsamości ---
identity-add-title = Nowa tożsamość
identity-name-ph = np. Alex — prywatnie
identity-create = Utwórz tożsamość

qr-error = Nie udało się wygenerować kodu QR.

# --- status sieci ---
net-starting = Uruchamianie…
net-connecting = Łączenie…
net-ready = Połączono
net-error = Rozłączono
net-preview = Podgląd

# --- dni ---
day-today = Dzisiaj
day-yesterday = Wczoraj

# --- modal / czat ---
modal-close = Zamknij
chat-not-found = Nie znaleziono rozmowy
contacts-delete-confirm = Usunąć kontakt „{ $name }” razem z jego historią rozmów? Tej operacji nie można cofnąć.

# --- E2EE / MLS ---
e2ee-ready = Szyfrowane end-to-end (MLS)
e2ee-waiting = Oczekiwanie na drugą stronę — wiadomości poczekają.
e2ee-retry = Ponów

# --- hub usług / odkrywaj ---
discover-hub-lead = Włącz usługi, które chcesz mieć pod ręką. Pasek na dole zmieni się razem z nimi.
service-dating = Randki
service-dating-desc = Talia profili, polubienia i dopasowania. Opcjonalna warstwa nad Twoją tożsamością.
service-social = Społeczności
service-social-desc = Publiczne profile, wpisy i grupy na otwartych protokołach (Nostr / MLS).
service-auctions = Aukcje
service-inpost = InPost
service-auctions-desc = Kupno i sprzedaż bez pośrednika. Moduł w przygotowaniu.
service-inpost-desc = Przesyłki i paczkomaty. Usługa zewnętrzna planowana.
service-ready = Dostępne
service-soon = Wkrótce
service-open = Otwórz
service-enable = Włącz
service-back = Wróć do usług
service-planned-title = W przygotowaniu
service-planned-body = Ten moduł nie ma jeszcze działającej funkcji. Zamiast atrapy pokazujemy plan i docs/ARCHITECTURE.md.
service-about-title = O module
service-about-body = Zakres i kolejność prac: docs/ARCHITECTURE.md w repozytorium.

svc-dating-deck = Talia
svc-dating-liked = Polubione
svc-about = Info
svc-social-feed = Kanały
svc-auctions-screen = Aukcje
svc-inpost-screen = Paczki
discover-liked-empty = Jeszcze nic nie polubiłeś/aś.

# --- ja / ustawienia ---
me-settings-sub = Tożsamości, motyw, język i prywatność.
me-identities-hint = Kliknij tożsamość, żeby ją edytować. Przytrzymaj, żeby ją przełączyć.
me-theme = Motyw
me-material = Materiał powierzchni
me-material-hint = Wygląd kart, dymków i paska nawigacji.
material-default = Domyślny
material-matte = Matowy
material-glass = Liquid glass
me-language = Język
me-language-hint = Brakujące tłumaczenia w danym języku są uzupełniane angielskimi.
identity-edit-title = Edytuj tożsamość

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- czat: rozszerzenia ---
chat-self-sub = Notatki tylko na tym urządzeniu
chat-self-banner = To rozmowa ze sobą — nic nie opuszcza tego urządzenia.
chat-emoji = Emoji
chat-attach = Załącz plik
chat-file-too-big = Plik jest za duży (limit 32 KB przez mixnet).
chat-file-open = Otwórz

service-disable = Wyłącz

chat-wallpaper = Tło czatu
wall-default = Domyślne
wall-aurora = Aurora
wall-dusk = Zmierzch
wall-mint = Mięta
wall-rose = Róż
wall-amber = Bursztyn

me-stats = Rozmowy na tym urządzeniu
me-updates = Aktualizacje
update-current = Zainstalowana wersja: {$version}
update-check = Sprawdź aktualizacje
update-checking = Sprawdzam aktualizacje…
update-available = Dostępna jest wersja {$version}.
update-ready = Pobrano i zweryfikowano. Zainstalować i uruchomić ponownie?
update-restart = Zainstaluj i uruchom ponownie
update-latest = Masz najnowszą wersję.
update-error = Nie udało się sprawdzić lub pobrać aktualizacji.
me-stats-hint = Rozmiar obejmuje treść wiadomości i załączników zapisanych w lokalnej bazie.
me-stats-line = { $count ->
    [one] { $count } wiadomość • { $size }
    [few] { $count } wiadomości • { $size }
   *[other] { $count } wiadomości • { $size }
}

# --- ustawienia w sekcjach ---
settings-account = Konto
settings-appearance = Wygląd
settings-language = Język
settings-privacy = Prywatność i bezpieczeństwo
settings-accessibility = Dostępność
settings-data = Dane
me-accent = Kolor akcentu
me-accent-hint = Zmienia kolor przycisków, plakietek i gradientów we wszystkich motywach.
me-accent-default = Domyślny kolor motywu
me-reset = Resetuj

# --- czaty: filtry i sekcje ---
chats-filter-all = Wszystkie
chats-filter-unread = Nieprzeczytane
chats-filter-people = Osoby
chats-filter-empty = Nic nie pasuje do filtra.
chats-section-notes = Notatki
chats-section-people = Osoby
chats-self-tag = Ty

# --- tło czatu ---
wall-custom = Własny kolor

# --- Iskra: talia i poznawanie ---
discover-block = Zablokuj
discover-swipe-hint = Przeciągnij kartę w lewo albo w prawo.
people-meet-title = Poznawanie ludzi
people-meet-body = Losowe rozmowy (jak Omegle) wymagają punktu spotkania, w którym dwie osoby online mogą się odnaleźć. Plan: lobby na otwartym relayu + sygnalizacja przez mixnet, a audio/wideo bezpośrednio P2P (WebRTC).
people-block-title = Blokady
people-block-body = Zablokowana osoba nie wraca w talii ani w rozmowach. Blokada działa po tożsamości, a w przyszłości po zweryfikowanym dowodzie.
people-block-tag = blokada • tożsamość
people-note = Dokładny plan: docs/ARCHITECTURE.md.

# --- wszystko w ustawieniach ---
settings-all = Wszystko
settings-all-hint = Wszystkie ustawienia w jednym miejscu. Kliknij zakładkę powyżej, by zawęzić.

# --- tożsamość: nazwisko i usuwanie ---
me-surname = Nazwisko
me-identity-delete = Usuń tożsamość
me-identity-delete-confirm = Usunąć tożsamość „{ $name }”? Znikną jej kontakty, klucze i cała historia rozmów. Tej operacji nie można cofnąć.

# --- dane wrażliwe ---
me-sensitive = Dane wrażliwe
me-sensitive-local = tylko lokalnie
me-sensitive-hint = Trzymane wyłącznie w bazie na tym urządzeniu (bez wysyłania do sieci). Nie wpisuj numeru CVV ani PIN-u.
me-sensitive-empty = Brak zapisanych danych.
me-sensitive-label = Etykieta (np. Dowód osobisty)
me-sensitive-value = Wartość
me-sensitive-add = Zapisz lokalnie

# --- przełączniki prywatności ---
me-controls = Kontrola
me-accessibility = Dostępność
a11y-enter-sends = Enter wysyła wiadomość
a11y-enter-sends-hint = Gdy wyłączone, Enter robi nową linię (Shift+Enter zawsze).
a11y-read-aloud = Czytaj wiadomości na głos
a11y-read-message = Czytaj na głos
a11y-read-aloud-hint = Nowe wiadomości są wypowiadane przez syntezę mowy systemu.
a11y-high-contrast = Wysoki kontrast
a11y-high-contrast-hint = Mocniejsze kolory i obramowania.
a11y-large-targets = Większe przyciski
a11y-large-targets-hint = Większe cele dotykowe dla osób z ograniczeniami ruchu.
a11y-secure-screen = Blokuj zrzuty ekranu
a11y-secure-screen-hint = Ukrywa treść na zrzutach i w podglądzie ostatnich aplikacji (FLAG_SECURE). Zadziała po powrocie do aplikacji.
a11y-notifications = Powiadomienia
a11y-notifications-hint = Pokazuje powiadomienie systemowe, gdy wiadomość przyjdzie, a aplikacja jest w tle.
notify-test = Wyślij powiadomienie testowe
privacy-block-gifs = Blokuj GIF-y od obcych
privacy-block-gifs-hint = GIF-y od osób spoza Twoich kontaktów pokażą się jako zwykły link (ochrona przed atakami przez media).
privacy-reduce-motion = Ogranicz animacje
privacy-reduce-motion-hint = Wyłącza animacje i przejścia — oszczędza baterię na słabszych urządzeniach.
privacy-compact = Kompaktowy układ
privacy-compact-hint = Mniejsze odstępy, więcej treści na ekranie.

# --- panel bezpieczeństwa ---
me-security = Bezpieczeństwo
me-security-e2ee = Szyfrowanie wiadomości
me-security-mls = klucze tylko na urządzeniach
me-security-ciphersuite = Zestaw szyfrów
me-security-transport = Transport
me-security-groups = Gotowe szyfrowane rozmowy
me-security-local = Baza lokalna
me-security-local-value = plik binarny na urządzeniu, opcjonalnie szyfrowany hasłem
me-security-note = Status liczy się z bieżących danych. Szyfrowanie end-to-end chroni treść w drodze; szyfrowanie pliku bazy hasłem to kolejny etap.

# --- historie (stories) ---
story-yours = Twoja historia
story-new-title = Nowa historia
story-body = Treść
story-body-ph = Co chcesz pokazać na chwilę?
story-ttl = Widoczna przez
story-ttl-15m = 15 min
story-ttl-1h = 1 godz.
story-ttl-6h = 6 godz.
story-ttl-24h = 24 godz.
story-ttl-48h = 48 godz.
story-ttl-7d = 7 dni
story-publish = Opublikuj
story-expired = wygasła
story-expires-in = Wygasa za { $time }
common-delete = Usuń
common-close = Zamknij

# --- czaty: grupy ---
chats-section-groups = Grupy
chats-groups-hint = Każda rozmowa z ustanowionym MLS jest grupą kryptograficzną. Grupy wieloosobowe: w planach.

# --- czat: media i tło ---
chat-wall-too-big = Plik tła jest za duży (limit 2 MB).
chat-media-expand = Powiększ
wall-media = Tło z pliku
wall-pick-image = Obraz
wall-pick-video = Film
wall-clear = Usuń tło

# --- połączenia ---
call-audio = Połączenie audio
call-video = Połączenie wideo
call-preview-ok = Kamera i mikrofon działają.
call-preview-err = Nie udało się uruchomić kamery/mikrofonu: { $error }
call-preview-wait = Uruchamiam podgląd...
call-note = To podgląd lokalny. Połączenie P2P z rozmówcą wymaga sygnalizacji WebRTC i jest w przygotowaniu.

# --- portfel: karty ---
wallet-add-card = Dodaj kartę
wallet-card-default = Moja karta
wallet-cards-empty = Nie masz jeszcze zapisanych kart.
wallet-card-label = Etykieta
wallet-card-number = Numer karty
wallet-card-expiry = Ważna do (MM/RR)
wallet-card-save = Zapisz kartę

# --- blog i news ---
service-blog = Blog
service-blog-desc = Wpisy o prywatności, funkcjach i kierunku rozwoju aplikacji.
service-news = News
service-news-desc = Krótkie wieści z projektu, sieci i świata bezpieczeństwa.
svc-blog-posts = Wpisy
svc-news-feed = Wiadomości
service-demo-note = Treści demonstracyjne — pokazują układ. Prawdziwy kanał treści pojawi się z siecią.
blog-read-more = Czytaj dalej

# --- grupy i kanały ---
chats-filter-groups = Grupy
chats-section-channels = Kanały
groups-new = Nowa grupa
groups-create = Utwórz grupę
groups-name = Nazwa
groups-members = Członkowie
groups-no-contacts = Najpierw dodaj kontakt – grupa potrzebuje członków.
channels-new = Nowy kanał
channels-create = Utwórz kanał
channels-subscribers = Subskrybenci
channel-readonly = Tylko właściciel może publikować
channel-readonly-note = Subskrybujesz ten kanał – możesz czytać, nie pisać.
chat-channel-sub = Kanał · tylko odczyt
chat-channel-owner-sub = Kanał · publikujesz
chat-group-sub = Grupa · { $count } osób
e2ee-group = Szyfrowane osobno dla każdego członka (MLS)
svc-dating-people = Ludzie

# --- wygląd ---
me-font-size = Rozmiar czcionki
me-font-size-hint = Skaluje cały interfejs – wygodne na małych ekranach.

# --- blokada bazy ---
lock-title = Baza zablokowana
lock-sub = Podaj hasło, aby odblokować rozmowy.
lock-password = Hasło
lock-unlock = Odblokuj
lock-wrong = Nieprawidłowe hasło. Spróbuj ponownie.

# --- szyfrowanie bazy ---
db-security = Zabezpieczenie bazy
db-security-hint = Cała baza (tożsamości, klucze, rozmowy) jest szyfrowana ChaCha20-Poly1305 kluczem wyprowadzonym z Twojego hasła. Bez niego danych nie da się odczytać.
db-status-encrypted = Zaszyfrowana
db-status-plain = Bez hasła
db-password = Nowe hasło (min. 8 znaków)
db-password-confirm = Powtórz hasło
db-set = Ustaw hasło
db-change = Zmień hasło
db-remove = Usuń hasło
db-lock-now = Zablokuj teraz
db-saved = Hasło ustawione. Po restarcie aplikacja o nie poprosi.
db-removed = Hasło usunięte – baza zapisana bez szyfrowania.
db-mismatch = Hasła się różnią.
db-too-short = Hasło musi mieć min. 8 znaków.
db-failed = Nie udało się zapisać hasła.
db-warn = Uwaga: zapomniane hasło = utrata danych – nie ma kopii klucza.

chats-group-tag = Grupa
chats-channel-tag = Kanał

# --- podgląd mediów i plików ---
common-collapse = Zwiń
chat-text-expand = Pokaż cały tekst
wall-pick-file = Wybierz plik
chat-zoom-in = Powiększ
chat-zoom-out = Pomniejsz
chat-zoom-reset = Reset podglądu
chat-media-save = Zapisz
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Dodaj osobę
groups-add = Dodaj

# --- eksport/import i czcionka ---
chats-filter-channels = Kanały
me-font-smaller = Mniejsza czcionka
me-font-bigger = Większa czcionka
transfer-title = Kopia rozmów
transfer-hint = Eksportuj rozmowy z mediami do jednego binarnego pliku albo zaimportuj je na innym urządzeniu.
transfer-export = Eksport
transfer-export-all = Eksportuj wszystko
transfer-import = Import
transfer-scope-all = Wszystkie rozmowy
transfer-scope-chat = Ta rozmowa
transfer-password = Hasło pliku (opcjonalne)
transfer-password-hint = Zostaw puste, jeśli plik ma być bez hasła.
transfer-download = Pobierz plik
transfer-import-title = Import rozmów
transfer-file = Plik bazy
transfer-decode = Odczytaj plik
transfer-pick-chats = Wybierz rozmowy do zaimportowania
transfer-import-selected = Importuj wybrane
transfer-done = Zaimportowano rozmów: { $count }
transfer-no-file = Najpierw wybierz plik.
transfer-bad-password = Nie udało się odczytać pliku (złe hasło lub uszkodzony plik).
transfer-export-done = Plik gotowy do pobrania.

# --- serwery społeczności ---
server-new = Nowy serwer
server-create = Utwórz serwer
server-channels = Kanały
server-channels-count = Kanałów: { $count }
server-new-channel = Nowy kanał
server-kind-text = Tekstowy
server-kind-announce = Ogłoszenia
server-empty = Brak serwerów. Utwórz pierwszy.
server-delete-confirm = Usunąć serwer „{ $name }”? Jego kanały zostaną jako zwykłe czaty.
server-permissions-hint = Uprawnienia: właściciel tworzy kanały i usuwa serwer; w „Ogłoszeniach” pisze tylko właściciel, w kanałach „Tekstowych” wszyscy członkowie.
server-open = Otwórz
server-owner-tag = Właściciel
server-no-channels = Brak kanałów.
server-channel-kind = Typ kanału
server-channel-readonly-hint = Tu pisze tylko właściciel.
server-channel-text-hint = Piszą wszyscy członkowie.

chat-delete-message = Usuń wiadomość
chat-copy = Kopiuj
chat-reply = Odpowiedz
chat-edit = Edytuj
chat-edited = edytowano
common-saved = Zapisano

search-title = Szukaj
search-placeholder = Szukaj kontaktów i wiadomości…
search-contacts = Kontakty
search-messages = Wiadomości
search-empty = Brak wyników.

language-default = Domyślny ({ $language })
material-frosted = Szkło mrożone
material-noir = Czarne szkło

thought-placeholder = Co tam?
thought-send = Udostępnij

qr-save = Zapisz kod QR
qr-saved = Zapisano w { $path }
contact-qr-load = Wczytaj kod QR
contact-qr-invalid = Ten obraz nie zawiera kodu QR.

code-wrap = Zawijaj linie
code-unwrap = Nie zawijaj

chat-files = Pliki
files-images = Zdjęcia
files-videos = Filmy
files-audio = Audio
files-documents = Dokumenty
files-empty = Brak plików w tej rozmowie.
files-download = Pobierz

invites-title = Powiadomienia
invites-empty = Brak oczekujących zaproszeń.
invite-from = Zaproszenie od { $name }
invite-accept = Przyjmij
invite-decline = Odrzuć

disappearing = Znikające wiadomości
disappearing-hint = Wiadomości w tej rozmowie znikają po wybranym czasie (u obu stron, jeśli obie mają ustawione).
disappearing-off = Wyłączone
disappearing-1h = 1 godzina
disappearing-24h = 24 godziny
disappearing-7d = 7 dni

chat-play = Odtwórz

feedback-title = Zgłoszenia
feedback-hint = Błędy i pomysły trafiają prosto na naszego GitHuba.
feedback-open = Zgłoś coś
feedback-type = Rodzaj
feedback-type-bug = Błąd
feedback-type-feature = Funkcja
feedback-type-other = Inne
feedback-subject = Temat
feedback-body = Opis
feedback-diagnostics = Dołącz diagnostykę
feedback-diagnostics-hint = Wersja, platforma i język zostaną dopisane do zgłoszenia.
feedback-open-github = Otwórz na GitHubie

contact-block = Zablokuj
contact-unblock = Odblokuj

preview-title = Podgląd
preview-them = Hej! Jak leci?
preview-me = Świetnie – tak będzie wyglądał czat.
me-theme-hint = Motyw zmienia kolory całej aplikacji – podgląd wyżej pokazuje efekt na żywo.

app-lock = Blokada aplikacji
app-lock-hint = Chroń aplikację PIN-em. Szyfrowanie bazy działa niezależnie.
app-lock-on = Blokada aplikacji jest włączona.
app-lock-off = Wyłącz
app-lock-timeout = Zablokuj po
app-pin = PIN (4-8 cyfr)
app-pin-confirm = Powtórz PIN
app-pin-set = Ustaw PIN
app-pin-remove = Usuń blokadę
app-pin-too-short = PIN musi mieć 4-8 cyfr.
app-pin-mismatch = PIN-y się nie zgadzają.
app-locked-title = Aplikacja zablokowana
app-locked-sub = Wpisz PIN, aby kontynuować.
app-pin-wrong = Błędny PIN.
app-unlock = Odblokuj

presence-online = Online
presence-just-now = Ostatnio online przed chwilą
presence-last-seen = Ostatnio online { $time } temu
chats-mark-read = Oznacz jako przeczytane
attach-media = Zdjęcie lub film
attach-file = Plik
attach-location = Lokalizacja
app-unlock-biometric = Odblokuj odciskiem palca

media-unavailable = Załącznik jest niedostępny
poll-new = Nowa ankieta
poll-question = Pytanie
poll-option = Opcja { $n }
poll-add-option = Dodaj opcję
poll-create = Utwórz ankietę
poll-votes = Głosy: { $n }

settings-security = Bezpieczeństwo

settings-functionality = Funkcjonalność

settings-about = O aplikacji

settings-help = Pomoc

settings-developer = Tryb deweloperski

privacy-notifications = Powiadomienia

privacy-notifications-hint = Pokazuj powiadomienia o nowych wiadomościach.

privacy-secure-screen = Bezpieczny ekran

privacy-secure-screen-hint = Blokuj zrzuty ekranu i podgląd w przełączniku aplikacji.

compression-title = Ustawienia kompresji

compression-sub = Domyślnie dla zdjęć: WebP lossless. Możesz zmienić profil albo wyłączyć kompresję.

compression-global-off = Globalnie wyłącz kompresję

compression-global-off-hint = Wszystkie pliki bez kompresji (zero strat, zero oszczędności miejsca)

compression-images = Zdjęcia / GIF-y

compression-images-enable = Włącz kompresję zdjęć

compression-images-enable-hint = Duże obrazy będą zmniejszane przed wysłaniem

compression-video = Wideo (MP4)

compression-video-hint = Ustawienie zapisane (kompresja wideo: planowane)

compression-other = Inne pliki (tekst, kod)

compression-other-hint = Ustawienie zapisane (zstd dla tekstu/kodu: planowane)

compression-profile-lossless = Lossless WebP

compression-profile-webp80 = WebP 80%

compression-profile-avif = AVIF (max)

compression-video-quality = Jakość (CRF 18)

compression-video-balanced = Balans (CRF 28)

compression-video-savings = Oszczędność (CRF 32)

compression-other-zstd = zstd

compression-other-off = Wyłącz

# Avatar
me-avatar-change = Zmień avatar
me-avatar-remove = Usuń avatar
compression-avatar = Zdjęcie profilowe
compression-avatar-enable = Kompresuj avatar (WebP lossless)
compression-avatar-enable-hint = Zdjęcia profilowe będą zmniejszane i zapisywane jako bezstratny WebP. Możesz wyłączyć dla tego zdjęcia/profilu.

security-title = Bezpieczeństwo

security-app-lock = Blokada aplikacji (PIN)

security-app-lock-hint = PIN i automatyczna blokada. Szczegółowe ustawienia są też w sekcji Prywatność.

functionality-title = Funkcjonalność

about-title = O aplikacji

about-desc = FearlessChat — prywatny komunikator (Rust + Dioxus + Nym + MLS).

help-title = Pomoc

help-1 = • Nie widzisz wiadomości? Sprawdź status sieci (Nym) i adres kontaktu.

help-2 = • Problem z głosówką? Sprawdź uprawnienia mikrofonu i spróbuj ponownie.

help-3 = • Błąd/pomysł: użyj „Zgłoś błąd / pomysł” albo GitHub Issues.

help-4 = • Backup: zrób eksport bazy w sekcji Dane.

devmode-title = Tryb deweloperski

devmode-sub = Narzędzia diagnostyczne dla deweloperów/testów.
