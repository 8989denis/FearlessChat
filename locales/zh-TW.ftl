locale-name = 中文（繁體）
settings = 設定

profile = 個人資料
    .avatar = 頭像
    .avatar-change = 更換頭像
    .avatar-remove = 移除頭像
    .status-online = 目前在線

chat-last-seen = { $minutes ->
    [0] 剛剛活躍
    [1] 一分鐘前活躍
   *[other] { $minutes } 分鐘前活躍
}

copy = 複製
copied = 已複製

account = 帳戶
appearance = 外觀

# --- 導覽 ---
nav-chats = 聊天
nav-contacts = 聯絡人
nav-discover = 探索
nav-communities = 社群
nav-me = 我的

# --- 通用 ---
common-cancel = 取消
common-save = 儲存
common-back = 返回

# --- 首次啟動 ---
onboarding-badge = 私密。無伺服器。免費。
onboarding-title = 你的身分屬於你
onboarding-sub = FearlessChat 是本地優先的通訊工具：資料留在本裝置，訊息經 Nym mixnet 傳送。建立你的第一個身分即可開始。
onboarding-name = 我們該怎麼稱呼你？
onboarding-name-ph = 例如 Alex
onboarding-create = 建立身分
onboarding-note = 不需要電子郵件、電話或密碼。你可以擁有多個身分並隨時切換。

# --- 聊天 ---
chats-title = 聊天
chats-empty-title = 一片安靜…
chats-empty-body = 還沒有任何對話。用對方的 Nym 位址新增聯絡人吧——你的位址在「聯絡人」中。
chats-add = 新增聯絡人
chats-you-prefix = 你：

# --- 會話 ---
chat-private = 經 mixnet 的私密聊天
chat-preview-mode = 無 mixnet 的預覽
chat-placeholder = 輸入訊息…
chat-send = 傳送
chat-empty = 這是你們對話的開始。說點好聽的話吧。
chat-delivery-pending = 傳送中…
chat-delivery-sent = 已交給 mixnet
chat-delivery-failed = 傳送失敗
chat-delivery-local = 僅本地（預覽）

# --- 聯絡人 ---
contacts-title = 聯絡人
contacts-your-address = 你的 Nym 位址
contacts-your-address-hint = 將這個位址或 QR 碼分享給你想聊天的人。位址屬於本裝置，而不是雲端帳戶。
contacts-address-loading = 連上 mixnet 後會顯示位址。
contacts-copy-address = 複製位址
contacts-list-title = 你的聯絡人
contacts-empty = 此身分下尚無聯絡人。用 Nym 位址新增，或讓對方掃描你的 QR 碼。
contacts-add = 新增聯絡人
contacts-delete = 刪除聯絡人
contacts-note = 備註

contact-add-title = 新聯絡人
contact-name = 姓名或暱稱
contact-name-ph = 例如 Ola
contact-address = Nym 位址或邀請
contact-address-ph = souls://chat/… 或直接位址
contact-address-hint = 可以整段貼上邀請——應用程式會自動擷取位址。
contact-note-ph = 備註（選填）
contact-err-invalid = 這看起來不是有效的 Nym 位址。
contact-err-duplicate = 此身分下已有這個聯絡人。

# --- 探索 / Iskra ---
discover-title = 探索
discover-badge = 交友模組・預覽
discover-demo-title = 沒有中央伺服器的約會
discover-demo-body = 下方是含示範資料的可用卡牌預覽。完整版中約會是身分之上的選用層，配對與聊天透過 mixnet 進行。
discover-like = 喜歡
discover-pass = 略過
discover-liked-note = 已儲存喜歡（示範）。配對與聊天會在模組上線後提供。
discover-end-title = 目前就這樣
discover-end-body = 這只是卡牌預覽。真正的模組中，資料來自主動分享名片的人。
discover-again = 重新開始
discover-progress = 第 { $current } 個資料，共 { $total } 個

