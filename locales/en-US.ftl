locale-name = English (US)
settings = Settings

profile = Profile
    .avatar = Profile picture
    .avatar-change = Change profile picture
    .avatar-remove = Remove profile picture
    .status-online = Active now

chat-last-seen = { $minutes ->
    [0] Active just now
    [1] Active a minute ago
   *[other] Active { $minutes } minutes ago
}

copy = Copy
copied = Copied

account = Account
appearance = Appearance

# --- navigation ---
nav-chats = Chats
nav-contacts = Contacts
nav-discover = Discover
nav-communities = Communities
nav-me = Me

# --- common ---
common-cancel = Cancel
common-save = Save
common-back = Back

# --- first run ---
onboarding-badge = Private. Serverless. Free.
onboarding-title = Your identity belongs to you
onboarding-sub = FearlessChat is a local-first messenger: your data stays on this device and messages travel through the Nym mixnet. Create your first identity to begin.
onboarding-name = What should we call you?
onboarding-name-ph = e.g. Alex
onboarding-create = Create identity
onboarding-note = No email, phone number or password. You can keep several identities and switch between them.

# --- chats ---
chats-title = Chats
chats-empty-title = All quiet…
chats-empty-body = You have no conversations yet. Add a contact by their Nym address — yours is in the Contacts tab.
chats-add = Add contact
chats-you-prefix = You:

# --- chat ---
chat-private = Private chat over the mixnet
chat-preview-mode = Preview without the mixnet
chat-placeholder = Write a message…
chat-send = Send
chat-voice = Voice message
chat-record-stop = Stop recording
chat-empty = This is the beginning of your conversation. Say something nice.
chat-delivery-pending = sending…
chat-delivery-sent = handed to the mixnet
chat-delivery-failed = sending failed
chat-delivery-local = local only (preview)

# --- contacts ---
contacts-title = Contacts
contacts-your-address = Your Nym address
contacts-your-address-hint = Share this address or QR code with someone you want to talk to. The address belongs to this device, not to a cloud account.
contacts-address-loading = The address will appear once the mixnet connection is ready.
contacts-copy-address = Copy address
contacts-list-title = Your contacts
contacts-empty = No contacts in this identity yet. Add someone by their Nym address or let them scan your QR code.
contacts-add = Add contact
contacts-delete = Remove contact
contacts-note = Note

contact-add-title = New contact
contact-name = Name
contact-name-ph = e.g. Ola
contact-address = Nym address or invite
contact-address-ph = souls://chat/… or the bare address
contact-address-hint = You can paste the whole invite — the app extracts the address.
contact-note-ph = Note (optional)
contact-err-invalid = That does not look like a valid Nym address.
contact-err-duplicate = This contact already exists in this identity.

# --- discover / Iskra ---
discover-title = Discover
discover-badge = Dating module • preview
discover-demo-title = Dating without a central server
discover-demo-body = Below is a working preview of the deck with demo profiles. In the full version dating profiles are an optional layer on top of identity, and matches and chat run over the mixnet.
discover-like = Like
discover-pass = Pass
discover-liked-note = Like saved (demo). Matches and chat will arrive when the module ships.
discover-end-title = That is all for now
discover-end-body = This was a deck preview. In the real module profiles come from people who deliberately shared their card.
discover-again = Start over
discover-progress = Profile { $current } of { $total }

# --- communities ---
communities-title = Communities
communities-status = In design
communities-lead = The public side of FearlessChat, built on open protocols — no server you have to maintain.
communities-nostr-title = Portable profile (Nostr)
communities-nostr-body = Your identity is a key pair. You can take your profile, followers and posts to any Nostr app — from here, without asking for permission.
communities-groups-title = Groups and channels
communities-groups-body = Communities moderated locally by their members, with end-to-end encryption for private talks. No global censor and no single point of failure.
communities-media-title = Media
communities-media-body = Photos and files do not fit through a mixnet. They will be encrypted on device and stored elsewhere — only a pointer and a key travel through the mixnet.
communities-note = Scope and order of work are described in docs/ARCHITECTURE.md.

