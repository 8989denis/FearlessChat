locale-name = Ślōnski
settings = Sztelōnki

profile = Profil
    .avatar = Zdjyncie profilowe
    .avatar-change = Zmjyń zdjyncie profilowe
    .avatar-remove = Wyćep zdjyncie profilowe
    .status-online = Teraz aktywny

chat-last-seen = { $minutes ->
    [0] Aktywny/a przed chwilōm
    [1] Aktywny/a minutã tymu
    [few] Aktywny/a { $minutes } minuty tymu
   *[other] Aktywny/a { $minutes } minut tymu
}

copy = Skopijuj
copied = Skopijowano

account = Kōnto
appearance = Wyglōnd

# --- nawigacja ---
nav-chats = Czaty
nav-contacts = Kōntakty
nav-discover = Ôdkrywaj
nav-communities = Spōłeczności
nav-me = Jŏ

# --- wspōlne ---
common-cancel = Anuluj
common-save = Zapisz
common-back = Wrōć

# --- pjyrsze zaczynanie ---
onboarding-badge = Prywatnie. Bez serwera. Za darmo.
onboarding-title = Twojo tożsamość noleży do Ciebie
onboarding-sub = FearlessChat to lokalny kōmunikator: dane ôstajōm na tym urzōndzyniu, a rozmowy idōm bez mixnet Nym. Utwōrz pjyrszo tożsamość, żeby zaczōn.
onboarding-name = Jak mōmy Ciã nazywać?
onboarding-name-ph = np. Aleks
onboarding-create = Utwōrz tożsamość
onboarding-note = Bez e-maila, numeru telefōnu i hasła. Możesz mieć wiyncyj tożsamości i przełōnczać sie miyndzy niymi.

# --- czaty ---
chats-title = Czaty
chats-empty-title = Cisza…
chats-empty-body = Ni ma jeszcze żodnyj rozmowy. Przidej kōntakt, podajōnc jego adres Nym — swōj nŏjdziesz w zakłŏdce Kōntakty.
chats-add = Przidej kōntakt
chats-you-prefix = Ty:

# --- rozmowa ---
chat-private = Prywatny czat bez mixnet
chat-preview-mode = Poglōnd bez mixnetu
chat-placeholder = Napisz wiadōmość…
chat-send = Wyślij
chat-voice = Wiadōmość głosowo
chat-record-stop = Skōńcz nōgrywanie
chat-empty = To poczōntek waszyj rozmowy. Napisz coś miłego.
chat-delivery-pending = wysyłōnie…
chat-delivery-sent = wysłano do mixnetu
chat-delivery-failed = feler wysyłki
chat-delivery-local = ino lokalnie (poglōnd)

# --- kōntakty ---
contacts-title = Kōntakty
contacts-your-address = Twōj adres Nym
contacts-your-address-hint = Udostympniyj tyn adres abo kod QR ôsobie, z kerōm chcesz gōdać. Adres noleży do tego urzōndzynio, niy do kōnta w chmurze.
contacts-address-loading = Adres pokŏże sie po połōnczyniu z mixnetem.
contacts-copy-address = Skopijuj adres
contacts-list-title = Twoje kōntakty
contacts-empty = Ni ma kōntaktōw w tyj tożsamości. Przidej kogo ôd adresu Nym abo poproś ô zeskanowanie Twojego kodu QR.
contacts-add = Przidej kōntakt
contacts-delete = Wyćep kōntakt
contacts-note = Notatka

contact-add-title = Nowy kōntakt
contact-name = Miano abo nazwa
contact-name-ph = np. Ola
contact-address = Adres Nym abo zaproszynie
contact-address-ph = souls://chat/… abo sam adres
contact-address-hint = Zaproszynie możesz wlepić w całości — aplikacja wytnie adres.
contact-note-ph = Notatka (ôpcjonalnie)
contact-err-invalid = To niy wyglōndo na richtig adres Nym.
contact-err-duplicate = Taki kōntakt już je w tyj tożsamości.