# --- 社群 ---
communities-title = 社群
communities-status = 設計中
communities-lead = FearlessChat 的公開部分基於開放協定——不需要你維護伺服器。
communities-nostr-title = 可攜帶的個人資料（Nostr）
communities-nostr-body = 你的身分是一對金鑰。資料、追蹤者和貼文都可以帶到任何支援 Nostr 的應用程式——從這裡出發，無需許可。
communities-groups-title = 群組與頻道
communities-groups-body = 由成員本地管理的社群，私聊端對端加密。沒有全球審查者，也沒有單點故障。
communities-media-title = 媒體
communities-media-body = 圖片和檔案無法通過 mixnet。它們會在裝置上加密並存放在別處——mixnet 只傳遞指標和金鑰。
communities-note = 具體範圍和順序見 docs/ARCHITECTURE.md。

# --- 錢包 ---
wallet-title = 錢包
wallet-status = 設計中
wallet-lead = 點對點支付，無中間人——計畫為非託管的 Lightning（Nostr Wallet Connect / LNURL）。應用程式從不保管你的資金。
wallet-lightning-title = 支付與打賞
wallet-lightning-body = 透過你自己的 Lightning 錢包付款和收款。FearlessChat 內沒有餘額，也不鎖定資金。
wallet-legal-title = 在正式啟用之前
wallet-legal-body = 支付中介涉及監管義務（KYC/AML）、稅務和應用程式商店規則。先做法律決定，再寫程式——不展示虛假餘額。
wallet-note = 細節和待定決策：docs/ARCHITECTURE.md 的「支付」一節。
wallet-row = 錢包
wallet-row-sub = 點對點支付——即將推出

# --- 我的 / 資料 ---
me-title = 我的
me-identity = 你的身分
me-identities = 身分
me-add-identity = 新增身分
me-edit = 編輯資料
me-name = 姓名或暱稱
me-bio = 關於我
me-bio-ph = 簡單介紹自己（選填）
me-save = 儲存資料
me-saved = 已儲存
me-verified = 已驗證
me-not-verified = 未驗證
me-verification-title = 身分驗證
me-verification-status = 準備中
me-verification-body = 「已驗證」徽章只有在可信簽發者（如 mObywatel / eIDAS）核驗證件後才會出現，並帶有密碼學簽章。僅憑資料欄位什麼都證明不了，所以我們暫不顯示。
me-network = 連線
me-address-none = Nym 位址尚未就緒。
me-local-title = 你的資料留在這裡
me-local-body = 身分、聯絡人和聊天紀錄只保存在本裝置上。沒有 FearlessChat 伺服器、沒有雲端帳戶，也沒有你控制之外的副本。
me-about = FearlessChat 0.2.0 • Rust + Dioxus + Nym mixnet

# --- 新增身分 ---
identity-add-title = 新身分
identity-name-ph = 例如 Alex — 私人
identity-create = 建立身分

qr-error = 無法產生 QR 碼。

# --- 網路狀態 ---
net-starting = 啟動中…
net-connecting = 連線中…
net-ready = 已連線
net-error = 已中斷
net-preview = 預覽

# --- 日期 ---
day-today = 今天
day-yesterday = 昨天

# --- 彈窗 / 聊天 ---
modal-close = 關閉
chat-not-found = 找不到會話
contacts-delete-confirm = 刪除聯絡人「{ $name }」及其聊天紀錄？此操作無法復原。

# --- E2EE / MLS ---
e2ee-ready = 端對端加密（MLS）
e2ee-waiting = 等待對方連線——訊息會排隊等待。
e2ee-retry = 重試

# --- 服務中心 / 探索 ---
discover-hub-lead = 啟用你想隨手使用的服務。底部列會隨之變化。
service-dating = 交友
service-dating-desc = 資料卡牌、喜歡和配對。身分之上的選用層。
service-social = 社群
service-social-desc = 基於開放協定的公開資料、貼文和群組（Nostr / MLS）。
service-auctions = 拍賣
service-inpost = InPost
service-auctions-desc = 無中間人買賣。模組準備中。
service-inpost-desc = 包裹與取件櫃。計畫中的外部服務。
service-ready = 可用
service-soon = 即將推出
service-open = 開啟
service-enable = 啟用
service-back = 返回服務
service-planned-title = 準備中
service-planned-body = 此模組還沒有可用功能。我們不展示假介面，而是把計畫寫在 docs/ARCHITECTURE.md。
service-about-title = 關於模組
service-about-body = 工作範圍和順序：儲存庫中的 docs/ARCHITECTURE.md。