# --- wallet ---
wallet-title = Wallet
wallet-status = In design
wallet-lead = Peer-to-peer payments without a middleman — planned as non-custodial Lightning (Nostr Wallet Connect / LNURL). The app never holds your funds.
wallet-lightning-title = Payments and tips
wallet-lightning-body = Pay and get paid through your own Lightning wallet. No balance inside FearlessChat, no locked funds.
wallet-legal-title = Before this ships for real
wallet-legal-body = Payment intermediation brings regulatory duties (KYC/AML), taxes and app store rules. A legal decision comes first, code second — no fake balances.
wallet-note = Details and open decisions: docs/ARCHITECTURE.md, section “Payments”.
wallet-row = Wallet
wallet-row-sub = P2P payments — soon

# --- me / profile ---
me-title = Me
me-identity = Your identity
me-identities = Identities
me-add-identity = Add identity
me-edit = Edit profile
me-name = Name
me-bio = About
me-bio-ph = A few words about you (optional)
me-save = Save profile
me-saved = Saved
me-verified = Verified
me-not-verified = Not verified
me-verification-title = Identity verification
me-verification-status = In preparation
me-verification-body = The “verified” badge will appear only after a trusted issuer (e.g. mObywatel / eIDAS) checks your ID, and it will be cryptographically signed. A plain profile field proves nothing, so we do not show one yet.
me-network = Connection
me-address-none = The Nym address is not ready yet.
me-local-title = Your data stays here
me-local-body = Identities, contacts and message history are stored on this device only. There is no FearlessChat server, no cloud account and no copy outside your control.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + Nym mixnet

# --- add identity ---
identity-add-title = New identity
identity-name-ph = e.g. Alex — private
identity-create = Create identity

qr-error = Could not generate the QR code.

# --- network status ---
net-starting = Starting…
net-connecting = Connecting…
net-ready = Connected
net-error = Disconnected
net-preview = Preview

# --- days ---
day-today = Today
day-yesterday = Yesterday

# --- modal / chat ---
modal-close = Close
chat-not-found = Conversation not found
contacts-delete-confirm = Delete “{ $name }” and its message history? This cannot be undone.

# --- E2EE / MLS ---
e2ee-ready = End-to-end encrypted (MLS)
e2ee-waiting = Waiting for the other side — messages will be queued.
e2ee-retry = Retry

# --- service hub / discover ---
discover-hub-lead = Enable the services you want at hand. The bottom bar changes with them.
service-dating = Dating
service-dating-desc = Profile deck, likes and matches. An optional layer on top of your identity.
service-social = Communities
service-social-desc = Public profiles, posts and groups on open protocols (Nostr / MLS).
service-auctions = Auctions
service-inpost = InPost
service-auctions-desc = Buy and sell without a middleman. Module in preparation.
service-inpost-desc = Parcels and lockers. Planned external service.
service-ready = Available
service-soon = Soon
service-open = Open
service-enable = Enable
service-back = Back to services
service-planned-title = In preparation
service-planned-body = This module has no working feature yet. Instead of a mock we show the plan in docs/ARCHITECTURE.md.
service-about-title = About
service-about-body = Scope and order of work: docs/ARCHITECTURE.md in the repository.

svc-dating-deck = Deck
svc-dating-liked = Liked
svc-about = Info
svc-social-feed = Channels
svc-auctions-screen = Auctions
svc-inpost-screen = Parcels
discover-liked-empty = You have not liked anything yet.

# --- me / settings ---
me-settings-sub = Identities, theme, language and privacy.
me-identities-hint = Click an identity to edit it. Hold it to switch.
me-theme = Theme
me-material = Surface material
me-material-hint = The look of cards, bubbles and the navigation bar.
material-default = Default
material-matte = Matte
material-glass = Liquid glass
me-language = Language
me-language-hint = Missing translations fall back to English.
identity-edit-title = Edit identity

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- chat extensions ---
chat-self-sub = Notes on this device only
chat-self-banner = This is a conversation with yourself — nothing leaves this device.
chat-emoji = Emoji
chat-attach = Attach a file
chat-file-too-big = File too large (32 KB limit over the mixnet).
chat-file-open = Open

service-disable = Disable

chat-wallpaper = Chat background
wall-default = Default
wall-aurora = Aurora
wall-dusk = Dusk
wall-mint = Mint
wall-rose = Rose
wall-amber = Amber

