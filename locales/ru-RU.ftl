locale-name = Русский
settings = Настройки

profile = Профиль
    .avatar = Фото профиля
    .avatar-change = Сменить фото
    .avatar-remove = Удалить фото
    .status-online = В сети

chat-last-seen = { $minutes ->
    [0] Был(а) только что
    [1] Был(а) минуту назад
    [few] Был(а) { $minutes } минуты назад
   *[other] Был(а) { $minutes } минут назад
}

copy = Копировать
copied = Скопировано

account = Аккаунт
appearance = Внешний вид

# --- навигация ---
nav-chats = Чаты
nav-contacts = Контакты
nav-discover = Обзор
nav-communities = Сообщества
nav-me = Я

# --- общее ---
common-cancel = Отмена
common-save = Сохранить
common-back = Назад

# --- первый запуск ---
onboarding-badge = Приватно. Без сервера. Бесплатно.
onboarding-title = Ваша личность принадлежит вам
onboarding-sub = FearlessChat — локальный мессенджер: данные остаются на устройстве, а сообщения идут через mixnet Nym. Создайте первую личность.
onboarding-name = Как к вам обращаться?
onboarding-name-ph = напр. Alex
onboarding-create = Создать личность
onboarding-note = Без почты, телефона и пароля. Можно иметь несколько личностей и переключаться между ними.

# --- чаты ---
chats-title = Чаты
chats-empty-title = Тишина…
chats-empty-body = Пока нет ни одной беседы. Добавьте контакт по его Nym-адресу — свой найдёте в «Контактах».
chats-add = Добавить контакт
chats-you-prefix = Вы:

# --- беседа ---
chat-private = Приватный чат через mixnet
chat-preview-mode = Предпросмотр без mixnet
chat-placeholder = Напишите сообщение…
chat-send = Отправить
chat-empty = Начало вашей беседы. Напишите что-нибудь приятное.
chat-delivery-pending = отправка…
chat-delivery-sent = передано в mixnet
chat-delivery-failed = ошибка отправки
chat-delivery-local = только локально (предпросмотр)

# --- контакты ---
contacts-title = Контакты
contacts-your-address = Ваш Nym-адрес
contacts-your-address-hint = Поделитесь этим адресом или QR-кодом с тем, с кем хотите общаться. Адрес принадлежит этому устройству, а не облачному аккаунту.
contacts-address-loading = Адрес появится после подключения к mixnet.
contacts-copy-address = Копировать адрес
contacts-list-title = Ваши контакты
contacts-empty = В этой личности нет контактов. Добавьте кого-то по Nym-адресу или дайте отсканировать ваш QR-код.
contacts-add = Добавить контакт
contacts-delete = Удалить контакт
contacts-note = Заметка

contact-add-title = Новый контакт
contact-name = Имя или название
contact-name-ph = напр. Ola
contact-address = Nym-адрес или приглашение
contact-address-ph = souls://chat/… или просто адрес
contact-address-hint = Можно вставить приглашение целиком — приложение вырежет адрес.
contact-note-ph = Заметка (необязательно)
contact-err-invalid = Это не похоже на корректный Nym-адрес.
contact-err-duplicate = Такой контакт уже есть в этой личности.

# --- обзор / Iskra ---
discover-title = Обзор
discover-badge = Модуль знакомств • просмотр
discover-demo-title = Знакомства без центрального сервера
discover-demo-body = Ниже рабочий предпросмотр колоды с демонстрационными профилями. В полной версии анкеты — необязательный слой над личностью, а мэтчи и чат идут через mixnet.
discover-like = Нравится
discover-pass = Пропустить
discover-liked-note = Лайк сохранён (демо). Мэтчи и чат появятся вместе с модулем.
discover-end-title = Пока это всё
discover-end-body = Это был предпросмотр колоды. В настоящем модуле профили приходят от людей, которые осознанно поделились карточкой.
discover-again = Заново
discover-progress = Профиль { $current } из { $total }

