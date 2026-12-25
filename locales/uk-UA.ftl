locale-name = Українська
settings = Налаштування

profile = Профіль
    .avatar = Фото профілю
    .avatar-change = Змінити фото
    .avatar-remove = Видалити фото
    .status-online = Зараз активний

chat-last-seen = { $minutes ->
    [0] Був(ла) щойно
    [1] Був(ла) хвилину тому
    [few] Був(ла) { $minutes } хвилини тому
   *[other] Був(ла) { $minutes } хвилин тому
}

copy = Копіювати
copied = Скопійовано

account = Акаунт
appearance = Вигляд

# --- навігація ---
nav-chats = Чати
nav-contacts = Контакти
nav-discover = Огляд
nav-communities = Спільноти
nav-me = Я

# --- спільне ---
common-cancel = Скасувати
common-save = Зберегти
common-back = Назад

# --- перший запуск ---
onboarding-badge = Приватно. Без сервера. Безкоштовно.
onboarding-title = Ваша особистість належить вам
onboarding-sub = FearlessChat — локальний месенджер: дані залишаються на пристрої, а повідомлення йдуть через mixnet Nym. Створіть першу особистість.
onboarding-name = Як до вас звертатися?
onboarding-name-ph = напр. Alex
onboarding-create = Створити особистість
onboarding-note = Без пошти, телефону й пароля. Можна мати кілька особистостей і перемикатися між ними.

# --- чати ---
chats-title = Чати
chats-empty-title = Тиша…
chats-empty-body = Ще немає жодної розмови. Додайте контакт за його Nym-адресою — свою знайдете в «Контакти».
chats-add = Додати контакт
chats-you-prefix = Ви:

# --- розмова ---
chat-private = Приватний чат через mixnet
chat-preview-mode = Перегляд без mixnet
chat-placeholder = Напишіть повідомлення…
chat-send = Надіслати
chat-empty = Початок вашої розмови. Напишіть щось приємне.
chat-delivery-pending = надсилання…
chat-delivery-sent = передано в mixnet
chat-delivery-failed = помилка надсилання
chat-delivery-local = лише локально (перегляд)

# --- контакти ---
contacts-title = Контакти
contacts-your-address = Ваша Nym-адреса
contacts-your-address-hint = Поділіться цією адресою або QR-кодом із тим, з ким хочете спілкуватися. Адреса належить цьому пристрою, а не хмарному акаунту.
contacts-address-loading = Адреса з'явиться після підключення до mixnet.
contacts-copy-address = Копіювати адресу
contacts-list-title = Ваші контакти
contacts-empty = У цій особистості немає контактів. Додайте когось за Nym-адресою або дайте відсканувати ваш QR-код.
contacts-add = Додати контакт
contacts-delete = Видалити контакт
contacts-note = Нотатка