svc-dating-deck = 卡牌
svc-dating-liked = 喜歡
svc-about = 資訊
svc-social-feed = 頻道
svc-auctions-screen = 拍賣
svc-inpost-screen = 包裹
discover-liked-empty = 你還沒有喜歡任何資料。

# --- 我的 / 設定 ---
me-settings-sub = 身分、主題、語言與隱私。
me-identities-hint = 點擊身分進行編輯。長按可切換身分。
me-theme = 主題
me-language = 語言
me-language-hint = 缺少的翻譯會以英文補足。
identity-edit-title = 編輯身分

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- 聊天：擴充 ---
chat-self-sub = 僅保存在本裝置的筆記
chat-self-banner = 這是與自己的對話——任何內容都不會離開本裝置。
chat-emoji = 表情符號
chat-attach = 附加檔案
chat-file-too-big = 檔案太大（經 mixnet 限制 32 KB）。
chat-file-open = 開啟

service-disable = 停用

chat-wallpaper = 聊天背景
wall-default = 預設
wall-aurora = 極光
wall-dusk = 黃昏
wall-mint = 薄荷
wall-rose = 玫瑰
wall-amber = 琥珀

me-stats = 本裝置上的對話
me-stats-hint = 大小包含訊息內容和本地資料庫中儲存的附件。
me-stats-line = { $count } 則訊息 • { $size }