# --- сообщества ---
communities-title = Сообщества
communities-status = В разработке
communities-lead = Публичная часть FearlessChat на открытых протоколах — без сервера, который нужно содержать.
communities-nostr-title = Переносимый профиль (Nostr)
communities-nostr-body = Ваша личность — это пара ключей. Профиль, подписчиков и посты можно забрать в любое приложение Nostr — и отсюда, без чьего-либо разрешения.
communities-groups-title = Группы и каналы
communities-groups-body = Сообщества, модерируемые локально участниками, со сквозным шифрованием приватных бесед. Без глобального цензора и единой точки отказа.
communities-media-title = Медиа
communities-media-body = Фото и файлы не помещаются в mixnet. Они будут шифроваться на устройстве и храниться вне его — через mixnet пройдёт только указатель и ключ.
communities-note = Точный объём и порядок работ: docs/ARCHITECTURE.md.

# --- кошелёк ---
wallet-title = Кошелёк
wallet-status = В разработке
wallet-lead = P2P-платежи без посредника — планируются как некастодиальный Lightning (Nostr Wallet Connect / LNURL). Приложение никогда не хранит ваши средства.
wallet-lightning-title = Платежи и чаевые
wallet-lightning-body = Платить и получать через собственный кошелёк Lightning. Без баланса в FearlessChat и без заморозки средств.
wallet-legal-title = Прежде чем это станет серьёзным
wallet-legal-body = Посредничество в платежах влечёт регуляторные обязанности (KYC/AML), налоги и правила магазинов приложений. Сначала юридическое решение, потом код — никаких фиктивных балансов.
wallet-note = Детали и открытые решения: docs/ARCHITECTURE.md, раздел «Платежи».
wallet-row = Кошелёк
wallet-row-sub = P2P-платежи — скоро

# --- я / профиль ---
me-title = Я
me-identity = Ваша личность
me-identities = Личности
me-add-identity = Добавить личность
me-edit = Редактировать профиль
me-name = Имя
me-bio = О себе
me-bio-ph = Несколько слов о себе (необязательно)
me-save = Сохранить профиль
me-saved = Сохранено
me-verified = Подтверждена
me-not-verified = Не подтверждена
me-verification-title = Подтверждение личности
me-verification-status = В подготовке
me-verification-body = Значок «verified» появится только после проверки документа доверенным эмитентом (напр. mObywatel / eIDAS) и будет подписан криптографически. Обычное поле профиля ничего не доказывает, поэтому мы его не показываем.
me-network = Соединение
me-address-none = Nym-адрес ещё не готов.
me-local-title = Ваши данные остаются здесь
me-local-body = Личности, контакты и история хранятся только на этом устройстве. Нет сервера FearlessChat, облачного аккаунта или копии вне вашего контроля.
me-about = FearlessChat 0.2.0 • Rust + Dioxus + mixnet Nym

# --- добавить личность ---
identity-add-title = Новая личность
identity-name-ph = напр. Alex — личное
identity-create = Создать личность

qr-error = Не удалось создать QR-код.

# --- состояние сети ---
net-starting = Запуск…
net-connecting = Подключение…
net-ready = Подключено
net-error = Отключено
net-preview = Просмотр

# --- дни ---
day-today = Сегодня
day-yesterday = Вчера

# --- модальное окно / чат ---
modal-close = Закрыть
chat-not-found = Беседа не найдена
contacts-delete-confirm = Удалить контакт «{ $name }» вместе с историей? Это нельзя отменить.

# --- E2EE / MLS ---
e2ee-ready = Сквозное шифрование (MLS)
e2ee-waiting = Ожидание второй стороны — сообщения подождут.
e2ee-retry = Повторить

# --- хаб сервисов / обзор ---
discover-hub-lead = Включайте сервисы, которые нужны под рукой. Нижняя панель меняется вместе с ними.
service-dating = Знакомства
service-dating-desc = Колода анкет, лайки и мэтчи. Необязательный слой над личностью.
service-social = Сообщества
service-social-desc = Публичные профили, посты и группы на открытых протоколах (Nostr / MLS).
service-auctions = Аукционы
service-inpost = InPost
service-auctions-desc = Покупка и продажа без посредника. Модуль в подготовке.
service-inpost-desc = Посылки и постаматы. Планируется внешний сервис.
service-ready = Доступно
service-soon = Скоро
service-open = Открыть
service-enable = Включить
service-back = Назад к сервисам
service-planned-title = В подготовке
service-planned-body = У этого модуля пока нет функций. Вместо муляжа мы показываем план в docs/ARCHITECTURE.md.
service-about-title = О модуле
service-about-body = Объём и порядок работ: docs/ARCHITECTURE.md в репозитории.

