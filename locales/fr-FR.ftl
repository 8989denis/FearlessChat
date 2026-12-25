locale-name = Français
settings = Réglages

profile = Profil
    .avatar = Photo de profil
    .avatar-change = Changer la photo
    .avatar-remove = Supprimer la photo
    .status-online = Actif maintenant

chat-last-seen = { $minutes ->
    [0] Actif à l'instant
    [1] Actif il y a une minute
   *[other] Actif il y a { $minutes } minutes
}

copy = Copier
copied = Copié

account = Compte
appearance = Apparence

# --- navigation ---
nav-chats = Discussions
nav-contacts = Contacts
nav-discover = Découvrir
nav-communities = Communautés
nav-me = Moi

# --- commun ---
common-cancel = Annuler
common-save = Enregistrer
common-back = Retour

# --- premier lancement ---
onboarding-badge = Privé. Sans serveur. Gratuit.
onboarding-title = Ton identité t'appartient
onboarding-sub = FearlessChat est un messager local : les données restent sur cet appareil et les messages passent par le mixnet Nym. Crée ta première identité.
onboarding-name = Comment devons-nous t'appeler ?
onboarding-name-ph = ex. Alex
onboarding-create = Créer une identité
onboarding-note = Sans e-mail, téléphone ni mot de passe. Tu peux avoir plusieurs identités et basculer entre elles.

# --- discussions ---
chats-title = Discussions
chats-empty-title = Silence…
chats-empty-body = Aucune conversation pour l'instant. Ajoute un contact par son adresse Nym — la tienne est dans Contacts.
chats-add = Ajouter un contact
chats-you-prefix = Toi :

# --- conversation ---
chat-private = Discussion privée via le mixnet
chat-preview-mode = Aperçu sans mixnet
chat-placeholder = Écrire un message…
chat-send = Envoyer
chat-empty = Le début de votre conversation. Dis quelque chose de gentil.
chat-delivery-pending = envoi…
chat-delivery-sent = remis au mixnet
chat-delivery-failed = échec de l'envoi
chat-delivery-local = local seulement (aperçu)

# --- contacts ---
contacts-title = Contacts
contacts-your-address = Ton adresse Nym
contacts-your-address-hint = Partage cette adresse ou ce QR code avec la personne à qui tu veux parler. L'adresse appartient à cet appareil, pas à un compte cloud.
contacts-address-loading = L'adresse apparaîtra une fois le mixnet connecté.
contacts-copy-address = Copier l'adresse
contacts-list-title = Tes contacts
contacts-empty = Aucun contact dans cette identité. Ajoute quelqu'un par son adresse Nym ou fais scanner ton QR code.
contacts-add = Ajouter un contact
contacts-delete = Supprimer le contact
contacts-note = Note

contact-add-title = Nouveau contact
contact-name = Nom
contact-name-ph = ex. Ola
contact-address = Adresse Nym ou invitation
contact-address-ph = souls://chat/… ou l'adresse seule
contact-address-hint = Tu peux coller l'invitation entière — l'appli extrait l'adresse.
contact-note-ph = Note (facultatif)
contact-err-invalid = Cela ne ressemble pas à une adresse Nym valide.
contact-err-duplicate = Ce contact existe déjà dans cette identité.

# --- découvrir / Iskra ---
discover-title = Découvrir
discover-badge = Module de rencontres • aperçu
discover-demo-title = Rencontres sans serveur central
discover-demo-body = Ci-dessous un aperçu fonctionnel du deck avec des profils de démo. En version complète, les profils de rencontre sont une couche optionnelle au-dessus de l'identité, et les matchs et le chat passent par le mixnet.
discover-like = J'aime
discover-pass = Passer
discover-liked-note = J'aime enregistré (démo). Les matchs et le chat arriveront avec le module.
discover-end-title = C'est tout pour l'instant
discover-end-body = C'était un aperçu du deck. Dans le vrai module, les profils viennent de gens qui ont partagé leur carte en connaissance de cause.
discover-again = Recommencer
discover-progress = Profil { $current } sur { $total }