# --- ôdkrywaj / Iskra ---
discover-title = Ôdkrywaj
discover-badge = Moduł randek • poglōnd
discover-demo-title = Randki bez cōntralnego serwera
discover-demo-body = Niżyj działajōncy poglōnd talii z profilami dymōnstracyjnymi. We pełnyj wersji profile randkowe sōm ôpcjonalnōm warstwōm nad tożsamościōm, a dopasowania i czat działajōm bez mixnet.
discover-like = Lubij
discover-pass = Pomiń
discover-liked-note = Zapisano lubienie (demo). Dopasowania i czat pokażōm sie po włōnczyniu modułu.
discover-end-title = Na tyn raz to wszystko
discover-end-body = To bōł poglōnd talii. We prawdziwym module profile pochodzōm ôd ludzi, kerzi świadōmie udostympniyli swojo karta.
discover-again = Ôd nowa
discover-progress = Profil { $current } z { $total }

# --- spōłeczności ---
communities-title = Spōłeczności
communities-status = W projekcie
communities-lead = Publiczno część FearlessChat ôparto na ôtwartych protokołach — bez serwera, kery trzeba utrzymywać.
communities-nostr-title = Przenośny profil (Nostr)
communities-nostr-body = Twojo tożsamość to para kluczōw. Profil, ôbserwujōncych i wpisy możesz zabrać ze sobōm do dowolnyj aplikacyje ôbsługujōncyj Nostr — tyż stōnd, bez pytaniŏ ô zgoda.
communities-groups-title = Grupy i kanały
communities-groups-body = Spōłeczności moderowane lokalnie bez uczestnikōw, z szyfrowaniym end-to-end dla prywatnych rozmōw. Bez globalnego cenzora i bez jednego punktu awaryje.
communities-media-title = Media
communities-media-body = Zdjyńcia i pliki niy mieścōm sie w mixnecie. Bydōm szyfrowane na urzōndzyniu i trzymane poza nim — bez mixnet przejdzie ino wskaźnik i klucz.
communities-note = Dokładny zakres i kolejnōść robōt ôpisuje docs/ARCHITECTURE.md.

# --- portfel ---
wallet-title = Portfel
wallet-status = W projekcie
wallet-lead = Płatności P2P bez pośrednika — planowane jako non-custodial Lightning (Nostr Wallet Connect / LNURL). Aplikacja nigdy niy przechowuje Twoich strzedniōw.
wallet-lightning-title = Płatności i tipy
wallet-lightning-body = Płacynie i przyjmowanie płatności bez Twōj własny portfel Lightning. Bez salda w FearlessChat, bez blokowaniŏ strzedniōw.
wallet-legal-title = Zanim to sie włōnczy na poważnie
wallet-legal-body = Pośrednictwo w płatnościach to ôbowiōnzki regulacyjne (KYC/AML), podatki i zasady sklepōw z aplikacjami. Nŏjprzōd decyzja prawno, potym kod — żodnych atrap salda.
wallet-note = Szczegōły i ôtwarte decyzje: docs/ARCHITECTURE.md, sekcja „Płatności”.
wallet-row = Portfel
wallet-row-sub = Płatności P2P — wkrōtce

# --- jŏ / profil ---
me-title = Jŏ
me-identity = Twojo tożsamość
me-identities = Tożsamości
me-add-identity = Przidej tożsamość
me-edit = Edytuj profil
me-name = Miano abo nazwa
me-bio = Ô sobie
me-bio-ph = Kilka słōw ô sobie (ôpcjonalnie)
me-save = Zapisz profil
me-saved = Zapisano
me-verified = Zweryfikowano
me-not-verified = Niyzweryfikowano
me-verification-title = Weryfikacyjo tożsamości
me-verification-status = W przygotowaniu
me-verification-body = Plakietka „verified” pokŏże sie ino po sprawdzyniu dowodu bez zaufanego wystawcã (np. mObywatel / eIDAS) i bydzie podpisano kryptograficznie. Sam wpis w profilu niczego niy potwierdzŏ, wiync na tyn raz jōm niy pokazujymy.
me-network = Połōnczynie
me-address-none = Adres Nym jeszcze niy je gotowy.
me-local-title = Twoje dane ôstajōm tukej
me-local-body = Tożsamości, kōntakty i historyjo rozmōw sōm zapisane ino na tym urzōndzyniu. Ni ma serwera FearlessChat, kōnta w chmurze ani kopije poza Twojōm kōntrolōm.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + Nym mixnet