svc-dating-deck = Колода
svc-dating-liked = Избранные
svc-about = Инфо
svc-social-feed = Каналы
svc-auctions-screen = Аукционы
svc-inpost-screen = Посылки
discover-liked-empty = Вы пока ничего не лайкнули.

# --- я / настройки ---
me-settings-sub = Личности, тема, язык и приватность.
me-identities-hint = Нажмите на личность, чтобы изменить её. Удерживайте, чтобы переключить.
me-theme = Тема
me-language = Язык
me-language-hint = Отсутствующие переводы заменяются английскими.
identity-edit-title = Изменить личность

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- чат: расширения ---
chat-self-sub = Заметки только на этом устройстве
chat-self-banner = Это разговор с самим собой — ничего не покидает устройство.
chat-emoji = Эмодзи
chat-attach = Прикрепить файл
chat-file-too-big = Файл слишком большой (лимит 32 КБ через mixnet).
chat-file-open = Открыть

service-disable = Выключить

chat-wallpaper = Фон чата
wall-default = По умолчанию
wall-aurora = Аврора
wall-dusk = Сумерки
wall-mint = Мята
wall-rose = Роза
wall-amber = Янтарь

me-stats = Беседы на этом устройстве
me-stats-hint = Размер включает содержимое сообщений и вложения из локальной базы.
me-stats-line = { $count ->
    [one] { $count } сообщение • { $size }
    [few] { $count } сообщения • { $size }
   *[other] { $count } сообщений • { $size }
}
# --- uzupełnienie tłumaczeń ---
settings-account = Аккаунт
settings-appearance = Внешний вид
settings-language = Язык
settings-privacy = Приватность и безопасность
settings-accessibility = Доступность
settings-data = Данные
me-accent = Акцентный цвет
me-accent-hint = Перекрашивает кнопки, значки и градиенты во всех темах.
me-accent-default = По умолчанию в теме
me-reset = Сброс
chats-filter-all = Все
chats-filter-unread = Непрочитанные
chats-filter-people = Люди
chats-filter-empty = Ничего не соответствует фильтру.
chats-section-notes = Заметки
chats-section-people = Люди
chats-self-tag = Вы
wall-custom = Свой цвет
discover-block = Заблокировать
discover-swipe-hint = Перетащите карточку влево или вправо.
people-meet-title = Знакомства с людьми
people-meet-body = Случайные чаты (как Omegle) требуют места встречи, где два человека онлайн могут найти друг друга. План: лобби на открытом релее + сигналинг через mixnet, а аудио и видео напрямую P2P (WebRTC).
people-block-title = Блокировки
people-block-body = Заблокированный человек больше не появляется ни в колоде, ни в чатах. Блокировка работает по личности, а в будущем — по подтверждённому ID.
people-block-tag = блокировка • личность
people-note = Полный план: docs/ARCHITECTURE.md.
settings-all = Все
settings-all-hint = Все настройки в одном месте. Выберите вкладку выше, чтобы сузить список.
me-surname = Фамилия
me-identity-delete = Удалить личность
me-identity-delete-confirm = Удалить личность «{ $name }»? Её контакты, ключи и вся история сообщений будут удалены. Это нельзя отменить.
me-sensitive = Чувствительные данные
me-sensitive-local = только локально
me-sensitive-hint = Хранятся только в базе на этом устройстве (никогда не отправляются в сеть). Не вводите CVV или PIN.
me-sensitive-empty = Пока ничего не сохранено.
me-sensitive-label = Название (напр. паспорт)
me-sensitive-value = Значение
me-sensitive-add = Сохранить локально
me-controls = Управление
privacy-block-gifs = Блокировать GIF от незнакомцев
privacy-block-gifs-hint = GIF от людей вне ваших контактов показываются обычной ссылкой (защита от атак через медиа).
privacy-reduce-motion = Меньше анимации
privacy-reduce-motion-hint = Отключает анимации и переходы — экономит батарею на слабых устройствах.
privacy-compact = Компактный интерфейс
privacy-compact-hint = Плотнее отступы, больше содержимого на экране.
me-security = Безопасность
me-security-e2ee = Шифрование сообщений
me-security-mls = ключи остаются на ваших устройствах
me-security-ciphersuite = Набор шифров
me-security-transport = Транспорт
me-security-groups = Готовые зашифрованные чаты
me-security-local = Локальная база
me-security-local-value = бинарный файл на устройстве, без шифрования при хранении
me-security-note = Статус вычисляется по текущим данным. Сквозное шифрование защищает содержимое при передаче; следующий шаг — шифрование файла базы паролем.
story-yours = Ваша история
story-new-title = Новая история
story-body = Содержимое
story-body-ph = Что хотите показать на время?
story-ttl = Видно
story-ttl-15m = 15 мин
story-ttl-1h = 1 час
story-ttl-6h = 6 часов
story-ttl-24h = 24 часа
story-ttl-48h = 48 часов
story-ttl-7d = 7 дней
story-publish = Опубликовать
story-expired = истекла
story-expires-in = Истекает через { $time }
common-delete = Удалить
common-close = Закрыть
chats-groups-hint = Каждый чат с установленным MLS — криптографическая группа. Группы на несколько человек: в планах.
chat-wall-too-big = Файл фона слишком большой (лимит 2 МБ).
chat-media-expand = Увеличить
wall-media = Фон из файла
wall-pick-image = Изображение
wall-pick-video = Видео
wall-clear = Убрать фон
call-audio = Аудиозвонок
call-video = Видеозвонок
call-preview-ok = Камера и микрофон работают.
call-preview-err = Не удалось запустить камеру/микрофон: { $error }
call-preview-wait = Запуск предпросмотра…
call-note = Это локальный предпросмотр. P2P-звонок с собеседником требует сигналинга WebRTC и готовится.
wallet-add-card = Добавить карту
wallet-card-default = Моя карта
wallet-cards-empty = Карты пока не сохранены.
wallet-card-label = Название
wallet-card-number = Номер карты
wallet-card-expiry = Действует до (ММ/ГГ)
wallet-card-save = Сохранить карту
service-blog = Блог
service-blog-desc = Посты о приватности, возможностях и планах приложения.
service-news = Новости
service-news-desc = Короткие новости проекта, сети и безопасности.
svc-blog-posts = Посты
svc-news-feed = Новости
service-demo-note = Демонстрационный контент — показывает вёрстку. Настоящая лента появится вместе с сетью.
blog-read-more = Читать дальше
chats-filter-groups = Группы
chats-section-channels = Каналы
chats-section-groups = Группы
groups-new = Новая группа
groups-create = Создать группу
groups-name = Название
groups-members = Участники
groups-no-contacts = Сначала добавьте контакт — группе нужны участники.
channels-new = Новый канал
channels-create = Создать канал
channels-subscribers = Подписчики
channel-readonly = Публиковать может только владелец
channel-readonly-note = Вы подписаны на этот канал — можно читать, но не публиковать.
chat-channel-sub = Канал · только чтение
chat-channel-owner-sub = Канал · вы публикуете
chat-group-sub = Группа · участников: { $count }
e2ee-group = Шифрование отдельно для каждого участника (MLS)
svc-dating-people = Люди
me-font-size = Размер шрифта
me-font-size-hint = Масштабирует весь интерфейс — удобно на маленьких экранах.