# --- communautés ---
communities-title = Communautés
communities-status = En conception
communities-lead = La partie publique de FearlessChat sur des protocoles ouverts — sans serveur à maintenir.
communities-nostr-title = Profil portable (Nostr)
communities-nostr-body = Ton identité est une paire de clés. Profil, abonnés et publications t'emportes dans n'importe quelle appli Nostr — aussi depuis ici, sans demander la permission.
communities-groups-title = Groupes et canaux
communities-groups-body = Communautés modérées localement par leurs membres, avec chiffrement de bout en bout des échanges privés. Sans censeur global ni point de défaillance unique.
communities-media-title = Médias
communities-media-body = Photos et fichiers ne passent pas dans le mixnet. Ils seront chiffrés sur l'appareil et stockés ailleurs — seul un pointeur et une clé passent par le mixnet.
communities-note = Portée et ordre des travaux : docs/ARCHITECTURE.md.

# --- portefeuille ---
wallet-title = Portefeuille
wallet-status = En conception
wallet-lead = Paiements P2P sans intermédiaire — prévus en Lightning non dépositaire (Nostr Wallet Connect / LNURL). L'appli ne détient jamais tes fonds.
wallet-lightning-title = Paiements et pourboires
wallet-lightning-body = Payer et recevoir via ton propre portefeuille Lightning. Pas de solde dans FearlessChat, pas de fonds bloqués.
wallet-legal-title = Avant que ça devienne sérieux
wallet-legal-body = L'intermédiation de paiements implique des obligations réglementaires (KYC/AML), des taxes et les règles des stores. D'abord la décision juridique, ensuite le code — pas de faux soldes.
wallet-note = Détails et décisions ouvertes : docs/ARCHITECTURE.md, section « Paiements ».
wallet-row = Portefeuille
wallet-row-sub = Paiements P2P — bientôt

# --- moi / profil ---
me-title = Moi
me-identity = Ton identité
me-identities = Identités
me-add-identity = Ajouter une identité
me-edit = Modifier le profil
me-name = Nom
me-bio = À propos
me-bio-ph = Quelques mots sur toi (facultatif)
me-save = Enregistrer le profil
me-saved = Enregistré
me-verified = Vérifiée
me-not-verified = Non vérifiée
me-verification-title = Vérification d'identité
me-verification-status = En préparation
me-verification-body = Le badge « verified » n'apparaîtra qu'après vérification de ta pièce par un émetteur de confiance (p. ex. mObywatel / eIDAS) et sera signé cryptographiquement. Un simple champ de profil ne prouve rien, donc nous n'en affichons pas.
me-network = Connexion
me-address-none = L'adresse Nym n'est pas encore prête.
me-local-title = Tes données restent ici
me-local-body = Identités, contacts et historique sont stockés uniquement sur cet appareil. Pas de serveur FearlessChat, pas de compte cloud, pas de copie hors de ton contrôle.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + mixnet Nym

# --- ajouter une identité ---
identity-add-title = Nouvelle identité
identity-name-ph = ex. Alex — privé
identity-create = Créer une identité

qr-error = Impossible de générer le QR code.

# --- état du réseau ---
net-starting = Démarrage…
net-connecting = Connexion…
net-ready = Connecté
net-error = Déconnecté
net-preview = Aperçu

# --- jours ---
day-today = Aujourd'hui
day-yesterday = Hier

# --- modal / chat ---
modal-close = Fermer
chat-not-found = Conversation introuvable
contacts-delete-confirm = Supprimer le contact « { $name } » avec son historique ? Cette action est irréversible.

# --- E2EE / MLS ---
e2ee-ready = Chiffré de bout en bout (MLS)
e2ee-waiting = En attente de l'autre côté — les messages patienteront.
e2ee-retry = Réessayer

# --- hub de services / découvrir ---
discover-hub-lead = Active les services que tu veux avoir sous la main. La barre du bas change avec eux.
service-dating = Rencontres
service-dating-desc = Deck de profils, j'aime et matchs. Couche optionnelle au-dessus de ton identité.
service-social = Communautés
service-social-desc = Profils publics, publications et groupes sur des protocoles ouverts (Nostr / MLS).
service-auctions = Enchères
service-inpost = InPost
service-auctions-desc = Acheter et vendre sans intermédiaire. Module en préparation.
service-inpost-desc = Colis et points relais. Service externe prévu.
service-ready = Disponible
service-soon = Bientôt
service-open = Ouvrir
service-enable = Activer
service-back = Retour aux services
service-planned-title = En préparation
service-planned-body = Ce module n'a pas encore de fonction. Plutôt qu'une maquette, nous montrons le plan dans docs/ARCHITECTURE.md.
service-about-title = À propos du module
service-about-body = Portée et ordre des travaux : docs/ARCHITECTURE.md dans le dépôt.