# --- dodawanie tożsamości ---
identity-add-title = Nowo tożsamość
identity-name-ph = np. Aleks — prywatnie
identity-create = Utwōrz tożsamość

qr-error = Niy udało sie wygenerować kodu QR.

# --- status sieci ---
net-starting = Zaczynōm…
net-connecting = Łōnczynie…
net-ready = Połōnczono
net-error = Rozłōnczono
net-preview = Poglōnd

# --- dni ---
day-today = Dzisioj
day-yesterday = Wczora

# --- modal / czat ---
modal-close = Zamkni
chat-not-found = Niy ma takij rozmowy
contacts-delete-confirm = Wyćepać kōntakt „{ $name }” razym z jego historyjōm rozmōw? Tyj ôperacyje niy można wrōcić.

# --- E2EE / MLS ---
e2ee-ready = Szyfrowane end-to-end (MLS)
e2ee-waiting = Czekōmy na drugo strona — wiadōmości poczekajōm.
e2ee-retry = Sprōbuj zaś

# --- hub usług / ôdkrywaj ---
discover-hub-lead = Włōncz usługi, kere chcesz mieć pod rynkōm. Pasek na dole zmieni sie razym z niymi.
service-dating = Randki
service-dating-desc = Talia profilōw, lubienia i dopasowania. Ôpcjonalno warstwa nad Twojōm tożsamościōm.
service-social = Spōłeczności
service-social-desc = Publiczne profile, wpisy i grupy na ôtwartych protokołach (Nostr / MLS).
service-auctions = Aukcyje
service-inpost = InPost
service-auctions-desc = Kupowanie i przedawanie bez pośrednika. Moduł w przygotowaniu.
service-inpost-desc = Przesyłki i paczkomaty. Zewnyntrzno usługa planowano.
service-ready = Dostympne
service-soon = Wkrōtce
service-open = Ôtwōrz
service-enable = Włōncz
service-back = Wrōć do usług
service-planned-title = W przygotowaniu
service-planned-body = Ten moduł niy mo jeszcze działajōncyj funkcyje. Zamiast atrapy pokazujymy plan i docs/ARCHITECTURE.md.
service-about-title = Ô module
service-about-body = Zakres i kolejnōść robōt: docs/ARCHITECTURE.md w repozytorium.

svc-dating-deck = Talia
svc-dating-liked = Lubiane
svc-about = Info
svc-social-feed = Kanały
svc-auctions-screen = Aukcyje
svc-inpost-screen = Paczki
discover-liked-empty = Jeszcze nic niy lubiōłeś/aś.

# --- jŏ / sztelōnki ---
me-settings-sub = Tożsamości, motyw, gŏdka i prywatność.
me-identities-hint = Kliknij tożsamość, żeby jōm edytować. Przytrzymij, żeby jōm przełōnczyć.
me-theme = Motiv
me-material = Materiał powierzchni
me-material-hint = Wyglōnd kart, dymkōw i paska nawigacyje.
material-default = Domyślny
material-matte = Matowy
material-glass = Liquid glass
me-language = Gŏdka
me-language-hint = Brakujōnce tumaczynia w danym jynzyku sōm uzupełniane angelskimi.
identity-edit-title = Edytuj tożsamość

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- czat: rozszyrzynia ---
chat-self-sub = Notatki ino na tym urzōndzyniu
chat-self-banner = To rozmowa ze sobōm — nic niy ôpuszczŏ tego urzōndzynio.
chat-emoji = Emoji
chat-attach = Przidej plik
chat-file-too-big = Plik je za duży (limit 32 KB bez mixnet).
chat-file-open = Ôtwōrz

service-disable = Wyłōncz

chat-wallpaper = Tło czatu
wall-default = Domyślne
wall-aurora = Aurora
wall-dusk = Zmierzch
wall-mint = Miynta
wall-rose = Rōż
wall-amber = Bursztyn

