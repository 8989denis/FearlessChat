locale-name = Deutsch
settings = Einstellungen

profile = Profil
    .avatar = Profilbild
    .avatar-change = Profilbild ändern
    .avatar-remove = Profilbild entfernen
    .status-online = Jetzt aktiv

chat-last-seen = { $minutes ->
    [0] Vor Kurzem aktiv
    [1] Vor einer Minute aktiv
   *[other] Vor { $minutes } Minuten aktiv
}

copy = Kopieren
copied = Kopiert

account = Konto
appearance = Aussehen

# --- Navigation ---
nav-chats = Chats
nav-contacts = Kontakte
nav-discover = Entdecken
nav-communities = Gemeinschaften
nav-me = Ich

# --- gemeinsam ---
common-cancel = Abbrechen
common-save = Speichern
common-back = Zurück

# --- erster Start ---
onboarding-badge = Privat. Ohne Server. Kostenlos.
onboarding-title = Deine Identität gehört dir
onboarding-sub = FearlessChat ist ein lokaler Messenger: Daten bleiben auf diesem Gerät, Nachrichten laufen über das Nym-Mixnet. Erstelle deine erste Identität.
onboarding-name = Wie sollen wir dich nennen?
onboarding-name-ph = z. B. Alex
onboarding-create = Identität erstellen
onboarding-note = Keine E-Mail, Telefonnummer oder Passwort. Du kannst mehrere Identitäten haben und wechseln.

# --- Chats ---
chats-title = Chats
chats-empty-title = Still…
chats-empty-body = Noch keine Unterhaltungen. Füge einen Kontakt über seine Nym-Adresse hinzu — deine findest du unter Kontakte.
chats-add = Kontakt hinzufügen
chats-you-prefix = Du:

# --- Unterhaltung ---
chat-private = Privater Chat über das Mixnet
chat-preview-mode = Vorschau ohne Mixnet
chat-placeholder = Nachricht schreiben…
chat-send = Senden
chat-empty = Der Anfang eurer Unterhaltung. Schreib etwas Nettes.
chat-delivery-pending = wird gesendet…
chat-delivery-sent = an das Mixnet übergeben
chat-delivery-failed = Senden fehlgeschlagen
chat-delivery-local = nur lokal (Vorschau)

# --- Kontakte ---
contacts-title = Kontakte
contacts-your-address = Deine Nym-Adresse
contacts-your-address-hint = Teile diese Adresse oder den QR-Code mit der Person, mit der du sprechen willst. Die Adresse gehört zu diesem Gerät, nicht zu einem Cloud-Konto.
contacts-address-loading = Die Adresse erscheint, sobald das Mixnet verbunden ist.
contacts-copy-address = Adresse kopieren
contacts-list-title = Deine Kontakte
contacts-empty = Keine Kontakte in dieser Identität. Füge jemanden über die Nym-Adresse hinzu oder lass deinen QR-Code scannen.
contacts-add = Kontakt hinzufügen
contacts-delete = Kontakt löschen
contacts-note = Notiz

contact-add-title = Neuer Kontakt
contact-name = Name
contact-name-ph = z. B. Ola
contact-address = Nym-Adresse oder Einladung
contact-address-ph = souls://chat/… oder die reine Adresse
contact-address-hint = Du kannst die ganze Einladung einfügen — die App extrahiert die Adresse.
contact-note-ph = Notiz (optional)
contact-err-invalid = Das sieht nicht nach einer gültigen Nym-Adresse aus.
contact-err-duplicate = Dieser Kontakt existiert in dieser Identität bereits.

# --- Entdecken / Iskra ---
discover-title = Entdecken
discover-badge = Dating-Modul • Vorschau
discover-demo-title = Dating ohne zentralen Server
discover-demo-body = Unten eine funktionierende Vorschau des Decks mit Demo-Profilen. In der Vollversion sind Dating-Profile eine optionale Ebene über der Identität, Matches und Chat laufen über das Mixnet.
discover-like = Liken
discover-pass = Überspringen
discover-liked-note = Like gespeichert (Demo). Matches und Chat kommen mit dem Modul.
discover-end-title = Das war's erstmal
discover-end-body = Das war eine Deck-Vorschau. Im echten Modul kommen Profile von Menschen, die ihre Karte bewusst geteilt haben.
discover-again = Nochmal
discover-progress = Profil { $current } von { $total }