# --- uzupełnienie tłumaczeń ---
settings-account = 帳戶
settings-appearance = 外觀
settings-language = 語言
settings-privacy = 隱私與安全
settings-accessibility = 無障礙
settings-data = 資料
me-accent = 強調色
me-accent-hint = 在每個主題中重新為按鈕、徽章和漸層上色。
me-accent-default = 主題預設
me-reset = 重設
chats-filter-all = 全部
chats-filter-unread = 未讀
chats-filter-people = 人物
chats-filter-empty = 沒有符合篩選條件的項目。
chats-section-notes = 筆記
chats-section-people = 人物
chats-self-tag = 你
wall-custom = 自訂顏色
discover-block = 封鎖
discover-swipe-hint = 將卡片向左或向右拖曳。
people-meet-title = 與人相遇
people-meet-body = 隨機聊天（像 Omegle）需要一個讓兩個線上使用者互相找到對方的會合點。計畫：在開放 relay 上的大廳 + 經 mixnet 的訊號交換，音訊/視訊則直接 P2P（WebRTC）。
people-block-title = 封鎖
people-block-body = 被封鎖的人不會再出現在卡牌或聊天中。封鎖依據身分，未來將依據已驗證的 ID。
people-block-tag = 封鎖 • 身分
people-note = 完整計畫：docs/ARCHITECTURE.md。
settings-all = 全部
settings-all-hint = 所有設定集中在這裡。點選上方分頁可縮小範圍。
me-surname = 姓氏
me-identity-delete = 刪除身分
me-identity-delete-confirm = 刪除身分「{ $name }」？其聯絡人、金鑰和所有聊天紀錄都將被移除。此操作無法復原。
me-sensitive = 敏感資料
me-sensitive-local = 僅本地
me-sensitive-hint = 僅儲存在本裝置的資料庫中（絕不傳送到網路）。請勿輸入 CVV 或 PIN。
me-sensitive-empty = 尚未儲存任何資料。
me-sensitive-label = 標籤（例如身分證）
me-sensitive-value = 值
me-sensitive-add = 儲存到本地
me-controls = 控制項
privacy-block-gifs = 封鎖陌生人的 GIF
privacy-block-gifs-hint = 來自非聯絡人的 GIF 會顯示為純文字連結（防範以媒體為基礎的攻擊）。
privacy-reduce-motion = 減少動態效果
privacy-reduce-motion-hint = 停用動畫和轉場——較弱的裝置可節省電量。
privacy-compact = 精簡版面
privacy-compact-hint = 間距更緊湊，螢幕上顯示更多內容。
me-security = 安全性
me-security-e2ee = 訊息加密
me-security-mls = 金鑰留在你的裝置上
me-security-ciphersuite = 加密套件
me-security-transport = 傳輸
me-security-groups = 已就緒的加密聊天
me-security-local = 本地資料庫
me-security-local-value = 裝置上的二進位檔案，靜態時未加密
me-security-note = 狀態是根據目前資料計算。端對端加密保護傳輸中的內容；以密碼加密資料庫檔案是下一步。
story-yours = 你的限時動態
story-new-title = 新限時動態
story-body = 內容
story-body-ph = 想展示什麼一陣子？
story-ttl = 顯示時間
story-ttl-15m = 15 分鐘
story-ttl-1h = 1 小時
story-ttl-6h = 6 小時
story-ttl-24h = 24 小時
story-ttl-48h = 48 小時
story-ttl-7d = 7 天
story-publish = 發布
story-expired = 已過期
story-expires-in = { $time } 後過期
common-delete = 刪除
common-close = 關閉
chats-section-groups = 群組
chats-groups-hint = 每個已建立 MLS 的聊天都是密碼學群組。多人群組：計畫中。
chat-wall-too-big = 背景圖片檔案太大（上限 2 MB）。
chat-media-expand = 放大
wall-media = 從檔案選擇背景
wall-pick-image = 圖片
wall-pick-video = 影片
wall-clear = 移除背景
call-audio = 語音通話
call-video = 視訊通話
call-preview-ok = 相機和麥克風可正常運作。
call-preview-err = 無法啟動相機/麥克風：{ $error }
call-preview-wait = 正在啟動預覽…
call-note = 這是本地預覽。與對方的 P2P 通話需要 WebRTC 訊號交換，正在準備中。
wallet-add-card = 新增卡片
wallet-card-default = 我的卡片
wallet-cards-empty = 尚未儲存任何卡片。
wallet-card-label = 標籤
wallet-card-number = 卡號
wallet-card-expiry = 有效期限（MM/YY）
wallet-card-save = 儲存卡片
service-blog = 部落格
service-blog-desc = 關於隱私、功能以及應用程式未來方向的貼文。
service-news = 新聞
service-news-desc = 來自專案、網路和安全性的簡短更新。
svc-blog-posts = 貼文
svc-news-feed = 新聞
service-demo-note = 示範內容——僅展示版面。真正的內容來源將隨網路上線。
blog-read-more = 閱讀更多
chats-filter-groups = 群組
chats-section-channels = 頻道
groups-new = 新群組
groups-create = 建立群組
groups-name = 名稱
groups-members = 成員
groups-no-contacts = 請先新增聯絡人——群組需要成員。
channels-new = 新頻道
channels-create = 建立頻道
channels-subscribers = 訂閱者
channel-readonly = 只有擁有者可以發文
channel-readonly-note = 你訂閱了這個頻道——可以閱讀，但不能發文。
chat-channel-sub = 頻道 · 唯讀
chat-channel-owner-sub = 頻道 · 由你發布
chat-group-sub = 群組 · { $count } 位成員
e2ee-group = 為每位成員分別加密（MLS）
svc-dating-people = 人物
me-font-size = 字型大小
me-font-size-hint = 縮放整個介面——在小螢幕上很方便。

chats-group-tag = 群組
chats-channel-tag = 頻道