me-stats = Conversations on this device
me-updates = Updates
update-current = Installed version: {$version}
update-check = Check for updates
update-checking = Checking for updates…
update-available = Version {$version} is available.
update-ready = Downloaded and verified. Install and restart?
update-restart = Install and restart
update-latest = You are on the latest version.
update-error = Could not check or download the update.
me-stats-hint = Size covers message content and attachments stored in the local database.
me-stats-line = { $count ->
    [one] { $count } message • { $size }
   *[other] { $count } messages • { $size }
}

# --- settings sections ---
settings-account = Account
settings-appearance = Appearance
settings-language = Language
settings-privacy = Privacy & Security
settings-accessibility = Accessibility
settings-data = Data
me-accent = Accent color
me-accent-hint = Recolors buttons, badges and gradients in every theme.
me-accent-default = Theme default
me-reset = Reset

# --- chats: filters and sections ---
chats-filter-all = All
chats-filter-unread = Unread
chats-filter-people = People
chats-filter-empty = Nothing matches the filter.
chats-section-notes = Notes
chats-section-people = People
chats-self-tag = You

# --- chat background ---
wall-custom = Custom color

# --- Iskra: deck and meeting ---
discover-block = Block
discover-swipe-hint = Drag the card left or right.
people-meet-title = Meeting people
people-meet-body = Random chats (like Omegle) need a meeting point where two online people can find each other. Plan: a lobby on an open relay + signaling over the mixnet, with audio/video directly P2P (WebRTC).
people-block-title = Blocks
people-block-body = A blocked person does not come back in the deck or in chats. Blocking works by identity, and in the future by a verified ID.
people-block-tag = block • identity
people-note = Full plan: docs/ARCHITECTURE.md.

# --- all settings ---
settings-all = All
settings-all-hint = Every setting in one place. Pick a tab above to narrow it down.

# --- identity: surname and deletion ---
me-surname = Surname
me-identity-delete = Delete identity
me-identity-delete-confirm = Delete identity “{ $name }”? Its contacts, keys and entire message history will be removed. This cannot be undone.

# --- sensitive data ---
me-sensitive = Sensitive data
me-sensitive-local = local only
me-sensitive-hint = Stored only in the database on this device (never sent to the network). Do not enter a CVV or PIN.
me-sensitive-empty = Nothing stored yet.
me-sensitive-label = Label (e.g. ID card)
me-sensitive-value = Value
me-sensitive-add = Save locally

# --- privacy switches ---
me-controls = Controls
me-accessibility = Accessibility
a11y-enter-sends = Enter sends the message
a11y-enter-sends-hint = When off, Enter inserts a new line (Shift+Enter always does).
a11y-read-aloud = Read messages aloud
a11y-read-message = Read aloud
a11y-read-aloud-hint = New messages are spoken with the system speech synthesis.
a11y-high-contrast = High contrast
a11y-high-contrast-hint = Stronger colors and borders.
a11y-large-targets = Larger buttons
a11y-large-targets-hint = Bigger touch targets for people with motor limitations.
a11y-secure-screen = Block screenshots
a11y-secure-screen-hint = Hides content from screenshots and the recent-apps preview (FLAG_SECURE). Applies when you return to the app.
a11y-notifications = Notifications
a11y-notifications-hint = Shows a system notification when a message arrives while the app is in the background.
notify-test = Send a test notification
privacy-block-gifs = Block GIFs from strangers
privacy-block-gifs-hint = GIFs from people outside your contacts show as a plain link (protection against media-based attacks).
privacy-reduce-motion = Reduce motion
privacy-reduce-motion-hint = Disables animations and transitions — saves battery on weaker devices.
privacy-compact = Compact layout
privacy-compact-hint = Tighter spacing, more content on screen.

# --- security panel ---
me-security = Security
me-security-e2ee = Message encryption
me-security-mls = keys stay on your devices
me-security-ciphersuite = Ciphersuite
me-security-transport = Transport
me-security-groups = Ready encrypted chats
me-security-local = Local database
me-security-local-value = binary file on device, optionally encrypted with a password
me-security-note = The status is computed from current data. End-to-end encryption protects content in transit; encrypting the database file with a password is the next step.