# --- Gemeinschaften ---
communities-title = Gemeinschaften
communities-status = In Planung
communities-lead = Die öffentliche Seite von FearlessChat auf offenen Protokollen — ohne Server, den man betreiben muss.
communities-nostr-title = Tragbares Profil (Nostr)
communities-nostr-body = Deine Identität ist ein Schlüsselpaar. Profil, Follower und Beiträge nimmst du in jede Nostr-App mit — auch von hier, ohne Erlaubnis.
communities-groups-title = Gruppen und Kanäle
communities-groups-body = Von Mitgliedern lokal moderierte Gemeinschaften, mit Ende-zu-Ende-Verschlüsselung für private Gespräche. Kein globaler Zensor, kein einzelner Ausfallpunkt.
communities-media-title = Medien
communities-media-body = Fotos und Dateien passen nicht durchs Mixnet. Sie werden auf dem Gerät verschlüsselt und woanders gespeichert — durchs Mixnet geht nur der Verweis und der Schlüssel.
communities-note = Genaue Reichweite und Reihenfolge: docs/ARCHITECTURE.md.

# --- Wallet ---
wallet-title = Wallet
wallet-status = In Planung
wallet-lead = P2P-Zahlungen ohne Mittelsmann — geplant als nicht-verwahrende Lightning-Integration (Nostr Wallet Connect / LNURL). Die App hält niemals dein Geld.
wallet-lightning-title = Zahlungen und Tips
wallet-lightning-body = Bezahlen und empfangen über deine eigene Lightning-Wallet. Kein Guthaben in FearlessChat, keine blockierten Mittel.
wallet-legal-title = Bevor das ernst wird
wallet-legal-body = Zahlungsvermittlung bringt regulatorische Pflichten (KYC/AML), Steuern und App-Store-Regeln. Erst die rechtliche Entscheidung, dann Code — keine Fake-Guthaben.
wallet-note = Details und offene Entscheidungen: docs/ARCHITECTURE.md, Abschnitt „Zahlungen”.
wallet-row = Wallet
wallet-row-sub = P2P-Zahlungen — bald

# --- Ich / Profil ---
me-title = Ich
me-identity = Deine Identität
me-identities = Identitäten
me-add-identity = Identität hinzufügen
me-edit = Profil bearbeiten
me-name = Name
me-bio = Über mich
me-bio-ph = Ein paar Worte über dich (optional)
me-save = Profil speichern
me-saved = Gespeichert
me-verified = Verifiziert
me-not-verified = Nicht verifiziert
me-verification-title = Identitätsprüfung
me-verification-status = In Vorbereitung
me-verification-body = Das „verified”-Abzeichen erscheint erst, wenn ein vertrauenswürdiger Aussteller (z. B. mObywatel / eIDAS) deinen Ausweis prüft, und ist kryptografisch signiert. Ein reines Profilfeld beweist nichts, daher zeigen wir keins.
me-network = Verbindung
me-address-none = Die Nym-Adresse ist noch nicht bereit.
me-local-title = Deine Daten bleiben hier
me-local-body = Identitäten, Kontakte und Verlauf liegen nur auf diesem Gerät. Es gibt keinen FearlessChat-Server, kein Cloud-Konto und keine Kopie außerhalb deiner Kontrolle.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + Nym-Mixnet

# --- Identität hinzufügen ---
identity-add-title = Neue Identität
identity-name-ph = z. B. Alex — privat
identity-create = Identität erstellen

qr-error = Der QR-Code konnte nicht erstellt werden.

# --- Netzwerkstatus ---
net-starting = Starte…
net-connecting = Verbinde…
net-ready = Verbunden
net-error = Getrennt
net-preview = Vorschau