me-stats = Rozmowy na tym urzōndzyniu
me-updates = Aktualizacyje
update-current = Zainstalowano wersja: {$version}
update-check = Sprawdź aktualizacyje
update-checking = Sprawdzōm aktualizacyje…
update-available = Je dostępno wersja {$version}.
update-ready = Pobrano i zweryfikowano. Zainstalować i zapiścić zaś?
update-restart = Zainstaluj i zapiść zaś
update-latest = Mŏsz nŏjnowszo wersja.
update-error = Niy udało sie sprawdzić abo pobrać aktualizacyje.
me-stats-hint = Rozmiar ôbejmuje treść wiadōmości i przidewōw zapisanych w lokalnyj bazie.
me-stats-line = { $count ->
    [one] { $count } wiadōmość • { $size }
    [few] { $count } wiadōmości • { $size }
   *[other] { $count } wiadōmości • { $size }
}

# --- sztelōnki w sekcjach ---
settings-account = Kōnto
settings-appearance = Wyglōnd
settings-language = Gŏdka
settings-privacy = Prywatność
settings-accessibility = Dostympność
settings-data = Dane
me-accent = Kolor akcentu
me-accent-hint = Zmieniŏ kolor przikōnkōw, plakietek i gradientōw we wszyjskich motywach.
me-accent-default = Domyślny kolor motywu
me-reset = Resetuj

# --- czaty: filtry i sekcyje ---
chats-filter-all = Wszystke
chats-filter-unread = Niyprzeczytane
chats-filter-people = Ôsoby
chats-filter-empty = Nic niy pasuje do filtra.
chats-section-notes = Notatki
chats-section-people = Ôsoby
chats-self-tag = Ty

# --- tło czatu ---
wall-custom = Własny kolor

# --- Iskra: talia i poznawanie ---
discover-block = Zablokuj
discover-swipe-hint = Przeciōngnij karta w lewo abo w prawo.
people-meet-title = Poznawanie ludzi
people-meet-body = Losowe rozmowy (jak Omegle) wymagajōm punktu spotkaniŏ, w kerym dwie ôsoby online mogōm sie nŏjść. Plan: lobby na ôtwartym relayu + sygnalizacyjo bez mixnet, a audio/wideo bezpośrednio P2P (WebRTC).
people-block-title = Blokady
people-block-body = Zablokowano ôsoba niy wrŏcŏ w talii ani w rozmowach. Blokada dziŏłŏ po tożsamości, a w prziszłości po zweryfikowanym dowodzie.
people-block-tag = blokada • tożsamość
people-note = Dokładny plan: docs/ARCHITECTURE.md.

# --- wszystko w sztelōnkach ---
settings-all = Wszystko
settings-all-hint = Wszystke sztelōnki w jednym miejscu. Kliknij zakładka wyżyj, by zawyżyć.

# --- tożsamość: nazwisko i usuwanie ---
me-surname = Nazwisko
me-identity-delete = Wyćep tożsamość
me-identity-delete-confirm = Wyćepać tożsamość „{ $name }”? Zniknōm jej kōntakty, klucze i cało historyjo rozmōw. Tyj ôperacyje niy można wrōcić.

# --- dane wrażliwe ---
me-sensitive = Wrażliwe dane
me-sensitive-local = ino lokalnie
me-sensitive-hint = Trzymane wyłōncznie w bazie na tym urzōndzyniu (bez wysyłaniŏ do sieci). Niy wpisuj numeru CVV ani PIN-u.
me-sensitive-empty = Ni ma zapisanych danych.
me-sensitive-label = Etykieta (np. Dowōd ôsobisty)
me-sensitive-value = Wartość
me-sensitive-add = Zapisz lokalnie