chats-group-tag = Группа
chats-channel-tag = Канал

# --- hasło bazy ---
lock-title = База заблокирована
lock-sub = Введите пароль, чтобы разблокировать переписки.
lock-password = Пароль
lock-unlock = Разблокировать
lock-wrong = Неверный пароль. Попробуйте ещё раз.
db-security = Защита базы
db-security-hint = Вся база (личности, ключи, переписки) шифруется ChaCha20-Poly1305 ключом, производным от вашего пароля. Без него данные не прочитать.
db-status-encrypted = Зашифрована
db-status-plain = Без пароля
db-password = Новый пароль (мин. 8 символов)
db-password-confirm = Повторите пароль
db-set = Задать пароль
db-change = Изменить пароль
db-remove = Удалить пароль
db-lock-now = Заблокировать сейчас
db-saved = Пароль задан. Он понадобится после перезапуска.
db-removed = Пароль удалён — база сохраняется без шифрования.
db-mismatch = Пароли не совпадают.
db-too-short = Пароль должен быть не короче 8 символов.
db-failed = Не удалось сохранить пароль.
db-warn = Внимание: забытый пароль = потеря данных, копии ключа нет.

# --- podgląd mediów i plików ---
common-collapse = Свернуть
chat-text-expand = Показать весь текст
wall-pick-file = Выбрать файл
chat-zoom-in = Увеличить
chat-zoom-out = Уменьшить
chat-zoom-reset = Сбросить масштаб
chat-media-save = Сохранить
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = Добавить человека
groups-add = Добавить