svc-dating-deck = Deck
svc-dating-liked = Aimés
svc-about = Info
svc-social-feed = Canaux
svc-auctions-screen = Enchères
svc-inpost-screen = Colis
discover-liked-empty = Tu n'as encore rien aimé.

# --- moi / réglages ---
me-settings-sub = Identités, thème, langue et confidentialité.
me-identities-hint = Clique une identité pour la modifier. Maintiens pour basculer.
me-theme = Thème
me-language = Langue
me-language-hint = Les traductions manquantes sont remplacées par l'anglais.
identity-edit-title = Modifier l'identité

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- chat : extensions ---
chat-self-sub = Notes sur cet appareil uniquement
chat-self-banner = C'est une conversation avec toi-même — rien ne quitte cet appareil.
chat-emoji = Emoji
chat-attach = Joindre un fichier
chat-file-too-big = Fichier trop volumineux (limite 32 Ko via le mixnet).
chat-file-open = Ouvrir

service-disable = Désactiver

chat-wallpaper = Fond de discussion
wall-default = Par défaut
wall-aurora = Aurore
wall-dusk = Crépuscule
wall-mint = Menthe
wall-rose = Rose
wall-amber = Ambre

me-stats = Conversations sur cet appareil
me-stats-hint = La taille inclut le contenu des messages et les pièces jointes de la base locale.
me-stats-line = { $count ->
    [one] { $count } message • { $size }
   *[other] { $count } messages • { $size }
}