# --- Tage ---
day-today = Heute
day-yesterday = Gestern

# --- Modal / Chat ---
modal-close = Schließen
chat-not-found = Unterhaltung nicht gefunden
contacts-delete-confirm = Kontakt „{ $name }” samt Verlauf löschen? Das kann nicht rückgängig gemacht werden.

# --- E2EE / MLS ---
e2ee-ready = Ende-zu-Ende verschlüsselt (MLS)
e2ee-waiting = Warte auf die andere Seite — Nachrichten warten.
e2ee-retry = Erneut

# --- Dienst-Hub / Entdecken ---
discover-hub-lead = Aktiviere Dienste, die du zur Hand haben willst. Die untere Leiste ändert sich mit.
service-dating = Dating
service-dating-desc = Profil-Deck, Likes und Matches. Optionale Ebene über deiner Identität.
service-social = Gemeinschaften
service-social-desc = Öffentliche Profile, Beiträge und Gruppen auf offenen Protokollen (Nostr / MLS).
service-auctions = Auktionen
service-inpost = InPost
service-auctions-desc = Kaufen und verkaufen ohne Mittelsmann. Modul in Vorbereitung.
service-inpost-desc = Pakete und Packstationen. Externer Dienst geplant.
service-ready = Verfügbar
service-soon = Bald
service-open = Öffnen
service-enable = Aktivieren
service-back = Zurück zu Diensten
service-planned-title = In Vorbereitung
service-planned-body = Dieses Modul hat noch keine Funktion. Statt einer Attrappe zeigen wir den Plan in docs/ARCHITECTURE.md.
service-about-title = Über das Modul
service-about-body = Umfang und Reihenfolge: docs/ARCHITECTURE.md im Repository.

svc-dating-deck = Deck
svc-dating-liked = Geliked
svc-about = Info
svc-social-feed = Kanäle
svc-auctions-screen = Auktionen
svc-inpost-screen = Pakete
discover-liked-empty = Noch nichts geliked.

# --- Ich / Einstellungen ---
me-settings-sub = Identitäten, Design, Sprache und Privatsphäre.
me-identities-hint = Klicke eine Identität zum Bearbeiten. Halte sie gedrückt zum Wechseln.
me-theme = Design
me-language = Sprache
me-language-hint = Fehlende Übersetzungen werden durch Englisch ersetzt.
identity-edit-title = Identität bearbeiten

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- Chat: Erweiterungen ---
chat-self-sub = Notizen nur auf diesem Gerät
chat-self-banner = Das ist ein Gespräch mit dir selbst — nichts verlässt dieses Gerät.
chat-emoji = Emoji
chat-attach = Datei anhängen
chat-file-too-big = Datei zu groß (32 KB über das Mixnet).
chat-file-open = Öffnen

service-disable = Deaktivieren

chat-wallpaper = Chat-Hintergrund
wall-default = Standard
wall-aurora = Aurora
wall-dusk = Dämmerung
wall-mint = Minze
wall-rose = Rose
wall-amber = Bernstein

me-stats = Unterhaltungen auf diesem Gerät
me-stats-hint = Die Größe umfasst Nachrichteninhalt und Anhänge in der lokalen Datenbank.
me-stats-line = { $count ->
    [one] { $count } Nachricht • { $size }
   *[other] { $count } Nachrichten • { $size }
}