# --- przełōnczniki prywatności ---
me-controls = Kōntrola
me-accessibility = Dostympność
a11y-enter-sends = Enter wysyłŏ wiadōmość
a11y-enter-sends-hint = Kiej wyłōnczone, Enter robi nowo linia (Shift+Enter zawdy).
a11y-read-aloud = Czytŏj wiadōmości na głos
a11y-read-message = Czytŏj na głos
a11y-read-aloud-hint = Nowe wiadōmości sōm wypowiadane bez synteza mowy systymu.
a11y-high-contrast = Wysoki kōntrast
a11y-high-contrast-hint = Mocniejsze kolory i ôbramowania.
a11y-large-targets = Winksze przikōnki
a11y-large-targets-hint = Winksze cele dotykowe dla ôsōb z ôgraniczyniami ruchu.
a11y-secure-screen = Blokuj zrzuty ekranu
a11y-secure-screen-hint = Ukrywŏ treść na zrzutach i w poglōndzie ôstatnich aplikacyji (FLAG_SECURE). Zadziŏłŏ po wrōcyniu do aplikacyje.
a11y-notifications = Powiadōmienia
a11y-notifications-hint = Pokazujŏ powiadōmienie systymowe, kiej wiadōmość przyjdzie, a aplikacja je w tle.
notify-test = Wyślij testowe powiadōmienie
privacy-block-gifs = Blokuj GIF-y ôd ôbcych
privacy-block-gifs-hint = GIF-y ôd ôsōb spoza Twoich kōntaktōw pokażōm sie jako zwykły link (ôchrōna przed atakami bez media).
privacy-reduce-motion = Ôgranicz animacyje
privacy-reduce-motion-hint = Wyłōnczŏ animacyje i przejścia — ôszczydzŏ bateryjo na słabszych urzōndzyniach.
privacy-compact = Kōmpaktowy układ
privacy-compact-hint = Mniejsze ôdstympy, wiyncyj treści na ekranie.

# --- panel bezpieczyństwa ---
me-security = Bezpieczyństwo
me-security-e2ee = Szyfrowanie wiadōmości
me-security-mls = klucze ino na urzōndzyniach
me-security-ciphersuite = Zestaw szyfrōw
me-security-transport = Transport
me-security-groups = Gotowe szyfrowane rozmowy
me-security-local = Baza lokalno
me-security-local-value = plik binarny na urzōndzyniu, ôpcjonalnie szyfrowany hasłym
me-security-note = Status liczy sie z bieżōncych danych. Szyfrowanie end-to-end ôchrōniŏ treść w drodze; szyfrowanie pliku bazy hasłym to kolejnŏ etap.

# --- historyje (stories) ---
story-yours = Twojo historyjo
story-new-title = Nowo historyjo
story-body = Treść
story-body-ph = Co chcesz pokazać na chwilã?
story-ttl = Widoczne bez
story-ttl-15m = 15 min
story-ttl-1h = 1 godz.
story-ttl-6h = 6 godz.
story-ttl-24h = 24 godz.
story-ttl-48h = 48 godz.
story-ttl-7d = 7 dni
story-publish = Ôpublikuj
story-expired = wygasła
story-expires-in = Wygaso za { $time }
common-delete = Wyćep
common-close = Zamkni

# --- czaty: grupy ---
chats-section-groups = Grupy
chats-groups-hint = Kożdo rozmowa z ustanowiōnym MLS je grupōm kryptograficznōm. Grupy wieloôsobowe: w planach.

# --- czat: media i tło ---
chat-wall-too-big = Plik tła je za duży (limit 2 MB).
chat-media-expand = Powiynksz
wall-media = Tło z pliku
wall-pick-image = Ôbraz
wall-pick-video = Film
wall-clear = Wyćep tło

# --- połączynia ---
call-audio = Połōnczynie audio
call-video = Połōnczynie wideo
call-preview-ok = Kamera i mikrofon dziŏłajōm.
call-preview-err = Niy udało sie zapiścić kamery/mikrofōnu: { $error }
call-preview-wait = Zapisztōm poglōnd...
call-note = To lokalny poglōnd. Połōnczynie P2P z rozmōwcōm wymŏgŏ sygnalizacyje WebRTC i je w przygotowaniu.

# --- portfel: karty ---
wallet-add-card = Przidej karta
wallet-card-default = Mojo karta
wallet-cards-empty = Ni mŏsz jeszcze zapisanych kart.
wallet-card-label = Etykieta
wallet-card-number = Numer karty
wallet-card-expiry = Ważno do (MM/RR)
wallet-card-save = Zapisz karta