# --- stories ---
story-yours = Your story
story-new-title = New story
story-body = Content
story-body-ph = What do you want to show for a while?
story-ttl = Visible for
story-ttl-15m = 15 min
story-ttl-1h = 1 hour
story-ttl-6h = 6 hours
story-ttl-24h = 24 hours
story-ttl-48h = 48 hours
story-ttl-7d = 7 days
story-publish = Publish
story-expired = expired
story-expires-in = Expires in { $time }
common-delete = Delete
common-close = Close

# --- chats: groups ---
chats-section-groups = Groups
chats-groups-hint = Every chat with MLS established is a cryptographic group. Multi-person groups: planned.

# --- chat: media and wallpaper ---
chat-wall-too-big = The wallpaper file is too large (2 MB limit).
chat-media-expand = Enlarge
wall-media = Wallpaper from file
wall-pick-image = Image
wall-pick-video = Video
wall-clear = Remove wallpaper

# --- calls ---
call-audio = Audio call
call-video = Video call
call-preview-ok = Camera and microphone are working.
call-preview-err = Could not start camera/microphone: { $error }
call-preview-wait = Starting preview...
call-note = This is a local preview. A P2P call with the peer needs WebRTC signaling and is being prepared.

# --- wallet: cards ---
wallet-add-card = Add card
wallet-card-default = My card
wallet-cards-empty = No cards saved yet.
wallet-card-label = Label
wallet-card-number = Card number
wallet-card-expiry = Valid until (MM/YY)
wallet-card-save = Save card

# --- blog and news ---
service-blog = Blog
service-blog-desc = Posts about privacy, features and where the app is going.
service-news = News
service-news-desc = Short updates from the project, the network and security.
svc-blog-posts = Posts
svc-news-feed = News
service-demo-note = Demo content — it shows the layout. A real content feed will arrive with the network.
blog-read-more = Read more

# --- groups and channels ---
chats-filter-groups = Groups
chats-section-channels = Channels
groups-new = New group
groups-create = Create group
groups-name = Name
groups-members = Members
groups-no-contacts = Add a contact first - a group needs members.
channels-new = New channel
channels-create = Create channel
channels-subscribers = Subscribers
channel-readonly = Only the owner can post
channel-readonly-note = You subscribe to this channel - you can read, not post.
chat-channel-sub = Channel · read-only
chat-channel-owner-sub = Channel · you publish
chat-group-sub = Group · { $count } members
e2ee-group = Encrypted separately for every member (MLS)
svc-dating-people = People

# --- appearance ---
me-font-size = Font size
me-font-size-hint = Scales the whole interface - handy on small screens.

# --- database lock ---
lock-title = Database locked
lock-sub = Enter your password to unlock your chats.
lock-password = Password
lock-unlock = Unlock
lock-wrong = Wrong password. Try again.

# --- database encryption settings ---
db-security = Database protection
db-security-hint = The whole database (identities, keys, chats) is encrypted with ChaCha20-Poly1305 using a key derived from your password. Without it the data cannot be read.
db-status-encrypted = Encrypted
db-status-plain = No password
db-password = New password (min. 8 characters)
db-password-confirm = Repeat password
db-set = Set password
db-change = Change password
db-remove = Remove password
db-lock-now = Lock now
db-saved = Password set. It will be asked for after restart.
db-removed = Password removed - the database is saved unencrypted.
db-mismatch = Passwords do not match.
db-too-short = Password must be at least 8 characters.
db-failed = Could not save the password.
db-warn = Warning: a forgotten password means lost data - there is no key backup.

chats-group-tag = Group
chats-channel-tag = Channel

# --- podgląd mediów i plików ---
common-collapse = Collapse
chat-text-expand = Show full text
wall-pick-file = Choose file
chat-zoom-in = Zoom in
chat-zoom-out = Zoom out
chat-zoom-reset = Reset zoom
chat-media-save = Save
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Add person
groups-add = Add

# --- eksport/import i czcionka ---
chats-filter-channels = Channels
me-font-smaller = Smaller font
me-font-bigger = Bigger font
transfer-title = Chats backup
transfer-hint = Export chats with media to one binary file, or import them on another device.
transfer-export = Export
transfer-export-all = Export everything
transfer-import = Import
transfer-scope-all = All chats
transfer-scope-chat = This chat
transfer-password = File password (optional)
transfer-password-hint = Leave empty to save without a password.
transfer-download = Download file
transfer-import-title = Import chats
transfer-file = Database file
transfer-decode = Read file
transfer-pick-chats = Choose chats to import
transfer-import-selected = Import selected
transfer-done = Imported chats: { $count }
transfer-no-file = Pick a file first.
transfer-bad-password = Could not read the file (wrong password or damaged file).
transfer-export-done = File ready to download.

