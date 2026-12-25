locale-name = Italiano
settings = Impostazioni

profile = Profilo
    .avatar = Foto profilo
    .avatar-change = Cambia foto profilo
    .avatar-remove = Rimuovi foto profilo
    .status-online = Attivo ora

chat-last-seen = { $minutes ->
    [0] Attivo poco fa
    [1] Attivo un minuto fa
   *[other] Attivo { $minutes } minuti fa
}

copy = Copia
copied = Copiato

account = Account
appearance = Aspetto

# --- navigazione ---
nav-chats = Chat
nav-contacts = Contatti
nav-discover = Scopri
nav-communities = Community
nav-me = Io

# --- comune ---
common-cancel = Annulla
common-save = Salva
common-back = Indietro

# --- primo avvio ---
onboarding-badge = Privato. Senza server. Gratis.
onboarding-title = La tua identità è tua
onboarding-sub = FearlessChat è un messenger locale: i dati restano su questo dispositivo e i messaggi viaggiano sulla mixnet Nym. Crea la tua prima identità.
onboarding-name = Come ti chiamiamo?
onboarding-name-ph = es. Alex
onboarding-create = Crea identità
onboarding-note = Senza email, numero di telefono o password. Puoi avere più identità e passare dall'una all'altra.

# --- chat ---
chats-title = Chat
chats-empty-title = Silenzio…
chats-empty-body = Non hai ancora conversazioni. Aggiungi un contatto con il suo indirizzo Nym — il tuo è in Contatti.
chats-add = Aggiungi contatto
chats-you-prefix = Tu:

# --- conversazione ---
chat-private = Chat privata sulla mixnet
chat-preview-mode = Anteprima senza mixnet
chat-placeholder = Scrivi un messaggio…
chat-send = Invia
chat-empty = L'inizio della vostra conversazione. Scrivi qualcosa di carino.
chat-delivery-pending = invio…
chat-delivery-sent = consegnato alla mixnet
chat-delivery-failed = invio fallito
chat-delivery-local = solo locale (anteprima)

# --- contatti ---
contacts-title = Contatti
contacts-your-address = Il tuo indirizzo Nym
contacts-your-address-hint = Condividi questo indirizzo o il QR code con chi vuoi sentire. L'indirizzo appartiene a questo dispositivo, non a un account cloud.
contacts-address-loading = L'indirizzo apparirà quando la mixnet sarà connessa.
contacts-copy-address = Copia indirizzo
contacts-list-title = I tuoi contatti
contacts-empty = Nessun contatto in questa identità. Aggiungi qualcuno tramite l'indirizzo Nym o fai scansionare il tuo QR.
contacts-add = Aggiungi contatto
contacts-delete = Elimina contatto
contacts-note = Nota

contact-add-title = Nuovo contatto
contact-name = Nome
contact-name-ph = es. Ola
contact-address = Indirizzo Nym o invito
contact-address-ph = souls://chat/… oppure solo l'indirizzo
contact-address-hint = Puoi incollare l'invito intero — l'app estrae l'indirizzo.
contact-note-ph = Nota (opzionale)
contact-err-invalid = Non sembra un indirizzo Nym valido.
contact-err-duplicate = Questo contatto esiste già in questa identità.

# --- scopri / Iskra ---
discover-title = Scopri
discover-badge = Modulo incontri • anteprima
discover-demo-title = Incontri senza server centrale
discover-demo-body = Sotto c'è un'anteprima funzionante del mazzo con profili demo. Nella versione completa i profili sono uno strato opzionale sopra l'identità, e match e chat passano dalla mixnet.
discover-like = Mi piace
discover-pass = Passa
discover-liked-note = Mi piace salvato (demo). Match e chat arriveranno col modulo.
discover-end-title = Per ora è tutto
discover-end-body = Era un'anteprima del mazzo. Nel modulo vero i profili vengono da persone che hanno condiviso la propria scheda di proposito.
discover-again = Ricomincia
discover-progress = Profilo { $current } di { $total }