# --- uzupełnienie tłumaczeń ---
settings-account = Konto
settings-appearance = Aussehen
settings-language = Sprache
settings-privacy = Datenschutz & Sicherheit
settings-accessibility = Barrierefreiheit
settings-data = Daten
me-accent = Akzentfarbe
me-accent-hint = Färbt Buttons, Abzeichen und Verläufe in jedem Design neu.
me-accent-default = Design-Standard
me-reset = Zurücksetzen
chats-filter-all = Alle
chats-filter-unread = Ungelesen
chats-filter-people = Personen
chats-filter-empty = Nichts passt zum Filter.
chats-section-notes = Notizen
chats-section-people = Personen
chats-self-tag = Du
wall-custom = Eigene Farbe
discover-block = Blockieren
discover-swipe-hint = Ziehe die Karte nach links oder rechts.
people-meet-title = Menschen treffen
people-meet-body = Zufällige Chats (wie Omegle) brauchen einen Treffpunkt, an dem zwei online Menschen zueinander finden. Plan: eine Lobby auf einem offenen Relay + Signaling über das Mixnet, mit Audio/Video direkt P2P (WebRTC).
people-block-title = Blockierungen
people-block-body = Eine blockierte Person taucht im Deck und in Chats nicht wieder auf. Blockieren gilt pro Identität, künftig auch per verifizierter ID.
people-block-tag = blockiert • Identität
people-note = Kompletter Plan: docs/ARCHITECTURE.md.
settings-all = Alle
settings-all-hint = Jede Einstellung an einem Ort. Wähle oben einen Tab, um es einzugrenzen.
me-surname = Nachname
me-identity-delete = Identität löschen
me-identity-delete-confirm = Identität „{ $name }” löschen? Ihre Kontakte, Schlüssel und der komplette Verlauf werden entfernt. Das kann nicht rückgängig gemacht werden.
me-sensitive = Sensible Daten
me-sensitive-local = nur lokal
me-sensitive-hint = Nur in der Datenbank auf diesem Gerät gespeichert (nie ins Netzwerk gesendet). Keine CVV oder PIN eingeben.
me-sensitive-empty = Noch nichts gespeichert.
me-sensitive-label = Bezeichnung (z. B. Ausweis)
me-sensitive-value = Wert
me-sensitive-add = Lokal speichern
me-controls = Steuerung
privacy-block-gifs = GIFs von Fremden blockieren
privacy-block-gifs-hint = GIFs von Personen außerhalb deiner Kontakte erscheinen als einfacher Link (Schutz vor Angriffen über Medien).
privacy-reduce-motion = Bewegung reduzieren
privacy-reduce-motion-hint = Deaktiviert Animationen und Übergänge — spart Akku auf schwächeren Geräten.
privacy-compact = Kompaktes Layout
privacy-compact-hint = Engere Abstände, mehr Inhalt auf dem Bildschirm.
me-security = Sicherheit
me-security-e2ee = Nachrichtenverschlüsselung
me-security-mls = Schlüssel bleiben auf deinen Geräten
me-security-ciphersuite = Ciphersuite
me-security-transport = Transport
me-security-groups = Bereite verschlüsselte Chats
me-security-local = Lokale Datenbank
me-security-local-value = Binärdatei auf dem Gerät, im Ruhezustand nicht verschlüsselt
me-security-note = Der Status wird aus aktuellen Daten berechnet. Ende-zu-Ende-Verschlüsselung schützt Inhalte unterwegs; die Datenbankdatei mit einem Passwort zu verschlüsseln ist der nächste Schritt.
story-yours = Deine Story
story-new-title = Neue Story
story-body = Inhalt
story-body-ph = Was willst du eine Weile zeigen?
story-ttl = Sichtbar für
story-ttl-15m = 15 Min.
story-ttl-1h = 1 Stunde
story-ttl-6h = 6 Stunden
story-ttl-24h = 24 Stunden
story-ttl-48h = 48 Stunden
story-ttl-7d = 7 Tage
story-publish = Veröffentlichen
story-expired = abgelaufen
story-expires-in = Läuft ab in { $time }
common-delete = Löschen
common-close = Schließen
chats-section-groups = Gruppen
chats-groups-hint = Jeder Chat mit aufgebautem MLS ist eine kryptografische Gruppe. Gruppen mit mehreren Personen: geplant.
chat-wall-too-big = Die Hintergrunddatei ist zu groß (2 MB Limit).
chat-media-expand = Vergrößern
wall-media = Hintergrund aus Datei
wall-pick-image = Bild
wall-pick-video = Video
wall-clear = Hintergrund entfernen
call-audio = Sprachanruf
call-video = Videoanruf
call-preview-ok = Kamera und Mikrofon funktionieren.
call-preview-err = Kamera/Mikrofon konnte nicht gestartet werden: { $error }
call-preview-wait = Vorschau startet...
call-note = Das ist eine lokale Vorschau. Ein P2P-Anruf mit der Gegenstelle braucht WebRTC-Signaling und wird vorbereitet.
wallet-add-card = Karte hinzufügen
wallet-card-default = Meine Karte
wallet-cards-empty = Noch keine Karten gespeichert.
wallet-card-label = Bezeichnung
wallet-card-number = Kartennummer
wallet-card-expiry = Gültig bis (MM/JJ)
wallet-card-save = Karte speichern
service-blog = Blog
service-blog-desc = Beiträge über Privatsphäre, Funktionen und wohin die App geht.
service-news = Neuigkeiten
service-news-desc = Kurze Updates aus dem Projekt, Netzwerk und Sicherheit.
svc-blog-posts = Beiträge
svc-news-feed = Neuigkeiten
service-demo-note = Demo-Inhalt — er zeigt das Layout. Ein echter Inhalts-Feed kommt mit dem Netzwerk.
blog-read-more = Weiterlesen
chats-filter-groups = Gruppen
chats-section-channels = Kanäle
groups-new = Neue Gruppe
groups-create = Gruppe erstellen
groups-name = Name
groups-members = Mitglieder
groups-no-contacts = Füge zuerst einen Kontakt hinzu - eine Gruppe braucht Mitglieder.
channels-new = Neuer Kanal
channels-create = Kanal erstellen
channels-subscribers = Abonnenten
channel-readonly = Nur der Eigentümer kann posten
channel-readonly-note = Du abonnierst diesen Kanal - du kannst lesen, nicht posten.
chat-channel-sub = Kanal · schreibgeschützt
chat-channel-owner-sub = Kanal · du veröffentlichst
chat-group-sub = Gruppe · { $count } Mitglieder
e2ee-group = Für jedes Mitglied separat verschlüsselt (MLS)
svc-dating-people = Personen
me-font-size = Schriftgröße
me-font-size-hint = Skaliert die gesamte Oberfläche - praktisch auf kleinen Bildschirmen.