# --- serwery społeczności ---
server-new = New server
server-create = Create server
server-channels = Channels
server-channels-count = { $count } channels
server-new-channel = New channel
server-kind-text = Text
server-kind-announce = Announcements
server-empty = No servers yet. Create your first one.
server-delete-confirm = Delete server “{ $name }”? Its channels stay as normal chats.
server-permissions-hint = Permissions: the owner creates channels and deletes the server; only the owner posts in “Announcements”, all members post in “Text” channels.
server-open = Open
server-owner-tag = Owner
server-no-channels = No channels yet.
server-channel-kind = Channel type
server-channel-readonly-hint = Only the owner can post here.
server-channel-text-hint = All members can write.

chat-delete-message = Delete message
chat-copy = Copy
chat-reply = Reply
chat-edit = Edit
chat-edited = edited
common-saved = Saved

search-title = Search
search-placeholder = Search contacts and messages…
search-contacts = Contacts
search-messages = Messages
search-empty = No results.

language-default = Default ({ $language })
material-frosted = Frosted glass
material-noir = Noir glass

thought-placeholder = What's up?
thought-send = Share

qr-save = Save QR code
qr-saved = Saved to { $path }
contact-qr-load = Load QR code
contact-qr-invalid = No QR code in this image.

code-wrap = Wrap lines
code-unwrap = Unwrap

chat-files = Files
files-images = Photos
files-videos = Videos
files-audio = Audio
files-documents = Documents
files-empty = No files in this conversation yet.
files-download = Download

invites-title = Notifications
invites-empty = No pending invitations.
invite-from = Invitation from { $name }
invite-accept = Accept
invite-decline = Decline

disappearing = Disappearing messages
disappearing-hint = Messages in this chat disappear after the chosen time (on both sides if both set it).
disappearing-off = Off
disappearing-1h = 1 hour
disappearing-24h = 24 hours
disappearing-7d = 7 days

chat-play = Play

feedback-title = Feedback
feedback-hint = Bugs and ideas go straight to our GitHub.
feedback-open = Report something
feedback-type = Type
feedback-type-bug = Bug
feedback-type-feature = Feature
feedback-type-other = Other
feedback-subject = Subject
feedback-body = Description
feedback-diagnostics = Attach diagnostics
feedback-diagnostics-hint = Version, platform and language are added to the report.
feedback-open-github = Open on GitHub

contact-block = Block
contact-unblock = Unblock

preview-title = Preview
preview-them = Hey! How's it going?
preview-me = Great - this is how the chat will look.
me-theme-hint = The theme changes colors across the app - the preview above updates live.

app-lock = App lock
app-lock-hint = Protect the app with a PIN. Database encryption is separate.
app-lock-on = App lock is on.
app-lock-off = Off
app-lock-timeout = Lock after
app-pin = PIN (4-8 digits)
app-pin-confirm = Repeat PIN
app-pin-set = Set PIN
app-pin-remove = Remove lock
app-pin-too-short = The PIN must have 4-8 digits.
app-pin-mismatch = The PINs do not match.
app-locked-title = App locked
app-locked-sub = Enter your PIN to continue.
app-pin-wrong = Wrong PIN.
app-unlock = Unlock

presence-online = Online
presence-just-now = Last seen just now
presence-last-seen = Last seen { $time } ago
chats-mark-read = Mark as read
attach-media = Photo or video
attach-file = File
attach-location = Location
app-unlock-biometric = Unlock with fingerprint

media-unavailable = Attachment unavailable
poll-new = New poll
poll-question = Question
poll-option = Option { $n }
poll-add-option = Add option
poll-create = Create poll
poll-votes = Votes: { $n }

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
me-avatar-change = Change avatar
me-avatar-remove = Remove avatar
compression-avatar = Profile photo
compression-avatar-enable = Compress avatar (WebP lossless)
compression-avatar-enable-hint = Profile photos are resized and saved as lossless WebP. You can disable this for profile photos.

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