# --- community ---
communities-title = Community
communities-status = In progettazione
communities-lead = La parte pubblica di FearlessChat su protocolli aperti — senza server da mantenere.
communities-nostr-title = Profilo portabile (Nostr)
communities-nostr-body = La tua identità è una coppia di chiavi. Profilo, follower e post li porti con te in qualsiasi app Nostr — anche da qui, senza chiedere permesso.
communities-groups-title = Gruppi e canali
communities-groups-body = Community moderate localmente dai membri, con crittografia end-to-end per le conversazioni private. Nessun censore globale e nessun singolo punto di guasto.
communities-media-title = Media
communities-media-body = Foto e file non passano nella mixnet. Saranno cifrati sul dispositivo e conservati altrove — dalla mixnet passano solo un riferimento e la chiave.
communities-note = Ambito e ordine dei lavori: docs/ARCHITECTURE.md.

# --- portafoglio ---
wallet-title = Portafoglio
wallet-status = In progettazione
wallet-lead = Pagamenti P2P senza intermediario — previsti come Lightning non custodial (Nostr Wallet Connect / LNURL). L'app non custodisce mai i tuoi fondi.
wallet-lightning-title = Pagamenti e mance
wallet-lightning-body = Pagare e ricevere col tuo portafoglio Lightning. Nessun saldo in FearlessChat, nessun fondo bloccato.
wallet-legal-title = Prima che diventi serio
wallet-legal-body = Intermediare pagamenti comporta obblighi normativi (KYC/AML), tasse e regole degli store. Prima la decisione legale, poi il codice — niente saldi finti.
wallet-note = Dettagli e decisioni aperte: docs/ARCHITECTURE.md, sezione «Pagamenti».
wallet-row = Portafoglio
wallet-row-sub = Pagamenti P2P — presto

# --- io / profilo ---
me-title = Io
me-identity = La tua identità
me-identities = Identità
me-add-identity = Aggiungi identità
me-edit = Modifica profilo
me-name = Nome
me-bio = Su di me
me-bio-ph = Qualche parola su di te (opzionale)
me-save = Salva profilo
me-saved = Salvato
me-verified = Verificata
me-not-verified = Non verificata
me-verification-title = Verifica dell'identità
me-verification-status = In preparazione
me-verification-body = Il badge «verified» apparirà solo dopo che un emittente fidato (es. mObywatel / eIDAS) avrà controllato il documento, e sarà firmato crittograficamente. Un semplice campo del profilo non prova nulla, quindi non ne mostriamo.
me-network = Connessione
me-address-none = L'indirizzo Nym non è ancora pronto.
me-local-title = I tuoi dati restano qui
me-local-body = Identità, contatti e cronologia sono salvati solo su questo dispositivo. Non c'è un server FearlessChat, un account cloud né una copia fuori dal tuo controllo.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + mixnet Nym

# --- aggiungi identità ---
identity-add-title = Nuova identità
identity-name-ph = es. Alex — privato
identity-create = Crea identità

qr-error = Impossibile generare il QR code.

# --- stato rete ---
net-starting = Avvio…
net-connecting = Connessione…
net-ready = Connesso
net-error = Disconnesso
net-preview = Anteprima

# --- giorni ---
day-today = Oggi
day-yesterday = Ieri

# --- modale / chat ---
modal-close = Chiudi
chat-not-found = Conversazione non trovata
contacts-delete-confirm = Eliminare il contatto «{ $name }» con la sua cronologia? Non si può annullare.

# --- E2EE / MLS ---
e2ee-ready = Cifrato end-to-end (MLS)
e2ee-waiting = In attesa dell'altra parte — i messaggi aspetteranno.
e2ee-retry = Riprova

# --- hub servizi / scopri ---
discover-hub-lead = Attiva i servizi che vuoi avere a portata di mano. La barra in basso cambia con loro.
service-dating = Incontri
service-dating-desc = Mazzo di profili, mi piace e match. Strato opzionale sopra la tua identità.
service-social = Community
service-social-desc = Profili pubblici, post e gruppi su protocolli aperti (Nostr / MLS).
service-auctions = Aste
service-inpost = InPost
service-auctions-desc = Comprare e vendere senza intermediario. Modulo in preparazione.
service-inpost-desc = Pacchi e locker. Servizio esterno previsto.
service-ready = Disponibile
service-soon = Presto
service-open = Apri
service-enable = Attiva
service-back = Torna ai servizi
service-planned-title = In preparazione
service-planned-body = Questo modulo non ha ancora una funzione. Invece di una finta mostriamo il piano in docs/ARCHITECTURE.md.
service-about-title = Sul modulo
service-about-body = Ambito e ordine dei lavori: docs/ARCHITECTURE.md nel repository.