# --- hasło bazy ---
lock-title = 資料庫已鎖定
lock-sub = 輸入密碼以解鎖聊天。
lock-password = 密碼
lock-unlock = 解鎖
lock-wrong = 密碼錯誤，請重試。
db-security = 資料庫保護
db-security-hint = 整個資料庫（身分、金鑰、聊天）都以由密碼衍生的金鑰透過 ChaCha20-Poly1305 加密。沒有密碼就無法讀取資料。
db-status-encrypted = 已加密
db-status-plain = 無密碼
db-password = 新密碼（至少 8 個字元）
db-password-confirm = 重複密碼
db-set = 設定密碼
db-change = 變更密碼
db-remove = 移除密碼
db-lock-now = 立即鎖定
db-saved = 密碼已設定。重新啟動後會要求輸入。
db-removed = 密碼已移除 – 資料庫將以未加密方式儲存。
db-mismatch = 兩次密碼不一致。
db-too-short = 密碼至少需要 8 個字元。
db-failed = 無法儲存密碼。
db-warn = 注意：忘記密碼等於資料遺失 – 沒有金鑰備份。

# --- podgląd mediów i plików ---
common-collapse = 收合
chat-text-expand = 展開全文
wall-pick-file = 選擇檔案
chat-zoom-in = 放大
chat-zoom-out = 縮小
chat-zoom-reset = 重設縮放
chat-media-save = 儲存
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = 新增成員
groups-add = 新增

# --- eksport/import i czcionka ---
chats-filter-channels = 頻道
me-font-smaller = 更小字型
me-font-bigger = 更大字型
transfer-title = 聊天備份
transfer-hint = 將含媒體的聊天匯出為一個二進位檔，或在另一台裝置匯入。
transfer-export = 匯出
transfer-export-all = 全部匯出
transfer-import = 匯入
transfer-scope-all = 所有聊天
transfer-scope-chat = 此聊天
transfer-password = 檔案密碼（選填）
transfer-password-hint = 留空則不設密碼儲存。
transfer-download = 下載檔案
transfer-import-title = 匯入聊天
transfer-file = 資料庫檔案
transfer-decode = 讀取檔案
transfer-pick-chats = 選擇要匯入的聊天
transfer-import-selected = 匯入所選
transfer-done = 已匯入聊天：{ $count }
transfer-no-file = 請先選擇檔案。
transfer-bad-password = 無法讀取檔案（密碼錯誤或檔案損毀）。
transfer-export-done = 檔案已可下載。

# --- serwery społeczności ---
server-new = 新伺服器
server-create = 建立伺服器
server-channels = 頻道
server-channels-count = 頻道數：{ $count }
server-new-channel = 新頻道
server-kind-text = 文字
server-kind-announce = 公告
server-empty = 尚無伺服器。建立第一個吧。
server-delete-confirm = 刪除伺服器「{ $name }」？其頻道將保留為一般聊天。
server-permissions-hint = 權限：擁有者建立頻道並刪除伺服器；「公告」頻道僅擁有者可發文，「文字」頻道所有成員皆可發言。
server-open = 開啟
server-owner-tag = 擁有者
server-no-channels = 尚無頻道。
server-channel-kind = 頻道類型
server-channel-readonly-hint = 此處僅擁有者可發文。
server-channel-text-hint = 所有成員皆可發言。

chat-delete-message = 刪除訊息
common-saved = 已儲存

me-material = 表面材質
me-material-hint = 卡片、氣泡和導覽列的外觀。
material-default = 預設
material-matte = 霧面
material-glass = 液態玻璃
language-default = 預設（{ $language }）
material-frosted = 霧面玻璃
material-noir = 黑色玻璃

thought-placeholder = 最近在忙什麼？
thought-send = 分享

qr-save = 儲存 QR 碼
qr-saved = 已儲存至 { $path }
contact-qr-load = 讀取 QR 碼
contact-qr-invalid = 此圖片中沒有 QR 碼。