# --- uzupełnienie tłumaczeń ---
settings-account = Compte
settings-appearance = Apparence
settings-language = Langue
settings-privacy = Confidentialité et sécurité
settings-accessibility = Accessibilité
settings-data = Données
me-accent = Couleur d'accent
me-accent-hint = Recolore les boutons, badges et dégradés dans tous les thèmes.
me-accent-default = Par défaut du thème
me-reset = Réinitialiser
chats-filter-all = Tout
chats-filter-unread = Non lus
chats-filter-people = Personnes
chats-filter-empty = Rien ne correspond au filtre.
chats-section-notes = Notes
chats-section-people = Personnes
chats-self-tag = Toi
wall-custom = Couleur personnalisée
discover-block = Bloquer
discover-swipe-hint = Fais glisser la carte à gauche ou à droite.
people-meet-title = Rencontrer des gens
people-meet-body = Les discussions aléatoires (comme Omegle) ont besoin d'un point de rencontre où deux personnes en ligne se trouvent. Plan : un salon sur un relais ouvert + signalisation via le mixnet, avec audio/vidéo directement en P2P (WebRTC).
people-block-title = Blocages
people-block-body = Une personne bloquée ne revient ni dans le deck ni dans les discussions. Le blocage fonctionne par identité, et à l'avenir par identité vérifiée.
people-block-tag = blocage • identité
people-note = Plan complet : docs/ARCHITECTURE.md.
settings-all = Tout
settings-all-hint = Tous les réglages au même endroit. Choisis un onglet ci-dessus pour affiner.
me-surname = Nom de famille
me-identity-delete = Supprimer l'identité
me-identity-delete-confirm = Supprimer l'identité « { $name } » ? Ses contacts, clés et tout l'historique seront supprimés. Cette action est irréversible.
me-sensitive = Données sensibles
me-sensitive-local = local seulement
me-sensitive-hint = Stockées uniquement dans la base sur cet appareil (jamais envoyées au réseau). N'entre pas de CVV ni de code PIN.
me-sensitive-empty = Rien de stocké pour l'instant.
me-sensitive-label = Libellé (p. ex. carte d'identité)
me-sensitive-value = Valeur
me-sensitive-add = Enregistrer localement
me-controls = Contrôles
privacy-block-gifs = Bloquer les GIF des inconnus
privacy-block-gifs-hint = Les GIF venant de personnes hors de tes contacts s'affichent comme un simple lien (protection contre les attaques par les médias).
privacy-reduce-motion = Réduire les animations
privacy-reduce-motion-hint = Désactive les animations et transitions — économise la batterie sur les appareils faibles.
privacy-compact = Affichage compact
privacy-compact-hint = Espacement plus serré, plus de contenu à l'écran.
me-security = Sécurité
me-security-e2ee = Chiffrement des messages
me-security-mls = les clés restent sur tes appareils
me-security-ciphersuite = Suite de chiffrement
me-security-transport = Transport
me-security-groups = Discussions chiffrées prêtes
me-security-local = Base de données locale
me-security-local-value = fichier binaire sur l'appareil, non chiffré au repos
me-security-note = L'état est calculé à partir des données actuelles. Le chiffrement de bout en bout protège le contenu en transit ; chiffrer le fichier de base avec un mot de passe est la prochaine étape.
story-yours = Ta story
story-new-title = Nouvelle story
story-body = Contenu
story-body-ph = Que veux-tu montrer un moment ?
story-ttl = Visible pendant
story-ttl-15m = 15 min
story-ttl-1h = 1 heure
story-ttl-6h = 6 heures
story-ttl-24h = 24 heures
story-ttl-48h = 48 heures
story-ttl-7d = 7 jours
story-publish = Publier
story-expired = expirée
story-expires-in = Expire dans { $time }
common-delete = Supprimer
common-close = Fermer
chats-section-groups = Groupes (MLS)
chats-groups-hint = Chaque discussion où MLS est établi est un groupe cryptographique. Groupes à plusieurs : prévus.
chat-wall-too-big = Le fichier de fond est trop volumineux (limite 2 Mo).
chat-media-expand = Agrandir
wall-media = Fond depuis un fichier
wall-pick-image = Image
wall-pick-video = Vidéo
wall-clear = Retirer le fond
call-audio = Appel audio
call-video = Appel vidéo
call-preview-ok = La caméra et le micro fonctionnent.
call-preview-err = Impossible de démarrer la caméra/le micro : { $error }
call-preview-wait = Démarrage de l'aperçu…
call-note = Ceci est un aperçu local. Un appel P2P avec l'interlocuteur nécessite la signalisation WebRTC et est en préparation.
wallet-add-card = Ajouter une carte
wallet-card-default = Ma carte
wallet-cards-empty = Aucune carte enregistrée.
wallet-card-label = Libellé
wallet-card-number = Numéro de carte
wallet-card-expiry = Valable jusqu'au (MM/AA)
wallet-card-save = Enregistrer la carte
service-blog = Blog
service-blog-desc = Articles sur la vie privée, les fonctionnalités et l'avenir de l'appli.
service-news = Actualités
service-news-desc = Brèves du projet, du réseau et de la sécurité.
svc-blog-posts = Articles
svc-news-feed = Actus
service-demo-note = Contenu de démo — il montre la mise en page. Un vrai fil arrivera avec le réseau.
blog-read-more = Lire la suite
chats-filter-groups = Groupes
chats-section-channels = Canaux
groups-new = Nouveau groupe
groups-create = Créer un groupe
groups-name = Nom
groups-members = Membres
groups-no-contacts = Ajoute d'abord un contact : un groupe a besoin de membres.
channels-new = Nouveau canal
channels-create = Créer un canal
channels-subscribers = Abonnés
channel-readonly = Seul le propriétaire peut publier
channel-readonly-note = Tu es abonné à ce canal : tu peux lire, pas publier.
chat-channel-sub = Canal · lecture seule
chat-channel-owner-sub = Canal · tu publies
chat-group-sub = Groupe · { $count } membres
e2ee-group = Chiffré séparément pour chaque membre (MLS)
svc-dating-people = Personnes
me-font-size = Taille de police
me-font-size-hint = Met à l'échelle toute l'interface — pratique sur petit écran.

chats-group-tag = Groupe
chats-channel-tag = Canal

# --- hasło bazy ---
lock-title = Base de données verrouillée
lock-sub = Saisissez votre mot de passe pour déverrouiller vos discussions.
lock-password = Mot de passe
lock-unlock = Déverrouiller
lock-wrong = Mot de passe incorrect. Réessayez.
db-security = Protection de la base
db-security-hint = Toute la base (identités, clés, discussions) est chiffrée avec ChaCha20-Poly1305 au moyen d’une clé dérivée de votre mot de passe. Sans lui, les données sont illisibles.
db-status-encrypted = Chiffrée
db-status-plain = Sans mot de passe
db-password = Nouveau mot de passe (min. 8 caractères)
db-password-confirm = Répétez le mot de passe
db-set = Définir un mot de passe
db-change = Changer le mot de passe
db-remove = Supprimer le mot de passe
db-lock-now = Verrouiller maintenant
db-saved = Mot de passe défini. Il sera demandé après redémarrage.
db-removed = Mot de passe supprimé : la base est enregistrée non chiffrée.
db-mismatch = Les mots de passe ne correspondent pas.
db-too-short = Le mot de passe doit contenir au moins 8 caractères.
db-failed = Impossible d’enregistrer le mot de passe.
db-warn = Attention : mot de passe oublié = données perdues, il n’existe aucune copie de la clé.

# --- podgląd mediów i plików ---
common-collapse = Réduire
chat-text-expand = Afficher tout le texte
wall-pick-file = Choisir un fichier
chat-zoom-in = Zoomer
chat-zoom-out = Dézoomer
chat-zoom-reset = Réinitialiser le zoom
chat-media-save = Enregistrer
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Ajouter une personne
groups-add = Ajouter

# --- eksport/import i czcionka ---
chats-filter-channels = Canaux
me-font-smaller = Police plus petite
me-font-bigger = Police plus grande
transfer-title = Sauvegarde des discussions
transfer-hint = Exportez vos discussions avec médias dans un seul fichier binaire, ou importez-les sur un autre appareil.
transfer-export = Exporter
transfer-export-all = Tout exporter
transfer-import = Importer
transfer-scope-all = Toutes les discussions
transfer-scope-chat = Cette discussion
transfer-password = Mot de passe du fichier (facultatif)
transfer-password-hint = Laisser vide pour enregistrer sans mot de passe.
transfer-download = Télécharger le fichier
transfer-import-title = Importer des discussions
transfer-file = Fichier de base de données
transfer-decode = Lire le fichier
transfer-pick-chats = Choisissez les discussions à importer
transfer-import-selected = Importer la sélection
transfer-done = Discussions importées : { $count }
transfer-no-file = Choisissez d'abord un fichier.
transfer-bad-password = Impossible de lire le fichier (mot de passe incorrect ou fichier endommagé).
transfer-export-done = Fichier prêt à télécharger.

# --- serwery społeczności ---
server-new = Nouveau serveur
server-create = Créer le serveur
server-channels = Salons
server-channels-count = Salons : { $count }
server-new-channel = Nouveau salon
server-kind-text = Texte
server-kind-announce = Annonces
server-empty = Pas encore de serveur. Créez le premier.
server-delete-confirm = Supprimer le serveur « { $name } » ? Ses salons restent comme discussions normales.
server-permissions-hint = Droits : le propriétaire crée les salons et supprime le serveur ; dans « Annonces » seul le propriétaire publie, dans les salons « Texte » tous les membres écrivent.
server-open = Ouvrir
server-owner-tag = Propriétaire
server-no-channels = Pas encore de salon.
server-channel-kind = Type de salon
server-channel-readonly-hint = Seul le propriétaire publie ici.
server-channel-text-hint = Tous les membres écrivent.

chat-delete-message = Supprimer le message
common-saved = Enregistré

me-material = Matériau des surfaces
me-material-hint = L'apparence des cartes, bulles et barre de navigation.
material-default = Par défaut
material-matte = Mat
material-glass = Verre liquide
language-default = Par défaut ({ $language })
material-frosted = Verre dépoli
material-noir = Verre noir

thought-placeholder = Quoi de neuf ?
thought-send = Partager

qr-save = Enregistrer le QR code
qr-saved = Enregistré dans { $path }
contact-qr-load = Charger un QR code
contact-qr-invalid = Cette image ne contient pas de QR code.

a11y-enter-sends = Entrée envoie le message
a11y-enter-sends-hint = Si désactivé, Entrée crée une nouvelle ligne (Maj+Entrée toujours).
a11y-high-contrast = Contraste élevé
a11y-high-contrast-hint = Couleurs et bordures plus marquées.
a11y-large-targets = Boutons plus grands
a11y-large-targets-hint = Cibles tactiles plus grandes pour les personnes à mobilité réduite.
a11y-notifications = Notifications
a11y-notifications-hint = Affiche une notification système quand un message arrive et que l'application est en arrière-plan.
a11y-read-aloud = Lire les messages à voix haute
a11y-read-aloud-hint = Les nouveaux messages sont lus par la synthèse vocale du système.
a11y-read-message = Lire à voix haute
a11y-secure-screen = Bloquer les captures d'écran
a11y-secure-screen-hint = Masque le contenu des captures et de l'aperçu des applications récentes (FLAG_SECURE). S'applique au retour dans l'application.
chat-copy = Copier
chat-edit = Modifier
chat-edited = modifié
chat-record-stop = Arrêter l'enregistrement
chat-reply = Répondre
chat-voice = Message vocal
me-accessibility = Accessibilité
me-updates = Mises à jour
notify-test = Envoyer une notification de test
search-contacts = Contacts
search-empty = Aucun résultat.
search-messages = Messages
search-placeholder = Rechercher contacts et messages…
search-title = Rechercher
update-available = La version {$version} est disponible.
update-check = Vérifier les mises à jour
update-checking = Vérification des mises à jour…
update-current = Version installée : {$version}
update-error = Impossible de vérifier ou de télécharger la mise à jour.
update-latest = Vous avez la dernière version.
update-ready = Téléchargée et vérifiée. Installer et redémarrer ?
update-restart = Installer et redémarrer
code-wrap = Retour à la ligne
code-unwrap = Sans retour à la ligne

chat-files = Fichiers
files-images = Photos
files-videos = Vidéos
files-audio = Audio
files-documents = Documents
files-empty = Aucun fichier dans cette conversation pour l'instant.
files-download = Télécharger

invites-title = Notifications
invites-empty = Aucune invitation en attente.
invite-from = Invitation de { $name }
invite-accept = Accepter
invite-decline = Refuser

disappearing = Messages éphémères
disappearing-hint = Les messages de cette conversation disparaissent après la durée choisie (des deux côtés si les deux l'activent).
disappearing-off = Désactivé
disappearing-1h = 1 heure
disappearing-24h = 24 heures
disappearing-7d = 7 jours

chat-play = Lire

feedback-title = Retour
feedback-hint = Les bugs et idées vont directement sur notre GitHub.
feedback-open = Signaler quelque chose
feedback-type = Type
feedback-type-bug = Bug
feedback-type-feature = Fonctionnalité
feedback-type-other = Autre
feedback-subject = Sujet
feedback-body = Description
feedback-diagnostics = Joindre les diagnostics
feedback-diagnostics-hint = La version, la plateforme et la langue sont ajoutées au rapport.
feedback-open-github = Ouvrir sur GitHub

contact-block = Bloquer
contact-unblock = Débloquer

preview-title = Aperçu
preview-them = Salut ! Ça va ?
preview-me = Super – voilà à quoi ressemblera le chat.
me-theme-hint = Le thème change les couleurs de toute l’app – l’aperçu ci-dessus se met à jour en direct.

app-lock = Verrouillage de l’app
app-lock-hint = Protégez l’app par un code PIN. Le chiffrement de la base est indépendant.
app-lock-on = Le verrouillage est activé.
app-lock-off = Désactivé
app-lock-timeout = Verrouiller après
app-pin = PIN (4-8 chiffres)
app-pin-confirm = Confirmer le PIN
app-pin-set = Définir le PIN
app-pin-remove = Retirer le verrou
app-pin-too-short = Le PIN doit contenir 4-8 chiffres.
app-pin-mismatch = Les PIN ne correspondent pas.
app-locked-title = App verrouillée
app-locked-sub = Saisissez votre PIN pour continuer.
app-pin-wrong = PIN incorrect.
app-unlock = Déverrouiller

presence-online = En ligne
presence-just-now = Vu il y a un instant
presence-last-seen = Vu il y a { $time }
chats-mark-read = Marquer comme lu
attach-media = Photo ou vidéo
attach-file = Fichier
attach-location = Position
app-unlock-biometric = Déverrouiller par empreinte

media-unavailable = Attachment unavailable
poll-new = Nouveau sondage
poll-question = Question
poll-option = Option { $n }
poll-add-option = Ajouter une option
poll-create = Créer le sondage
poll-votes = Votes : { $n }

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
me-avatar-change = Changer l'avatar
me-avatar-remove = Supprimer l'avatar
compression-avatar = Photo de profil
compression-avatar-enable = Compresser l'avatar (WebP lossless)
compression-avatar-enable-hint = Les photos de profil sont redimensionnées et enregistrées en WebP sans perte. Vous pouvez désactiver cela pour la photo de profil.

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