svc-dating-deck = Mazzo
svc-dating-liked = Piaciuti
svc-about = Info
svc-social-feed = Canali
svc-auctions-screen = Aste
svc-inpost-screen = Pacchi
discover-liked-empty = Non hai ancora messo mi piace a nulla.

# --- io / impostazioni ---
me-settings-sub = Identità, tema, lingua e privacy.
me-identities-hint = Tocca un'identità per modificarla. Tienila premuta per cambiarla.
me-theme = Tema
me-language = Lingua
me-language-hint = Le traduzioni mancanti sono completate in inglese.
identity-edit-title = Modifica identità

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- chat: estensioni ---
chat-self-sub = Note solo su questo dispositivo
chat-self-banner = È una conversazione con te stesso — nulla esce da questo dispositivo.
chat-emoji = Emoji
chat-attach = Allega un file
chat-file-too-big = File troppo grande (limite 32 KB via mixnet).
chat-file-open = Apri

service-disable = Disattiva

chat-wallpaper = Sfondo della chat
wall-default = Predefinito
wall-aurora = Aurora
wall-dusk = Crepuscolo
wall-mint = Menta
wall-rose = Rosa
wall-amber = Ambra

me-stats = Conversazioni su questo dispositivo
me-stats-hint = La dimensione include il contenuto dei messaggi e gli allegati nel database locale.
me-stats-line = { $count ->
    [one] { $count } messaggio • { $size }
   *[other] { $count } messaggi • { $size }
}