chats-group-tag = Gruppe
chats-channel-tag = Kanal

# --- hasło bazy ---
lock-title = Datenbank gesperrt
lock-sub = Passwort eingeben, um deine Chats zu entsperren.
lock-password = Passwort
lock-unlock = Entsperren
lock-wrong = Falsches Passwort. Versuche es erneut.
db-security = Schutz der Datenbank
db-security-hint = Die gesamte Datenbank (Identitäten, Schlüssel, Chats) wird mit ChaCha20-Poly1305 verschlüsselt; der Schlüssel wird aus deinem Passwort abgeleitet. Ohne Passwort sind die Daten nicht lesbar.
db-status-encrypted = Verschlüsselt
db-status-plain = Kein Passwort
db-password = Neues Passwort (min. 8 Zeichen)
db-password-confirm = Passwort wiederholen
db-set = Passwort setzen
db-change = Passwort ändern
db-remove = Passwort entfernen
db-lock-now = Jetzt sperren
db-saved = Passwort gesetzt. Es wird nach einem Neustart abgefragt.
db-removed = Passwort entfernt – die Datenbank wird unverschlüsselt gespeichert.
db-mismatch = Die Passwörter stimmen nicht überein.
db-too-short = Das Passwort muss mindestens 8 Zeichen haben.
db-failed = Das Passwort konnte nicht gespeichert werden.
db-warn = Achtung: Vergessenes Passwort bedeutet Datenverlust – es gibt keine Schlüsselkopie.

# --- podgląd mediów i plików ---
common-collapse = Einklappen
chat-text-expand = Volltext anzeigen
wall-pick-file = Datei wählen
chat-zoom-in = Vergrößern
chat-zoom-out = Verkleinern
chat-zoom-reset = Zoom zurücksetzen
chat-media-save = Speichern
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Person hinzufügen
groups-add = Hinzufügen