contact-add-title = Новий контакт
contact-name = Ім'я або назва
contact-name-ph = напр. Ola
contact-address = Nym-адреса або запрошення
contact-address-ph = souls://chat/… або сама адреса
contact-address-hint = Запрошення можна вставити цілком — застосунок виріже адресу.
contact-note-ph = Нотатка (необов'язково)
contact-err-invalid = Це не схоже на коректну Nym-адресу.
contact-err-duplicate = Такий контакт уже є в цій особистості.

# --- огляд / Iskra ---
discover-title = Огляд
discover-badge = Модуль знайомств • перегляд
discover-demo-title = Знайомства без центрального сервера
discover-demo-body = Нижче робочий перегляд колоди з демонстраційними профілями. У повній версії анкети — необов'язковий шар над особистістю, а збіги й чат ідуть через mixnet.
discover-like = Подобається
discover-pass = Пропустити
discover-liked-note = Вподобання збережено (демо). Збіги й чат з'являться разом із модулем.
discover-end-title = Поки що це все
discover-end-body = Це був перегляд колоди. У справжньому модулі профілі надходять від людей, які свідомо поділилися карткою.
discover-again = Спочатку
discover-progress = Профіль { $current } з { $total }

# --- спільноти ---
communities-title = Спільноти
communities-status = У розробці
communities-lead = Публічна частина FearlessChat на відкритих протоколах — без сервера, який треба утримувати.
communities-nostr-title = Портативний профіль (Nostr)
communities-nostr-body = Ваша особистість — це пара ключів. Профіль, підписників і дописи можете забрати в будь-який застосунок Nostr — і звідси, без чийогось дозволу.
communities-groups-title = Групи й канали
communities-groups-body = Спільноти, які модерують локально учасники, з наскрізним шифруванням приватних розмов. Без глобального цензора й єдиної точки відмови.
communities-media-title = Медіа
communities-media-body = Фото й файли не вміщаються в mixnet. Вони шифруватимуться на пристрої й зберігатимуться поза ним — через mixnet пройде лише вказівник і ключ.
communities-note = Точний обсяг і порядок робіт: docs/ARCHITECTURE.md.

# --- гаманець ---
wallet-title = Гаманець
wallet-status = У розробці
wallet-lead = P2P-платежі без посередника — заплановані як некастодіальний Lightning (Nostr Wallet Connect / LNURL). Застосунок ніколи не зберігає ваші кошти.
wallet-lightning-title = Платежі й чайові
wallet-lightning-body = Платити й отримувати через власний гаманець Lightning. Без балансу в FearlessChat і без заблокованих коштів.
wallet-legal-title = Перш ніж це стане серйозним
wallet-legal-body = Посередництво в платежах тягне регуляторні обов'язки (KYC/AML), податки й правила магазинів застосунків. Спочатку юридичне рішення, потім код — жодних фальшивих балансів.
wallet-note = Деталі й відкриті рішення: docs/ARCHITECTURE.md, розділ «Платежі».
wallet-row = Гаманець
wallet-row-sub = P2P-платежі — незабаром

# --- я / профіль ---
me-title = Я
me-identity = Ваша особистість
me-identities = Особистості
me-add-identity = Додати особистість
me-edit = Редагувати профіль
me-name = Ім'я
me-bio = Про себе
me-bio-ph = Кілька слів про себе (необов'язково)
me-save = Зберегти профіль
me-saved = Збережено
me-verified = Підтверджена
me-not-verified = Не підтверджена
me-verification-title = Підтвердження особистості
me-verification-status = У підготовці
me-verification-body = Значок «verified» з'явиться лише після перевірки документа довіреним емітентом (напр. mObywatel / eIDAS) і буде криптографічно підписаний. Звичайне поле профілю нічого не доводить, тому ми його не показуємо.
me-network = З'єднання
me-address-none = Nym-адреса ще не готова.
me-local-title = Ваші дані залишаються тут
me-local-body = Особистості, контакти й історія зберігаються лише на цьому пристрої. Немає сервера FearlessChat, хмарного акаунта чи копії поза вашим контролем.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + mixnet Nym

# --- додати особистість ---
identity-add-title = Нова особистість
identity-name-ph = напр. Alex — особисте
identity-create = Створити особистість

qr-error = Не вдалося створити QR-код.

# --- стан мережі ---
net-starting = Запуск…
net-connecting = Підключення…
net-ready = Підключено
net-error = Відключено
net-preview = Перегляд

# --- дні ---
day-today = Сьогодні
day-yesterday = Учора

# --- модальне вікно / чат ---
modal-close = Закрити
chat-not-found = Розмову не знайдено
contacts-delete-confirm = Видалити контакт «{ $name }» разом з історією? Це неможливо скасувати.

# --- E2EE / MLS ---
e2ee-ready = Наскрізне шифрування (MLS)
e2ee-waiting = Очікування іншої сторони — повідомлення зачекають.
e2ee-retry = Повторити

# --- хаб сервісів / огляд ---
discover-hub-lead = Увімкніть сервіси, які хочете мати під рукою. Нижня панель змінюється разом із ними.
service-dating = Знайомства
service-dating-desc = Колода профілів, вподобання й збіги. Необов'язковий шар над особистістю.
service-social = Спільноти
service-social-desc = Публічні профілі, дописи й групи на відкритих протоколах (Nostr / MLS).
service-auctions = Аукціони
service-inpost = InPost
service-auctions-desc = Купівля й продаж без посередника. Модуль у підготовці.
service-inpost-desc = Посилки та поштомати. Запланований зовнішній сервіс.
service-ready = Доступно
service-soon = Незабаром
service-open = Відкрити
service-enable = Увімкнути
service-back = Назад до сервісів
service-planned-title = У підготовці
service-planned-body = Цей модуль ще не має функцій. Замість муляжу ми показуємо план у docs/ARCHITECTURE.md.
service-about-title = Про модуль
service-about-body = Обсяг і порядок робіт: docs/ARCHITECTURE.md у репозиторії.

svc-dating-deck = Колода
svc-dating-liked = Вподобані
svc-about = Інфо
svc-social-feed = Канали
svc-auctions-screen = Аукціони
svc-inpost-screen = Посилки
discover-liked-empty = Ви ще нічого не вподобали.

# --- я / налаштування ---
me-settings-sub = Особистості, тема, мова й приватність.
me-identities-hint = Натисніть особистість, щоб редагувати. Утримайте, щоб перемкнути.
me-theme = Тема
me-language = Мова
me-language-hint = Відсутні переклади доповнюються англійськими.
identity-edit-title = Редагувати особистість

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- чат: розширення ---
chat-self-sub = Нотатки лише на цьому пристрої
chat-self-banner = Це розмова із собою — ніщо не залишає цей пристрій.
chat-emoji = Емодзі
chat-attach = Прикріпити файл
chat-file-too-big = Файл завеликий (ліміт 32 КБ через mixnet).
chat-file-open = Відкрити

service-disable = Вимкнути

chat-wallpaper = Тло чату
wall-default = Типове
wall-aurora = Аврора
wall-dusk = Сутінки
wall-mint = М'ята
wall-rose = Роза
wall-amber = Бурштин

me-stats = Розмови на цьому пристрої
me-stats-hint = Розмір охоплює вміст повідомлень і вкладень у локальній базі.
me-stats-line = { $count ->
    [one] { $count } повідомлення • { $size }
    [few] { $count } повідомлення • { $size }
   *[other] { $count } повідомлень • { $size }
}

# --- uzupełnienie tłumaczeń ---
settings-account = Акаунт
settings-appearance = Вигляд
settings-language = Мова
settings-privacy = Приватність і безпека
settings-accessibility = Доступність
settings-data = Дані
me-accent = Акцентний колір
me-accent-hint = Перефарбовує кнопки, значки й градієнти в кожній темі.
me-accent-default = Типовий для теми
me-reset = Скинути
chats-filter-all = Усі
chats-filter-unread = Непрочитані
chats-filter-people = Люди
chats-filter-empty = Нічого не відповідає фільтру.
chats-section-notes = Нотатки
chats-section-people = Люди
chats-self-tag = Ви
wall-custom = Власний колір
discover-block = Заблокувати
discover-swipe-hint = Перетягніть картку ліворуч або праворуч.
people-meet-title = Знайомство з людьми
people-meet-body = Випадкові чати (як Omegle) потребують місця зустрічі, де двоє онлайн-користувачів можуть знайти одне одного. План: лобі на відкритому релеї + сигналізація через mixnet, аудіо/відео напряму P2P (WebRTC).
people-block-title = Блокування
people-block-body = Заблокована людина не повертається в колоду чи чати. Блокування діє за особистістю, а згодом і за підтвердженим ID.
people-block-tag = блокування • особистість
people-note = Повний план: docs/ARCHITECTURE.md.
settings-all = Усі
settings-all-hint = Усі налаштування в одному місці. Виберіть вкладку вище, щоб звузити список.
me-surname = Прізвище
me-identity-delete = Видалити особистість
me-identity-delete-confirm = Видалити особистість «{ $name }»? Її контакти, ключі та всю історію повідомлень буде стерто. Це неможливо скасувати.
me-sensitive = Чутливі дані
me-sensitive-local = лише локально
me-sensitive-hint = Зберігаються лише в базі на цьому пристрої (ніколи не надсилаються в мережу). Не вводьте CVV чи PIN.
me-sensitive-empty = Ще нічого не збережено.
me-sensitive-label = Назва (напр. ID-картка)
me-sensitive-value = Значення
me-sensitive-add = Зберегти локально
me-controls = Керування
privacy-block-gifs = Блокувати GIF від незнайомців
privacy-block-gifs-hint = GIF від людей поза вашими контактами показуються як звичайне посилання (захист від атак через медіа).
privacy-reduce-motion = Менше анімації
privacy-reduce-motion-hint = Вимикає анімації й переходи — економить батарею на слабших пристроях.
privacy-compact = Компактний вигляд
privacy-compact-hint = Щільніші відступи, більше вмісту на екрані.
me-security = Безпека
me-security-e2ee = Шифрування повідомлень
me-security-mls = ключі залишаються на ваших пристроях
me-security-ciphersuite = Набір шифрів
me-security-transport = Транспорт
me-security-groups = Готові зашифровані чати
me-security-local = Локальна база
me-security-local-value = бінарний файл на пристрої, без шифрування в стані спокою
me-security-note = Стан обчислюється з поточних даних. Наскрізне шифрування захищає вміст у дорозі; наступний крок — шифрування файлу бази паролем.
story-yours = Ваша історія
story-new-title = Нова історія
story-body = Вміст
story-body-ph = Що хочете показати на деякий час?
story-ttl = Видима протягом
story-ttl-15m = 15 хв
story-ttl-1h = 1 година
story-ttl-6h = 6 годин
story-ttl-24h = 24 години
story-ttl-48h = 48 годин
story-ttl-7d = 7 днів
story-publish = Опублікувати
story-expired = завершилась
story-expires-in = Завершиться через { $time }
common-delete = Видалити
common-close = Закрити
chats-section-groups = Групи
chats-groups-hint = Кожен чат зі встановленим MLS — це криптографічна група. Групи з кількох людей: у планах.
chat-wall-too-big = Файл тла завеликий (ліміт 2 МБ).
chat-media-expand = Збільшити
wall-media = Тло з файлу
wall-pick-image = Зображення
wall-pick-video = Відео
wall-clear = Прибрати тло
call-audio = Аудіодзвінок
call-video = Відеодзвінок
call-preview-ok = Камера й мікрофон працюють.
call-preview-err = Не вдалося запустити камеру/мікрофон: { $error }
call-preview-wait = Запуск перегляду...
call-note = Це локальний перегляд. P2P-дзвінок зі співрозмовником потребує сигналізації WebRTC і готується.
wallet-add-card = Додати картку
wallet-card-default = Моя картка
wallet-cards-empty = Ще немає збережених карток.
wallet-card-label = Назва
wallet-card-number = Номер картки
wallet-card-expiry = Дійсна до (ММ/РР)
wallet-card-save = Зберегти картку
service-blog = Блог
service-blog-desc = Дописи про приватність, функції та розвиток застосунку.
service-news = Новини
service-news-desc = Короткі оновлення про проєкт, мережу й безпеку.
svc-blog-posts = Дописи
svc-news-feed = Новини
service-demo-note = Демонстраційний вміст — показує макет. Справжня стрічка з'явиться разом із мережею.
blog-read-more = Читати далі
chats-filter-groups = Групи
chats-section-channels = Канали
groups-new = Нова група
groups-create = Створити групу
groups-name = Назва
groups-members = Учасники
groups-no-contacts = Спершу додайте контакт — групі потрібні учасники.
channels-new = Новий канал
channels-create = Створити канал
channels-subscribers = Підписники
channel-readonly = Публікувати може лише власник
channel-readonly-note = Ви підписані на цей канал — можете читати, але не публікувати.
chat-channel-sub = Канал · лише читання
chat-channel-owner-sub = Канал · ви публікуєте
chat-group-sub = Група · учасників: { $count }
e2ee-group = Шифрується окремо для кожного учасника (MLS)
svc-dating-people = Люди
me-font-size = Розмір шрифту
me-font-size-hint = Масштабує весь інтерфейс — зручно на малих екранах.

chats-group-tag = Група
chats-channel-tag = Канал

# --- hasło bazy ---
lock-title = База заблокована
lock-sub = Введіть пароль, щоб розблокувати розмови.
lock-password = Пароль
lock-unlock = Розблокувати
lock-wrong = Неправильний пароль. Спробуйте ще раз.
db-security = Захист бази
db-security-hint = Уся база (особи, ключі, розмови) шифрується ChaCha20-Poly1305 ключем, похідним від вашого пароля. Без нього дані не прочитати.
db-status-encrypted = Зашифрована
db-status-plain = Без пароля
db-password = Новий пароль (мін. 8 символів)
db-password-confirm = Повторіть пароль
db-set = Встановити пароль
db-change = Змінити пароль
db-remove = Видалити пароль
db-lock-now = Заблокувати зараз
db-saved = Пароль встановлено. Його запитають після перезапуску.
db-removed = Пароль видалено – база зберігається без шифрування.
db-mismatch = Паролі не збігаються.
db-too-short = Пароль має містити щонайменше 8 символів.
db-failed = Не вдалося зберегти пароль.
db-warn = Увага: забутий пароль = втрата даних, копії ключа немає.

# --- podgląd mediów i plików ---
common-collapse = Згорнути
chat-text-expand = Показати весь текст
wall-pick-file = Вибрати файл
chat-zoom-in = Збільшити
chat-zoom-out = Зменшити
chat-zoom-reset = Скинути масштаб
chat-media-save = Зберегти
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Додати людину
groups-add = Додати

# --- eksport/import i czcionka ---
chats-filter-channels = Канали
me-font-smaller = Менший шрифт
me-font-bigger = Більший шрифт
transfer-title = Резервна копія чатів
transfer-hint = Експортуйте чати з медіа в один бінарний файл або імпортуйте їх на іншому пристрої.
transfer-export = Експорт
transfer-export-all = Експортувати все
transfer-import = Імпорт
transfer-scope-all = Усі чати
transfer-scope-chat = Цей чат
transfer-password = Пароль файлу (необов’язково)
transfer-password-hint = Залиште порожнім, щоб зберегти без пароля.
transfer-download = Завантажити файл
transfer-import-title = Імпорт чатів
transfer-file = Файл бази
transfer-decode = Прочитати файл
transfer-pick-chats = Виберіть чати для імпорту
transfer-import-selected = Імпортувати вибрані
transfer-done = Імпортовано чатів: { $count }
transfer-no-file = Спочатку виберіть файл.
transfer-bad-password = Не вдалося прочитати файл (неправильний пароль або пошкоджений файл).
transfer-export-done = Файл готовий до завантаження.

# --- serwery społeczności ---
server-new = Новий сервер
server-create = Створити сервер
server-channels = Канали
server-channels-count = Каналів: { $count }
server-new-channel = Новий канал
server-kind-text = Текстовий
server-kind-announce = Оголошення
server-empty = Серверів ще немає. Створіть перший.
server-delete-confirm = Видалити сервер «{ $name }»? Його канали залишаться звичайними чатами.
server-permissions-hint = Права: власник створює канали та видаляє сервер; в «Оголошеннях» пише лише власник, у «Текстових» каналах — усі учасники.
server-open = Відкрити
server-owner-tag = Власник
server-no-channels = Каналів ще немає.
server-channel-kind = Тип каналу
server-channel-readonly-hint = Тут пише лише власник.
server-channel-text-hint = Пишуть усі учасники.

chat-delete-message = Видалити повідомлення
common-saved = Збережено

me-material = Матеріал поверхонь
me-material-hint = Вигляд карток, бульбашок і панелі навігації.
material-default = Типовий
material-matte = Матовий
material-glass = Рідке скло
language-default = Типовий ({ $language })
material-frosted = Матове скло
material-noir = Чорне скло

thought-placeholder = Що нового?
thought-send = Поділитися

qr-save = Зберегти QR-код
qr-saved = Збережено в { $path }
contact-qr-load = Завантажити QR-код
contact-qr-invalid = Це зображення не містить QR-коду.

a11y-enter-sends = Enter надсилає повідомлення
a11y-enter-sends-hint = Якщо вимкнено, Enter створює новий рядок (Shift+Enter завжди).
a11y-high-contrast = Високий контраст
a11y-high-contrast-hint = Насиченіші кольори та межі.
a11y-large-targets = Більші кнопки
a11y-large-targets-hint = Більші зони дотику для людей з обмеженнями руху.
a11y-notifications = Сповіщення
a11y-notifications-hint = Показує системне сповіщення, коли надходить повідомлення, а застосунок у фоні.
a11y-read-aloud = Читати повідомлення вголос
a11y-read-aloud-hint = Нові повідомлення озвучуються системним синтезом мовлення.
a11y-read-message = Прочитати вголос
a11y-secure-screen = Блокувати знімки екрана
a11y-secure-screen-hint = Приховує вміст на знімках і в списку останніх застосунків (FLAG_SECURE). Діє після повернення до застосунку.
chat-copy = Копіювати
chat-edit = Редагувати
chat-edited = редаговано
chat-record-stop = Зупинити запис
chat-reply = Відповісти
chat-voice = Голосове повідомлення
me-accessibility = Доступність
me-updates = Оновлення
notify-test = Надіслати тестове сповіщення
search-contacts = Контакти
search-empty = Немає результатів.
search-messages = Повідомлення
search-placeholder = Шукати контакти й повідомлення…
search-title = Пошук
update-available = Доступна версія {$version}.
update-check = Перевірити оновлення
update-checking = Перевірка оновлень…
update-current = Встановлена версія: {$version}
update-error = Не вдалося перевірити чи завантажити оновлення.
update-latest = У вас остання версія.
update-ready = Завантажено й перевірено. Встановити й перезапустити?
update-restart = Встановити й перезапустити
code-wrap = Переносити рядки
code-unwrap = Без переносу

chat-files = Файли
files-images = Фото
files-videos = Відео
files-audio = Аудіо
files-documents = Документи
files-empty = У цій розмові ще немає файлів.
files-download = Завантажити

invites-title = Сповіщення
invites-empty = Немає запрошень.
invite-from = Запрошення від { $name }
invite-accept = Прийняти
invite-decline = Відхилити

disappearing = Зникаючі повідомлення
disappearing-hint = Повідомлення в цій розмові зникають через обраний час (у обох сторін, якщо обидві налаштували).
disappearing-off = Вимк.
disappearing-1h = 1 година
disappearing-24h = 24 години
disappearing-7d = 7 днів

chat-play = Відтворити

feedback-title = Зворотний зв'язок
feedback-hint = Помилки та ідеї йдуть прямо на наш GitHub.
feedback-open = Повідомити про щось
feedback-type = Тип
feedback-type-bug = Помилка
feedback-type-feature = Функція
feedback-type-other = Інше
feedback-subject = Тема
feedback-body = Опис
feedback-diagnostics = Долучити діагностику
feedback-diagnostics-hint = Версія, платформа та мова додаються до звіту.
feedback-open-github = Відкрити на GitHub

contact-block = Заблокувати
contact-unblock = Розблокувати

preview-title = Попередній перегляд
preview-them = Привіт! Як справи?
preview-me = Чудово – так виглядатиме чат.
me-theme-hint = Тема змінює кольори всієї програми – попередній перегляд вище оновлюється одразу.

app-lock = Блокування застосунку
app-lock-hint = Захистіть застосунок PIN-кодом. Шифрування бази працює окремо.
app-lock-on = Блокування увімкнено.
app-lock-off = Вимк.
app-lock-timeout = Блокувати через
app-pin = PIN (4-8 цифр)
app-pin-confirm = Повторіть PIN
app-pin-set = Встановити PIN
app-pin-remove = Зняти блокування
app-pin-too-short = PIN має містити 4-8 цифр.
app-pin-mismatch = PIN-коди не збігаються.
app-locked-title = Застосунок заблоковано
app-locked-sub = Введіть PIN, щоб продовжити.
app-pin-wrong = Неправильний PIN.
app-unlock = Розблокувати

presence-online = У мережі
presence-just-now = Був(ла) в мережі щойно
presence-last-seen = Був(ла) в мережі { $time } тому
chats-mark-read = Позначити як прочитане
attach-media = Фото або відео
attach-file = Файл
attach-location = Геопозиція
app-unlock-biometric = Розблокувати відбитком

media-unavailable = Attachment unavailable
poll-new = Нове опитування
poll-question = Питання
poll-option = Варіант { $n }
poll-add-option = Додати варіант
poll-create = Створити опитування
poll-votes = Голосів: { $n }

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
me-avatar-change = Змінити аватар
me-avatar-remove = Видалити аватар
compression-avatar = Фото профілю
compression-avatar-enable = Стискати аватар (WebP lossless)
compression-avatar-enable-hint = Фото профілю зменшується і зберігається як WebP без втрат. Можна вимкнути для фото профілю.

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