# --- blog i news ---
service-blog = Blog
service-blog-desc = Wpisy ô prywatności, fōnkcjach i kerōnku rozwoju aplikacyje.
service-news = News
service-news-desc = Krōtke wieści z projektu, sieci i świata bezpieczyństwa.
svc-blog-posts = Wpisy
svc-news-feed = Wiadōmości
service-demo-note = Treści dymōnstracyjne — pokazujōm układ. Prawdziwy kanał treści pokŏże sie z sieciōm.
blog-read-more = Czytŏj dŏlŏj

# --- grupy i kanały ---
chats-filter-groups = Grupy
chats-section-channels = Kanały
groups-new = Nowo grupa
groups-create = Utwōrz grupa
groups-name = Nazwa
groups-members = Człōnkowie
groups-no-contacts = Nŏjprzōd przidej kōntakt – grupa potrzebuje człōnkōw.
channels-new = Nowy kanał
channels-create = Utwōrz kanał
channels-subscribers = Subskrybynci
channel-readonly = Ino właściciel możesz publikować
channel-readonly-note = Subskrybujesz tyn kanał – możesz czytać, niy pisać.
chat-channel-sub = Kanał · ino ôdczyt
chat-channel-owner-sub = Kanał · publikujesz
chat-group-sub = Grupa · { $count } ôsōb
e2ee-group = Szyfrowane ôsobno dla kożdego człōnka (MLS)
svc-dating-people = Ludzie

# --- wyglōnd ---
me-font-size = Rozmiar czcionki
me-font-size-hint = Skaluje cały interfejs – wygodne na małych ekranach.

# --- blokada bazy ---
lock-title = Baza zablokowano
lock-sub = Podaj hasło, żeby ôdblokować rozmowy.
lock-password = Hasło
lock-unlock = Ôdblokuj
lock-wrong = Niyrichtige hasło. Sprōbuj zaś.

# --- szyfrowanie bazy ---
db-security = Zabezpieczynie bazy
db-security-hint = Cało baza (tożsamości, klucze, rozmowy) je szyfrowano ChaCha20-Poly1305 kluczym wyprowadzōnym z Twojego hasła. Bez niego danych niy da sie ôdczytać.
db-status-encrypted = Zaszyfrowano
db-status-plain = Bez hasła
db-password = Nowe hasło (min. 8 znakōw)
db-password-confirm = Powtōrz hasło
db-set = Nastaw hasło
db-change = Zmjyń hasło
db-remove = Wyćep hasło
db-lock-now = Zablokuj teroz
db-saved = Hasło nastawione. Po restarcie aplikacja ô nie poprosi.
db-removed = Hasło wyćepane – baza zapisano bez szyfrowaniŏ.
db-mismatch = Hasła sie rōżniōm.
db-too-short = Hasło musi mieć min. 8 znakōw.
db-failed = Niy udało sie zapisać hasła.
db-warn = Uwaga: zapōmniane hasło = utrata danych – ni ma kopije klucza.

chats-group-tag = Grupa
chats-channel-tag = Kanał

# --- poglōnd mediōw i plikōw ---
common-collapse = Zwiń
chat-text-expand = Pokŏż cały tekst
wall-pick-file = Wybierz plik
chat-zoom-in = Powiynksz
chat-zoom-out = Pōmniejsz
chat-zoom-reset = Reset poglōndu
chat-media-save = Zapisz
file-from = { $name } · { $time }

# --- dodawanie człōnkōw ---
groups-add-member = Przidej ôsoba
groups-add = Przidej