# --- eksport/import i czcionka ---
chats-filter-channels = Kanäle
me-font-smaller = Kleinere Schrift
me-font-bigger = Größere Schrift
transfer-title = Chat-Backup
transfer-hint = Exportiere Chats mit Medien in eine Binärdatei oder importiere sie auf einem anderen Gerät.
transfer-export = Export
transfer-export-all = Alles exportieren
transfer-import = Import
transfer-scope-all = Alle Chats
transfer-scope-chat = Dieser Chat
transfer-password = Dateipasswort (optional)
transfer-password-hint = Leer lassen, um ohne Passwort zu speichern.
transfer-download = Datei herunterladen
transfer-import-title = Chats importieren
transfer-file = Datenbankdatei
transfer-decode = Datei lesen
transfer-pick-chats = Chats zum Importieren wählen
transfer-import-selected = Ausgewählte importieren
transfer-done = Importierte Chats: { $count }
transfer-no-file = Wähle zuerst eine Datei.
transfer-bad-password = Datei konnte nicht gelesen werden (falsches Passwort oder beschädigt).
transfer-export-done = Datei zum Herunterladen bereit.

# --- serwery społeczności ---
server-new = Neuer Server
server-create = Server erstellen
server-channels = Kanäle
server-channels-count = Kanäle: { $count }
server-new-channel = Neuer Kanal
server-kind-text = Text
server-kind-announce = Ankündigungen
server-empty = Noch keine Server. Erstelle den ersten.
server-delete-confirm = Server „{ $name }“ löschen? Seine Kanäle bleiben als normale Chats.
server-permissions-hint = Rechte: Der Eigentümer erstellt Kanäle und löscht den Server; in „Ankündigungen“ schreibt nur der Eigentümer, in „Text“-Kanälen alle Mitglieder.
server-open = Öffnen
server-owner-tag = Eigentümer
server-no-channels = Noch keine Kanäle.
server-channel-kind = Kanaltyp
server-channel-readonly-hint = Hier schreibt nur der Eigentümer.
server-channel-text-hint = Alle Mitglieder schreiben.

chat-delete-message = Nachricht löschen
common-saved = Gespeichert

me-material = Oberflächenmaterial
me-material-hint = Das Aussehen von Karten, Sprechblasen und Navigationsleiste.
material-default = Standard
material-matte = Matt
material-glass = Liquid Glass
language-default = Standard ({ $language })
material-frosted = Milchglas
material-noir = Schwarzes Glas

thought-placeholder = Was gibt's Neues?
thought-send = Teilen

qr-save = QR-Code speichern
qr-saved = Gespeichert unter { $path }
contact-qr-load = QR-Code laden
contact-qr-invalid = Dieses Bild enthält keinen QR-Code.

a11y-enter-sends = Enter sendet die Nachricht
a11y-enter-sends-hint = Wenn aus, macht Enter eine neue Zeile (Shift+Enter immer).
a11y-high-contrast = Hoher Kontrast
a11y-high-contrast-hint = Stärkere Farben und Rahmen.
a11y-large-targets = Größere Schaltflächen
a11y-large-targets-hint = Größere Berührungsziele für Menschen mit eingeschränkter Motorik.
a11y-notifications = Benachrichtigungen
a11y-notifications-hint = Zeigt eine Systembenachrichtigung, wenn eine Nachricht ankommt, während die App im Hintergrund ist.
a11y-read-aloud = Nachrichten vorlesen
a11y-read-aloud-hint = Neue Nachrichten werden von der Sprachsynthese des Systems gesprochen.
a11y-read-message = Vorlesen
a11y-secure-screen = Screenshots blockieren
a11y-secure-screen-hint = Blendet Inhalte in Screenshots und der Vorschau der letzten Apps aus (FLAG_SECURE). Greift, wenn du zur App zurückkehrst.
chat-copy = Kopieren
chat-edit = Bearbeiten
chat-edited = bearbeitet
chat-record-stop = Aufnahme beenden
chat-reply = Antworten
chat-voice = Sprachnachricht
me-accessibility = Barrierefreiheit
me-updates = Updates
notify-test = Testbenachrichtigung senden
search-contacts = Kontakte
search-empty = Keine Ergebnisse.
search-messages = Nachrichten
search-placeholder = Kontakte und Nachrichten durchsuchen…
search-title = Suchen
update-available = Version {$version} ist verfügbar.
update-check = Nach Updates suchen
update-checking = Suche nach Updates…
update-current = Installierte Version: {$version}
update-error = Das Update konnte nicht geprüft oder heruntergeladen werden.
update-latest = Du hast die neueste Version.
update-ready = Heruntergeladen und geprüft. Installieren und neu starten?
update-restart = Installieren und neu starten
code-wrap = Zeilen umbrechen
code-unwrap = Umbruch aus