# --- uzupełnienie tłumaczeń ---
settings-account = Account
settings-appearance = Aspetto
settings-language = Lingua
settings-privacy = Privacy e sicurezza
settings-accessibility = Accessibilità
settings-data = Dati
me-accent = Colore d'accento
me-accent-hint = Ricolora pulsanti, badge e sfumature in ogni tema.
me-accent-default = Predefinito del tema
me-reset = Reimposta
chats-filter-all = Tutte
chats-filter-unread = Non lette
chats-filter-people = Persone
chats-filter-empty = Nessun risultato per questo filtro.
chats-section-notes = Note
chats-section-people = Persone
chats-self-tag = Tu
wall-custom = Colore personalizzato
discover-block = Blocca
discover-swipe-hint = Trascina la scheda a sinistra o a destra.
people-meet-title = Conoscere persone
people-meet-body = Le chat casuali (tipo Omegle) hanno bisogno di un punto d'incontro dove due persone online si trovano. Piano: una lobby su un relay aperto + segnalazione sulla mixnet, con audio/video direttamente P2P (WebRTC).
people-block-title = Blocchi
people-block-body = Una persona bloccata non ricompare né nel mazzo né nelle chat. Il blocco funziona per identità e, in futuro, per documento verificato.
people-block-tag = blocco • identità
people-note = Piano completo: docs/ARCHITECTURE.md.
settings-all = Tutto
settings-all-hint = Ogni impostazione in un unico posto. Scegli una scheda sopra per filtrare.
me-surname = Cognome
me-identity-delete = Elimina identità
me-identity-delete-confirm = Eliminare l'identità «{ $name }»? Contatti, chiavi e tutta la cronologia verranno rimossi. Non si può annullare.
me-sensitive = Dati sensibili
me-sensitive-local = solo locale
me-sensitive-hint = Salvati solo nel database su questo dispositivo (mai inviati alla rete). Non inserire CVV o PIN.
me-sensitive-empty = Ancora nulla di salvato.
me-sensitive-label = Etichetta (es. carta d'identità)
me-sensitive-value = Valore
me-sensitive-add = Salva localmente
me-controls = Controlli
privacy-block-gifs = Blocca GIF dagli sconosciuti
privacy-block-gifs-hint = Le GIF di chi non è nei tuoi contatti appaiono come link semplice (protezione dagli attacchi via media).
privacy-reduce-motion = Riduci animazioni
privacy-reduce-motion-hint = Disattiva animazioni e transizioni — risparmia batteria sui dispositivi più deboli.
privacy-compact = Layout compatto
privacy-compact-hint = Spazi più stretti, più contenuto sullo schermo.
me-security = Sicurezza
me-security-e2ee = Cifratura dei messaggi
me-security-mls = le chiavi restano sui tuoi dispositivi
me-security-ciphersuite = Ciphersuite
me-security-transport = Trasporto
me-security-groups = Chat cifrate pronte
me-security-local = Database locale
me-security-local-value = file binario sul dispositivo, non cifrato a riposo
me-security-note = Lo stato deriva dai dati attuali. La cifratura end-to-end protegge il contenuto in transito; il prossimo passo è cifrare il file del database con una password.
story-yours = La tua storia
story-new-title = Nuova storia
story-body = Contenuto
story-body-ph = Cosa vuoi mostrare per un po'?
story-ttl = Visibile per
story-ttl-15m = 15 min
story-ttl-1h = 1 ora
story-ttl-6h = 6 ore
story-ttl-24h = 24 ore
story-ttl-48h = 48 ore
story-ttl-7d = 7 giorni
story-publish = Pubblica
story-expired = scaduta
story-expires-in = Scade tra { $time }
common-delete = Elimina
common-close = Chiudi
chats-section-groups = Gruppi
chats-groups-hint = Ogni chat con MLS stabilito è un gruppo crittografico. Gruppi con più persone: in programma.
chat-wall-too-big = Il file dello sfondo è troppo grande (limite 2 MB).
chat-media-expand = Ingrandisci
wall-media = Sfondo da file
wall-pick-image = Immagine
wall-pick-video = Video
wall-clear = Rimuovi sfondo
call-audio = Chiamata audio
call-video = Videochiamata
call-preview-ok = Fotocamera e microfono funzionano.
call-preview-err = Impossibile avviare fotocamera/microfono: { $error }
call-preview-wait = Avvio anteprima...
call-note = Questa è un'anteprima locale. Una chiamata P2P con l'altra persona richiede la segnalazione WebRTC ed è in preparazione.
wallet-add-card = Aggiungi carta
wallet-card-default = La mia carta
wallet-cards-empty = Nessuna carta salvata.
wallet-card-label = Etichetta
wallet-card-number = Numero carta
wallet-card-expiry = Valida fino a (MM/AA)
wallet-card-save = Salva carta
service-blog = Blog
service-blog-desc = Articoli su privacy, funzioni e dove sta andando l'app.
service-news = Notizie
service-news-desc = Aggiornamenti brevi su progetto, rete e sicurezza.
svc-blog-posts = Articoli
svc-news-feed = Notizie
service-demo-note = Contenuti demo — mostrano il layout. Un feed vero arriverà con la rete.
blog-read-more = Leggi di più
chats-filter-groups = Gruppi
chats-section-channels = Canali
groups-new = Nuovo gruppo
groups-create = Crea gruppo
groups-name = Nome
groups-members = Membri
groups-no-contacts = Aggiungi prima un contatto: un gruppo ha bisogno di membri.
channels-new = Nuovo canale
channels-create = Crea canale
channels-subscribers = Iscritti
channel-readonly = Solo il proprietario può pubblicare
channel-readonly-note = Sei iscritto a questo canale: puoi leggere, non pubblicare.
chat-channel-sub = Canale · sola lettura
chat-channel-owner-sub = Canale · pubblichi tu
chat-group-sub = Gruppo · { $count } membri
e2ee-group = Cifrato separatamente per ogni membro (MLS)
svc-dating-people = Persone
me-font-size = Dimensione carattere
me-font-size-hint = Scala tutta l'interfaccia — comodo sugli schermi piccoli.

chats-group-tag = Gruppo
chats-channel-tag = Canale

# --- hasło bazy ---
lock-title = Database bloccata
lock-sub = Inserisci la password per sbloccare le chat.
lock-password = Password
lock-unlock = Sblocca
lock-wrong = Password errata. Riprova.
db-security = Protezione del database
db-security-hint = L’intero database (identità, chiavi, chat) è cifrato con ChaCha20-Poly1305 usando una chiave derivata dalla tua password. Senza di essa i dati non sono leggibili.
db-status-encrypted = Cifrato
db-status-plain = Nessuna password
db-password = Nuova password (min. 8 caratteri)
db-password-confirm = Ripeti la password
db-set = Imposta password
db-change = Cambia password
db-remove = Rimuovi password
db-lock-now = Blocca ora
db-saved = Password impostata. Verrà chiesta dopo il riavvio.
db-removed = Password rimossa: il database viene salvato non cifrato.
db-mismatch = Le password non coincidono.
db-too-short = La password deve avere almeno 8 caratteri.
db-failed = Impossibile salvare la password.
db-warn = Attenzione: password dimenticata = dati persi, non esiste una copia della chiave.

# --- podgląd mediów i plików ---
common-collapse = Comprimi
chat-text-expand = Mostra tutto il testo
wall-pick-file = Scegli file
chat-zoom-in = Ingrandisci
chat-zoom-out = Riduci
chat-zoom-reset = Reimposta zoom
chat-media-save = Salva
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Aggiungi persona
groups-add = Aggiungi

# --- eksport/import i czcionka ---
chats-filter-channels = Canali
me-font-smaller = Testo più piccolo
me-font-bigger = Testo più grande
transfer-title = Backup delle chat
transfer-hint = Esporta le chat con i media in un unico file binario oppure importale su un altro dispositivo.
transfer-export = Esporta
transfer-export-all = Esporta tutto
transfer-import = Importa
transfer-scope-all = Tutte le chat
transfer-scope-chat = Questa chat
transfer-password = Password del file (facoltativa)
transfer-password-hint = Lascia vuoto per salvare senza password.
transfer-download = Scarica file
transfer-import-title = Importa chat
transfer-file = File del database
transfer-decode = Leggi file
transfer-pick-chats = Scegli le chat da importare
transfer-import-selected = Importa selezionate
transfer-done = Chat importate: { $count }
transfer-no-file = Prima scegli un file.
transfer-bad-password = Impossibile leggere il file (password errata o file danneggiato).
transfer-export-done = File pronto per il download.

# --- serwery społeczności ---
server-new = Nuovo server
server-create = Crea server
server-channels = Canali
server-channels-count = Canali: { $count }
server-new-channel = Nuovo canale
server-kind-text = Testo
server-kind-announce = Annunci
server-empty = Nessun server. Creane il primo.
server-delete-confirm = Eliminare il server „{ $name }”? I suoi canali restano come chat normali.
server-permissions-hint = Permessi: il proprietario crea canali ed elimina il server; in „Annunci” pubblica solo il proprietario, nei canali „Testo” scrivono tutti i membri.
server-open = Apri
server-owner-tag = Proprietario
server-no-channels = Nessun canale.
server-channel-kind = Tipo di canale
server-channel-readonly-hint = Qui pubblica solo il proprietario.
server-channel-text-hint = Scrivono tutti i membri.

chat-delete-message = Elimina messaggio
common-saved = Salvato

me-material = Materiale delle superfici
me-material-hint = L'aspetto di schede, fumetti e barra di navigazione.
material-default = Predefinito
material-matte = Opaco
material-glass = Vetro liquido
language-default = Predefinito ({ $language })
material-frosted = Vetro smerigliato
material-noir = Vetro nero

thought-placeholder = Che succede?
thought-send = Condividi

qr-save = Salva codice QR
qr-saved = Salvato in { $path }
contact-qr-load = Carica codice QR
contact-qr-invalid = Questa immagine non contiene un codice QR.

a11y-enter-sends = Invio invia il messaggio
a11y-enter-sends-hint = Se disattivato, Invio crea una nuova riga (Maiusc+Invio sempre).
a11y-high-contrast = Contrasto elevato
a11y-high-contrast-hint = Colori e bordi più marcati.
a11y-large-targets = Pulsanti più grandi
a11y-large-targets-hint = Aree tattili più grandi per chi ha limitazioni motorie.
a11y-notifications = Notifiche
a11y-notifications-hint = Mostra una notifica di sistema quando arriva un messaggio e l'app è in background.
a11y-read-aloud = Leggi i messaggi ad alta voce
a11y-read-aloud-hint = I nuovi messaggi sono letti dalla sintesi vocale di sistema.
a11y-read-message = Leggi ad alta voce
a11y-secure-screen = Blocca screenshot
a11y-secure-screen-hint = Nasconde il contenuto negli screenshot e nell'anteprima delle app recenti (FLAG_SECURE). Si applica al rientro nell'app.
chat-copy = Copia
chat-edit = Modifica
chat-edited = modificato
chat-record-stop = Interrompi registrazione
chat-reply = Rispondi
chat-voice = Messaggio vocale
me-accessibility = Accessibilità
me-updates = Aggiornamenti
notify-test = Invia una notifica di prova
search-contacts = Contatti
search-empty = Nessun risultato.
search-messages = Messaggi
search-placeholder = Cerca contatti e messaggi…
search-title = Cerca
update-available = La versione {$version} è disponibile.
update-check = Controlla aggiornamenti
update-checking = Controllo aggiornamenti…
update-current = Versione installata: {$version}
update-error = Impossibile controllare o scaricare l'aggiornamento.
update-latest = Hai l'ultima versione.
update-ready = Scaricato e verificato. Installare e riavviare?
update-restart = Installa e riavvia
code-wrap = A capo
code-unwrap = Senza a capo

chat-files = File
files-images = Foto
files-videos = Video
files-audio = Audio
files-documents = Documenti
files-empty = Nessun file in questa conversazione.
files-download = Scarica

invites-title = Notifiche
invites-empty = Nessun invito in sospeso.
invite-from = Invito da { $name }
invite-accept = Accetta
invite-decline = Rifiuta

disappearing = Messaggi a scomparsa
disappearing-hint = I messaggi di questa chat scompaiono dopo il tempo scelto (su entrambi i lati se entrambi lo impostano).
disappearing-off = Disattivato
disappearing-1h = 1 ora
disappearing-24h = 24 ore
disappearing-7d = 7 giorni

chat-play = Riproduci

feedback-title = Feedback
feedback-hint = Bug e idee vanno direttamente sul nostro GitHub.
feedback-open = Segnala qualcosa
feedback-type = Tipo
feedback-type-bug = Bug
feedback-type-feature = Funzione
feedback-type-other = Altro
feedback-subject = Oggetto
feedback-body = Descrizione
feedback-diagnostics = Allega diagnostica
feedback-diagnostics-hint = Versione, piattaforma e lingua vengono aggiunte al report.
feedback-open-github = Apri su GitHub

contact-block = Blocca
contact-unblock = Sblocca

preview-title = Anteprima
preview-them = Ciao! Come va?
preview-me = Ottimo: ecco come apparirà la chat.
me-theme-hint = Il tema cambia i colori di tutta l’app: l’anteprima sopra si aggiorna dal vivo.

app-lock = Blocco app
app-lock-hint = Proteggi l’app con un PIN. La cifratura del database è indipendente.
app-lock-on = Il blocco è attivo.
app-lock-off = Disattivato
app-lock-timeout = Blocca dopo
app-pin = PIN (4-8 cifre)
app-pin-confirm = Ripeti il PIN
app-pin-set = Imposta PIN
app-pin-remove = Rimuovi blocco
app-pin-too-short = Il PIN deve avere 4-8 cifre.
app-pin-mismatch = I PIN non coincidono.
app-locked-title = App bloccata
app-locked-sub = Inserisci il PIN per continuare.
app-pin-wrong = PIN errato.
app-unlock = Sblocca

presence-online = Online
presence-just-now = Ultimo accesso poco fa
presence-last-seen = Ultimo accesso { $time } fa
chats-mark-read = Segna come letto
attach-media = Foto o video
attach-file = File
attach-location = Posizione
app-unlock-biometric = Sblocca con impronta

media-unavailable = Attachment unavailable
poll-new = Nuovo sondaggio
poll-question = Domanda
poll-option = Opzione { $n }
poll-add-option = Aggiungi opzione
poll-create = Crea sondaggio
poll-votes = Voti: { $n }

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
me-avatar-change = Cambia avatar
me-avatar-remove = Rimuovi avatar
compression-avatar = Foto profilo
compression-avatar-enable = Comprimi avatar (WebP lossless)
compression-avatar-enable-hint = Le foto profilo vengono ridimensionate e salvate come WebP lossless. Puoi disattivarlo per la foto profilo.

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