# --- eksport/import i czcionka ---
chats-filter-channels = Каналы
me-font-smaller = Меньше шрифт
me-font-bigger = Больше шрифт
transfer-title = Резервная копия чатов
transfer-hint = Экспортируйте чаты с медиа в один бинарный файл или импортируйте их на другом устройстве.
transfer-export = Экспорт
transfer-export-all = Экспортировать всё
transfer-import = Импорт
transfer-scope-all = Все чаты
transfer-scope-chat = Этот чат
transfer-password = Пароль файла (необязательно)
transfer-password-hint = Оставьте пустым, чтобы сохранить без пароля.
transfer-download = Скачать файл
transfer-import-title = Импорт чатов
transfer-file = Файл базы
transfer-decode = Прочитать файл
transfer-pick-chats = Выберите чаты для импорта
transfer-import-selected = Импортировать выбранные
transfer-done = Импортировано чатов: { $count }
transfer-no-file = Сначала выберите файл.
transfer-bad-password = Не удалось прочитать файл (неверный пароль или файл повреждён).
transfer-export-done = Файл готов к скачиванию.

# --- serwery społeczności ---
server-new = Новый сервер
server-create = Создать сервер
server-channels = Каналы
server-channels-count = Каналов: { $count }
server-new-channel = Новый канал
server-kind-text = Текстовый
server-kind-announce = Объявления
server-empty = Серверов пока нет. Создайте первый.
server-delete-confirm = Удалить сервер «{ $name }»? Его каналы останутся обычными чатами.
server-permissions-hint = Права: владелец создаёт каналы и удаляет сервер; в «Объявлениях» пишет только владелец, в «Текстовых» каналах — все участники.
server-open = Открыть
server-owner-tag = Владелец
server-no-channels = Каналов пока нет.
server-channel-kind = Тип канала
server-channel-readonly-hint = Здесь пишет только владелец.
server-channel-text-hint = Пишут все участники.

chat-delete-message = Удалить сообщение
common-saved = Сохранено

me-material = Материал поверхностей
me-material-hint = Внешний вид карточек, пузырей и панели навигации.
material-default = По умолчанию
material-matte = Матовый
material-glass = Жидкое стекло
language-default = По умолчанию ({ $language })
material-frosted = Матовое стекло
material-noir = Чёрное стекло

thought-placeholder = Что нового?
thought-send = Поделиться

qr-save = Сохранить QR-код
qr-saved = Сохранено в { $path }
contact-qr-load = Загрузить QR-код
contact-qr-invalid = На этом изображении нет QR-кода.