chat-files = Dateien
files-images = Fotos
files-videos = Videos
files-audio = Audio
files-documents = Dokumente
files-empty = Noch keine Dateien in dieser Unterhaltung.
files-download = Herunterladen

invites-title = Benachrichtigungen
invites-empty = Keine offenen Einladungen.
invite-from = Einladung von { $name }
invite-accept = Annehmen
invite-decline = Ablehnen

disappearing = Verschwindende Nachrichten
disappearing-hint = Nachrichten in diesem Chat verschwinden nach der gewählten Zeit (auf beiden Seiten, wenn beide sie setzen).
disappearing-off = Aus
disappearing-1h = 1 Stunde
disappearing-24h = 24 Stunden
disappearing-7d = 7 Tage

chat-play = Abspielen

feedback-title = Rückmeldung
feedback-hint = Fehler und Ideen gehen direkt an unser GitHub.
feedback-open = Etwas melden
feedback-type = Art
feedback-type-bug = Fehler
feedback-type-feature = Funktion
feedback-type-other = Sonstiges
feedback-subject = Betreff
feedback-body = Beschreibung
feedback-diagnostics = Diagnose anhängen
feedback-diagnostics-hint = Version, Plattform und Sprache werden dem Bericht hinzugefügt.
feedback-open-github = Auf GitHub öffnen

contact-block = Blockieren
contact-unblock = Entsperren

preview-title = Vorschau
preview-them = Hey! Wie läuft’s?
preview-me = Super – so wird der Chat aussehen.
me-theme-hint = Das Thema ändert die Farben der ganzen App – die Vorschau oben zeigt es live.

app-lock = App-Sperre
app-lock-hint = Schütze die App mit einer PIN. Die Datenbankverschlüsselung ist unabhängig.
app-lock-on = Die App-Sperre ist aktiv.
app-lock-off = Aus
app-lock-timeout = Sperren nach
app-pin = PIN (4-8 Ziffern)
app-pin-confirm = PIN wiederholen
app-pin-set = PIN festlegen
app-pin-remove = Sperre entfernen
app-pin-too-short = Die PIN muss 4-8 Ziffern haben.
app-pin-mismatch = Die PINs stimmen nicht überein.
app-locked-title = App gesperrt
app-locked-sub = Gib deine PIN ein, um fortzufahren.
app-pin-wrong = Falsche PIN.
app-unlock = Entsperren

presence-online = Online
presence-just-now = Zuletzt online: gerade eben
presence-last-seen = Zuletzt online vor { $time }
chats-mark-read = Als gelesen markieren
attach-media = Foto oder Video
attach-file = Datei
attach-location = Standort
app-unlock-biometric = Mit Fingerabdruck entsperren

media-unavailable = Attachment unavailable
poll-new = Neue Umfrage
poll-question = Frage
poll-option = Option { $n }
poll-add-option = Option hinzufügen
poll-create = Umfrage erstellen
poll-votes = Stimmen: { $n }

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
me-avatar-change = Avatar ändern
me-avatar-remove = Avatar entfernen
compression-avatar = Profilbild
compression-avatar-enable = Avatar komprimieren (WebP lossless)
compression-avatar-enable-hint = Profilbilder werden verkleinert und als verlustfreies WebP gespeichert. Du kannst dies für Profilbilder deaktivieren.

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