# --- eksport/import i czcionka ---
chats-filter-channels = Kanały
me-font-smaller = Mniejszo czcionka
me-font-bigger = Winkszo czcionka
transfer-title = Kōpijo rozmōw
transfer-hint = Eksportuj rozmowy z mediami do jednego binarnego pliku abo importuj je na inkszym urzōndzyniu.
transfer-export = Eksport
transfer-export-all = Eksportuj wszystko
transfer-import = Import
transfer-scope-all = Wszystke rozmowy
transfer-scope-chat = Ta rozmowa
transfer-password = Hasło pliku (ôpcjonalnie)
transfer-password-hint = Ôstaw puste, jeśli plik mŏ być bez hasła.
transfer-download = Pobierz plik
transfer-import-title = Import rozmōw
transfer-file = Plik bazy
transfer-decode = Ôdczytŏj plik
transfer-pick-chats = Wybierz rozmowy do zaimportowaniŏ
transfer-import-selected = Importuj wybrane
transfer-done = Zaimportowano rozmōw: { $count }
transfer-no-file = Nŏjprzōd wybierz plik.
transfer-bad-password = Niy udało sie ôdczytać pliku (złe hasło abo uszkodzōny plik).
transfer-export-done = Plik gotowy do pobraniŏ.

# --- serwery spōłeczności ---
server-new = Nowy serwer
server-create = Utwōrz serwer
server-channels = Kanały
server-channels-count = Kanałōw: { $count }
server-new-channel = Nowy kanał
server-kind-text = Tekstowy
server-kind-announce = Ôgłoszenia
server-empty = Ni ma serwerōw. Utwōrz pjyrszy.
server-delete-confirm = Wyćepać serwer „{ $name }”? Jego kanały ôstanōm jako zwykłe czaty.
server-permissions-hint = Uprawnienia: właściciel tworzy kanały i wyćepuje serwer; w „Ôgłoszeniach” pisze ino właściciel, w kanałach „Tekstowych” wszyjscy człōnkowie.
server-open = Ôtwōrz
server-owner-tag = Właściciel
server-no-channels = Ni ma kanałōw.
server-channel-kind = Typ kanału
server-channel-readonly-hint = Tu pisze ino właściciel.
server-channel-text-hint = Pisōm wszyjscy człōnkowie.

chat-delete-message = Wyćep wiadōmość
chat-copy = Skopijuj
chat-reply = Ôdpowiedz
chat-edit = Edytuj
chat-edited = edytowano
common-saved = Zapisano

search-title = Szukŏj
search-placeholder = Szukŏj kōntaktōw i wiadōmości…
search-contacts = Kōntakty
search-messages = Wiadōmości
search-empty = Brak wynika.

language-default = Domyślny ({ $language })
material-frosted = Szkło mrozōne
material-noir = Czarne szkło

thought-placeholder = Co tam?
thought-send = Udostympniyj

qr-save = Zapisz kod QR
qr-saved = Zapisano w { $path }
contact-qr-load = Wczytŏj kod QR
contact-qr-invalid = Ten ôbraz niy zawierŏ kodu QR.

code-wrap = Zawijej linie
code-unwrap = Niy zawijej

chat-files = Pliki
files-images = Zdjyńcia
files-videos = Filmy
files-audio = Audio
files-documents = Dokumynty
files-empty = Brak plikōw w tyj rozmowie.
files-download = Pobierz

invites-title = Powiadōmienia
invites-empty = Brak czekajōncych zaproszyniōw.
invite-from = Zaproszynie ôd { $name }
invite-accept = Przyjmij
invite-decline = Ôdrzuć

disappearing = Znikajōnce wiadōmości
disappearing-hint = Wiadōmości w tyj rozmowie znikajōm po wybranym czasie (u ôbōch strōn, jeśli ôbje majōm nastawione).
disappearing-off = Wyłōnczone
disappearing-1h = 1 godzina
disappearing-24h = 24 godziny
disappearing-7d = 7 dni

chat-play = Ôdtwōrz

feedback-title = Zgłoszynia
feedback-hint = Feler i pōmysły trafiōm prosto na naszego GitHuba.
feedback-open = Zgłoś coś
feedback-type = Rodzaj
feedback-type-bug = Feler
feedback-type-feature = Fōnkcja
feedback-type-other = Inksze
feedback-subject = Temat
feedback-body = Ôpis
feedback-diagnostics = Przidej diagnostyka
feedback-diagnostics-hint = Wersja, platforma i gŏdka bydōm dopisane do zgłoszynia.
feedback-open-github = Ôtwōrz na GitHubie