a11y-enter-sends = Enter отправляет сообщение
a11y-enter-sends-hint = Если выключено, Enter создаёт новую строку (Shift+Enter всегда).
a11y-high-contrast = Высокий контраст
a11y-high-contrast-hint = Более яркие цвета и границы.
a11y-large-targets = Крупные кнопки
a11y-large-targets-hint = Большие области касания для людей с ограничениями движения.
a11y-notifications = Уведомления
a11y-notifications-hint = Показывает системное уведомление, когда приходит сообщение, а приложение в фоне.
a11y-read-aloud = Читать сообщения вслух
a11y-read-aloud-hint = Новые сообщения озвучиваются системным синтезом речи.
a11y-read-message = Прочитать вслух
a11y-secure-screen = Блокировать скриншоты
a11y-secure-screen-hint = Скрывает содержимое на скриншотах и в списке недавних приложений (FLAG_SECURE). Применяется при возврате в приложение.
chat-copy = Копировать
chat-edit = Изменить
chat-edited = изменено
chat-record-stop = Остановить запись
chat-reply = Ответить
chat-voice = Голосовое сообщение
me-accessibility = Доступность
me-updates = Обновления
notify-test = Отправить тестовое уведомление
search-contacts = Контакты
search-empty = Ничего не найдено.
search-messages = Сообщения
search-placeholder = Искать контакты и сообщения…
search-title = Поиск
update-available = Доступна версия {$version}.
update-check = Проверить обновления
update-checking = Проверка обновлений…
update-current = Установленная версия: {$version}
update-error = Не удалось проверить или скачать обновление.
update-latest = У вас последняя версия.
update-ready = Скачано и проверено. Установить и перезапустить?
update-restart = Установить и перезапустить
code-wrap = Переносить строки
code-unwrap = Без переноса

chat-files = Файлы
files-images = Фото
files-videos = Видео
files-audio = Аудио
files-documents = Документы
files-empty = В этой беседе пока нет файлов.
files-download = Скачать

invites-title = Уведомления
invites-empty = Нет ожидающих приглашений.
invite-from = Приглашение от { $name }
invite-accept = Принять
invite-decline = Отклонить

disappearing = Исчезающие сообщения
disappearing-hint = Сообщения в этой беседе исчезают через выбранное время (у обеих сторон, если обе настроили).
disappearing-off = Выкл.
disappearing-1h = 1 час
disappearing-24h = 24 часа
disappearing-7d = 7 дней

chat-play = Воспроизвести

feedback-title = Обратная связь
feedback-hint = Ошибки и идеи идут прямо в наш GitHub.
feedback-open = Сообщить о чём-то
feedback-type = Тип
feedback-type-bug = Ошибка
feedback-type-feature = Функция
feedback-type-other = Другое
feedback-subject = Тема
feedback-body = Описание
feedback-diagnostics = Приложить диагностику
feedback-diagnostics-hint = Версия, платформа и язык будут добавлены к отчёту.
feedback-open-github = Открыть на GitHub

contact-block = Заблокировать
contact-unblock = Разблокировать

preview-title = Предпросмотр
preview-them = Привет! Как дела?
preview-me = Отлично – так будет выглядеть чат.
me-theme-hint = Тема меняет цвета всего приложения – предпросмотр выше обновляется сразу.

app-lock = Блокировка приложения
app-lock-hint = Защитите приложение PIN-кодом. Шифрование базы работает отдельно.
app-lock-on = Блокировка включена.
app-lock-off = Выкл.
app-lock-timeout = Блокировать через
app-pin = PIN (4-8 цифр)
app-pin-confirm = Повторите PIN
app-pin-set = Задать PIN
app-pin-remove = Снять блокировку
app-pin-too-short = PIN должен содержать 4-8 цифр.
app-pin-mismatch = PIN-коды не совпадают.
app-locked-title = Приложение заблокировано
app-locked-sub = Введите PIN, чтобы продолжить.
app-pin-wrong = Неверный PIN.
app-unlock = Разблокировать

presence-online = В сети
presence-just-now = Был(а) в сети только что
presence-last-seen = Был(а) в сети { $time } назад
chats-mark-read = Отметить как прочитанное
attach-media = Фото или видео
attach-file = Файл
attach-location = Геопозиция
app-unlock-biometric = Разблокировать отпечатком

media-unavailable = Attachment unavailable
poll-new = Новый опрос
poll-question = Вопрос
poll-option = Вариант { $n }
poll-add-option = Добавить вариант
poll-create = Создать опрос
poll-votes = Голосов: { $n }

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
me-avatar-change = Изменить аватар
me-avatar-remove = Удалить аватар
compression-avatar = Фото профиля
compression-avatar-enable = Сжимать аватар (WebP lossless)
compression-avatar-enable-hint = Фото профиля уменьшается и сохраняется как WebP без потерь. Можно отключить для фото профиля.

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