a11y-enter-sends = Enter 傳送訊息
a11y-enter-sends-hint = 關閉時 Enter 換行（Shift+Enter 一律換行）。
a11y-high-contrast = 高對比
a11y-high-contrast-hint = 更鮮明的顏色與邊框。
a11y-large-targets = 更大的按鈕
a11y-large-targets-hint = 為行動不便者提供更大的觸控區域。
a11y-notifications = 通知
a11y-notifications-hint = 應用程式在背景時，收到訊息會顯示系統通知。
a11y-read-aloud = 朗讀訊息
a11y-read-aloud-hint = 新訊息由系統語音合成朗讀。
a11y-read-message = 朗讀
a11y-secure-screen = 封鎖截圖
a11y-secure-screen-hint = 在截圖與最近應用程式預覽中隱藏內容（FLAG_SECURE）。回到應用程式後生效。
chat-copy = 複製
chat-edit = 編輯
chat-edited = 已編輯
chat-record-stop = 停止錄音
chat-reply = 回覆
chat-voice = 語音訊息
me-accessibility = 無障礙
me-updates = 更新
notify-test = 傳送測試通知
search-contacts = 聯絡人
search-empty = 沒有結果。
search-messages = 訊息
search-placeholder = 搜尋聯絡人與訊息…
search-title = 搜尋
update-available = 版本 {$version} 可用。
update-check = 檢查更新
update-checking = 正在檢查更新…
update-current = 已安裝版本：{$version}
update-error = 無法檢查或下載更新。
update-latest = 已是最新版本。
update-ready = 已下載並驗證。安裝並重新啟動？
update-restart = 安裝並重新啟動
code-wrap = 自動換行
code-unwrap = 不換行

chat-files = 檔案
files-images = 照片
files-videos = 影片
files-audio = 音訊
files-documents = 文件
files-empty = 此對話尚無檔案。
files-download = 下載

invites-title = 通知
invites-empty = 沒有待處理的邀請。
invite-from = 來自 { $name } 的邀請
invite-accept = 接受
invite-decline = 拒絕

disappearing = 消失訊息
disappearing-hint = 此對話中的訊息會在所選時間後消失（雙方都設定時兩邊都會消失）。
disappearing-off = 關閉
disappearing-1h = 1 小時
disappearing-24h = 24 小時
disappearing-7d = 7 天

chat-play = 播放

feedback-title = 意見回饋
feedback-hint = 錯誤與建議直接送到我們的 GitHub。
feedback-open = 回報問題
feedback-type = 類型
feedback-type-bug = 錯誤
feedback-type-feature = 功能
feedback-type-other = 其他
feedback-subject = 主旨
feedback-body = 說明
feedback-diagnostics = 附加診斷資訊
feedback-diagnostics-hint = 版本、平台與語言會加入報告。
feedback-open-github = 在 GitHub 開啟

contact-block = 封鎖
contact-unblock = 解除封鎖

preview-title = 預覽
preview-them = 嗨！最近好嗎？
preview-me = 不錯 – 聊天會是這樣。
me-theme-hint = 主題會改變整個應用程式的顏色 – 上方預覽會即時更新。

app-lock = 應用程式鎖
app-lock-hint = 用 PIN 保護應用程式。資料庫加密是獨立的。
app-lock-on = 應用程式鎖已開啟。
app-lock-off = 關閉
app-lock-timeout = 鎖定時間
app-pin = PIN（4-8 位）
app-pin-confirm = 重複 PIN
app-pin-set = 設定 PIN
app-pin-remove = 移除鎖定
app-pin-too-short = PIN 必須是 4-8 位數字。
app-pin-mismatch = 兩次 PIN 不一致。
app-locked-title = 應用程式已鎖定
app-locked-sub = 輸入 PIN 繼續。
app-pin-wrong = PIN 錯誤。
app-unlock = 解鎖

presence-online = 線上
presence-just-now = 剛剛上線
presence-last-seen = { $time }前上線
chats-mark-read = 標為已讀
attach-media = 照片或影片
attach-file = 檔案
attach-location = 位置
app-unlock-biometric = 用指紋解鎖

media-unavailable = Attachment unavailable
poll-new = 新投票
poll-question = 問題
poll-option = 選項 { $n }
poll-add-option = 新增選項
poll-create = 建立投票
poll-votes = 票數：{ $n }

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
me-avatar-change = 更換頭像
me-avatar-remove = 移除頭像
compression-avatar = 個人照片
compression-avatar-enable = 壓縮頭像（WebP 無損）
compression-avatar-enable-hint = 個人照片會被縮小並儲存為無損 WebP。你可以為個人照片關閉此選項。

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