contact-block = Zablokuj
contact-unblock = Ôdblokuj

preview-title = Podglōnd
preview-them = Hej! Jak leci?
preview-me = Szpōrt – tak bydzie wyglōndŏł czat.
me-theme-hint = Motyw zmieniŏ farby całyj aplikacyje – podglōnd powyżyj pokazuje efekt na żywo.

app-lock = Blokada aplikacyje
app-lock-hint = Chroń aplikacyjo PIN-ym. Szyfrowanie bazy działa niyzależnie.
app-lock-on = Blokada aplikacyje je włōnczōno.
app-lock-off = Wyłōncz
app-lock-timeout = Zablokuj po
app-pin = PIN (4-8 cyfer)
app-pin-confirm = Powtōrz PIN
app-pin-set = Ustaw PIN
app-pin-remove = Usuń blokada
app-pin-too-short = PIN musi mieć 4-8 cyfer.
app-pin-mismatch = PIN-y sie niy zgadzajōm.
app-locked-title = Aplikacyjo zablokowano
app-locked-sub = Wpisz PIN, by kōntynuować.
app-pin-wrong = Zły PIN.
app-unlock = Odblokuj

presence-online = Online
presence-just-now = Ôstatnio online przed chwilōm
presence-last-seen = Ôstatnio online { $time } tymu
chats-mark-read = Zaznacz jako przeczytane
attach-media = Zdjyńcie abo film
attach-file = Plik
attach-location = Lokalizacyjo
app-unlock-biometric = Ôdblokuj ôdciskiem palca

media-unavailable = Attachment unavailable
poll-new = Nowo ankieta
poll-question = Pytanie
poll-option = Opcyjŏ { $n }
poll-add-option = Dodŏj opcyjõ
poll-create = Zrób ankitã
poll-votes = Głosy: { $n }

settings-security = Security

settings-functionality = Features

settings-about = About

settings-help = Help

settings-developer = Developer mode

privacy-notifications = Notifications

privacy-notifications-hint = Show notifications for new messages.

privacy-secure-screen = Secure screen

privacy-secure-screen-hint = Block screenshots and app switcher preview.

compression-title = Compression settings

compression-sub = Default for photos: WebP lossless. You can change profile or disable compression.

compression-global-off = Disable compression globally

compression-global-off-hint = All files without compression (no quality loss, no space savings)

compression-images = Photos / GIFs

compression-images-enable = Enable image compression

compression-images-enable-hint = Large images are reduced before sending

compression-video = Video (MP4)

compression-video-hint = Setting saved (video compression: planned)

compression-other = Other files (text, code)

compression-other-hint = Setting saved (zstd for text/code: planned)

compression-profile-lossless = Lossless WebP

compression-profile-webp80 = WebP 80%

compression-profile-avif = AVIF (max)

compression-video-quality = Quality (CRF 18)

compression-video-balanced = Balanced (CRF 28)

compression-video-savings = Savings (CRF 32)

compression-other-zstd = zstd

compression-other-off = Off

# Avatar
me-avatar-change = Zmiyń avatar
me-avatar-remove = Skasuj avatar
compression-avatar = Profilowy ôbrŏzek
compression-avatar-enable = Kōmpresuj avatar (WebP lossless)
compression-avatar-enable-hint = Profilowe ôbrŏzki bydōm myńsze i spamiyntane jako bezstratny WebP. Możesz to zastawić.

security-title = Security

security-app-lock = App lock (PIN)

security-app-lock-hint = PIN and auto-lock. Detailed settings are also in Privacy.

functionality-title = Functionality

about-title = About app

about-desc = FearlessChat — private messenger (Rust + Dioxus + Nym + MLS).

help-title = Help

help-1 = • No messages? Check network status (Nym) and contact address.

help-2 = • Voice note issue? Check microphone permission and try again.

help-3 = • Bug/idea: use “Report bug / idea” or GitHub Issues.

help-4 = • Backup: export database in Data section.

devmode-title = Developer mode

devmode-sub = Diagnostic tools for developers/tests.
