locale-name = 中文（简体）
settings = 设置

profile = 个人资料
    .avatar = 头像
    .avatar-change = 更换头像
    .avatar-remove = 移除头像
    .status-online = 当前在线

chat-last-seen = { $minutes ->
    [0] 刚刚活跃
    [1] 一分钟前活跃
   *[other] { $minutes } 分钟前活跃
}

copy = 复制
copied = 已复制

account = 账户
appearance = 外观

# --- 导航 ---
nav-chats = 聊天
nav-contacts = 联系人
nav-discover = 发现
nav-communities = 社区
nav-me = 我的

# --- 通用 ---
common-cancel = 取消
common-save = 保存
common-back = 返回

# --- 首次启动 ---
onboarding-badge = 私密。无服务器。免费。
onboarding-title = 你的身份属于你
onboarding-sub = FearlessChat 是一个本地优先的通讯工具：数据留在本设备上，消息通过 Nym mixnet 传输。创建你的第一个身份即可开始。
onboarding-name = 我们该怎么称呼你？
onboarding-name-ph = 例如 Alex
onboarding-create = 创建身份
onboarding-note = 无需邮箱、手机号或密码。你可以拥有多个身份并随时切换。

# --- 聊天 ---
chats-title = 聊天
chats-empty-title = 一片安静…
chats-empty-body = 还没有任何对话。用对方的 Nym 地址添加联系人吧——你的地址在“联系人”里。
chats-add = 添加联系人
chats-you-prefix = 你：

# --- 会话 ---
chat-private = 通过 mixnet 的私密聊天
chat-preview-mode = 无 mixnet 的预览
chat-placeholder = 输入消息…
chat-send = 发送
chat-empty = 这是你们对话的开始。说点好听的话吧。
chat-delivery-pending = 发送中…
chat-delivery-sent = 已交给 mixnet
chat-delivery-failed = 发送失败
chat-delivery-local = 仅本地（预览）

# --- 联系人 ---
contacts-title = 联系人
contacts-your-address = 你的 Nym 地址
contacts-your-address-hint = 把这个地址或二维码分享给你想聊天的人。地址属于本设备，而不是云端账户。
contacts-address-loading = 连接 mixnet 后会显示地址。
contacts-copy-address = 复制地址
contacts-list-title = 你的联系人
contacts-empty = 此身份下还没有联系人。通过 Nym 地址添加，或让对方扫描你的二维码。
contacts-add = 添加联系人
contacts-delete = 删除联系人
contacts-note = 备注

contact-add-title = 新联系人
contact-name = 姓名或昵称
contact-name-ph = 例如 Ola
contact-address = Nym 地址或邀请
contact-address-ph = souls://chat/… 或直接地址
contact-address-hint = 可以整段粘贴邀请——应用会自动提取地址。
contact-note-ph = 备注（可选）
contact-err-invalid = 这看起来不是有效的 Nym 地址。
contact-err-duplicate = 此身份下已经有这个联系人。

# --- 发现 / Iskra ---
discover-title = 发现
discover-badge = 约会模块・预览
discover-demo-title = 没有中心服务器的约会
discover-demo-body = 下面是带有演示资料的可用卡组预览。完整版中约会是身份之上的可选层，匹配和聊天通过 mixnet 进行。
discover-like = 喜欢
discover-pass = 跳过
discover-liked-note = 已保存喜欢（演示）。匹配和聊天将在模块上线后提供。
discover-end-title = 暂时就这些
discover-end-body = 这只是卡组预览。真正的模块里，资料来自主动分享名片的人。
discover-again = 重新开始
discover-progress = 第 { $current } 个资料，共 { $total } 个

# --- 社区 ---
communities-title = 社区
communities-status = 设计中
communities-lead = FearlessChat 的公共部分基于开放协议——无需你维护服务器。
communities-nostr-title = 可携带的个人资料（Nostr）
communities-nostr-body = 你的身份是一对密钥。资料、关注和帖子都可以带到任何支持 Nostr 的应用中——从这里出发，无需许可。
communities-groups-title = 群组和频道
communities-groups-body = 由成员本地管理的社区，私聊端到端加密。没有全球审查者，也没有单点故障。
communities-media-title = 媒体
communities-media-body = 图片和文件无法通过 mixnet。它们将在设备上加密并存储在其他地方——mixnet 只传递指针和密钥。
communities-note = 具体范围和顺序见 docs/ARCHITECTURE.md。

# --- 钱包 ---
wallet-title = 钱包
wallet-status = 设计中
wallet-lead = 点对点支付，无中间人——计划为非托管的 Lightning（Nostr Wallet Connect / LNURL）。应用从不保管你的资金。
wallet-lightning-title = 支付与打赏
wallet-lightning-body = 通过你自己的 Lightning 钱包付款和收款。FearlessChat 内没有余额，也不锁定资金。
wallet-legal-title = 在正式启用之前
wallet-legal-body = 支付中介涉及监管义务（KYC/AML）、税务和应用商店规则。先做法律决定，再写代码——不展示虚假余额。
wallet-note = 细节和待定决策：docs/ARCHITECTURE.md 的“支付”一节。
wallet-row = 钱包
wallet-row-sub = 点对点支付——即将推出

# --- 我的 / 资料 ---
me-title = 我的
me-identity = 你的身份
me-identities = 身份
me-add-identity = 添加身份
me-edit = 编辑资料
me-name = 姓名或昵称
me-bio = 关于我
me-bio-ph = 简单介绍一下自己（可选）
me-save = 保存资料
me-saved = 已保存
me-verified = 已验证
me-not-verified = 未验证
me-verification-title = 身份验证
me-verification-status = 准备中
me-verification-body = “已验证”徽章只有在可信签发方（如 mObywatel / eIDAS）核验证件后才会出现，并带有加密签名。仅凭资料字段什么都证明不了，所以我们暂不显示。
me-network = 连接
me-address-none = Nym 地址尚未就绪。
me-local-title = 你的数据留在这里
me-local-body = 身份、联系人和聊天记录只保存在本设备上。没有 FearlessChat 服务器、没有云端账户，也没有你控制之外的副本。
me-about = FearlessChat 0.2.0 • Rust + Dioxus + Nym mixnet

# --- 添加身份 ---
identity-add-title = 新身份
identity-name-ph = 例如 Alex — 私人
identity-create = 创建身份

qr-error = 无法生成二维码。

# --- 网络状态 ---
net-starting = 启动中…
net-connecting = 连接中…
net-ready = 已连接
net-error = 已断开
net-preview = 预览

# --- 日期 ---
day-today = 今天
day-yesterday = 昨天

# --- 弹窗 / 聊天 ---
modal-close = 关闭
chat-not-found = 找不到会话
contacts-delete-confirm = 删除联系人“{ $name }”及其聊天记录？此操作无法撤销。

# --- E2EE / MLS ---
e2ee-ready = 端到端加密（MLS）
e2ee-waiting = 等待对方连接——消息会排队等待。
e2ee-retry = 重试

# --- 服务中心 / 发现 ---
discover-hub-lead = 启用你想随手使用的服务。底部栏会随之变化。
service-dating = 约会
service-dating-desc = 资料卡组、喜欢和匹配。身份之上的可选层。
service-social = 社区
service-social-desc = 基于开放协议的公开资料、帖子和群组（Nostr / MLS）。
service-auctions = 拍卖
service-inpost = InPost
service-auctions-desc = 无中间人买卖。模块准备中。
service-inpost-desc = 包裹与快递柜。计划中的外部服务。
service-ready = 可用
service-soon = 即将推出
service-open = 打开
service-enable = 启用
service-back = 返回服务
service-planned-title = 准备中
service-planned-body = 此模块还没有可用的功能。我们不展示假界面，而是把计划写在 docs/ARCHITECTURE.md。
service-about-title = 关于模块
service-about-body = 工作范围和顺序：仓库中的 docs/ARCHITECTURE.md。

svc-dating-deck = 卡组
svc-dating-liked = 喜欢
svc-about = 信息
svc-social-feed = 频道
svc-auctions-screen = 拍卖
svc-inpost-screen = 包裹
discover-liked-empty = 你还没有喜欢任何资料。

# --- 我的 / 设置 ---
me-settings-sub = 身份、主题、语言与隐私。
me-identities-hint = 点击身份进行编辑。长按可切换身份。
me-theme = 主题
me-language = 语言
me-language-hint = 缺少的翻译会用英文补全。
identity-edit-title = 编辑身份

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- 聊天：扩展 ---
chat-self-sub = 仅保存在本设备的笔记
chat-self-banner = 这是与自己的对话——任何内容都不会离开本设备。
chat-emoji = 表情
chat-attach = 附加文件
chat-file-too-big = 文件太大（通过 mixnet 限制 32 KB）。
chat-file-open = 打开

service-disable = 停用

chat-wallpaper = 聊天背景
wall-default = 默认
wall-aurora = 极光
wall-dusk = 黄昏
wall-mint = 薄荷
wall-rose = 玫瑰
wall-amber = 琥珀

me-stats = 本设备上的对话
me-stats-hint = 大小包括消息内容和本地数据库中保存的附件。
me-stats-line = { $count } 条消息 • { $size }

# --- uzupełnienie tłumaczeń ---
settings-account = 账户
settings-appearance = 外观
settings-language = 语言
settings-privacy = 隐私与安全
settings-accessibility = 无障碍
settings-data = 数据
me-accent = 强调色
me-accent-hint = 重新着色所有主题中的按钮、徽章和渐变。
me-accent-default = 主题默认
me-reset = 重置
chats-filter-all = 全部
chats-filter-unread = 未读
chats-filter-people = 人
chats-filter-empty = 没有符合筛选条件的内容。
chats-section-notes = 笔记
chats-section-people = 人
chats-self-tag = 你
wall-custom = 自定义颜色
discover-block = 屏蔽
discover-swipe-hint = 向左或向右拖动卡片。
people-meet-title = 结识他人
people-meet-body = 随机聊天（类似 Omegle）需要一个相遇点，让两个在线的人找到彼此。方案：在开放中继上的大厅 + 通过 mixnet 进行信令，音视频直接 P2P（WebRTC）。
people-block-title = 屏蔽
people-block-body = 被屏蔽的人不会再出现在卡组或聊天中。屏蔽按身份生效，将来会支持已验证的 ID。
people-block-tag = 屏蔽 • 身份
people-note = 完整方案：docs/ARCHITECTURE.md。
settings-all = 全部
settings-all-hint = 所有设置集中在一处。点击上方的标签可缩小范围。
me-surname = 姓氏
me-identity-delete = 删除身份
me-identity-delete-confirm = 删除身份“{ $name }”？它的联系人、密钥和全部消息记录都会被移除，且无法撤销。
me-sensitive = 敏感数据
me-sensitive-local = 仅本地
me-sensitive-hint = 只保存在本设备的数据库中（绝不会发送到网络）。请勿输入 CVV 或 PIN。
me-sensitive-empty = 尚未保存任何内容。
me-sensitive-label = 标签（例如身份证）
me-sensitive-value = 值
me-sensitive-add = 保存到本地
me-controls = 控件
privacy-block-gifs = 屏蔽陌生人发来的 GIF
privacy-block-gifs-hint = 来自联系人以外的人发来的 GIF 会显示为普通链接（防范基于媒体的攻击）。
privacy-reduce-motion = 减少动态效果
privacy-reduce-motion-hint = 关闭动画和过渡效果——在性能较弱的设备上更省电。
privacy-compact = 紧凑布局
privacy-compact-hint = 间距更小，一屏显示更多内容。
me-security = 安全
me-security-e2ee = 消息加密
me-security-mls = 密钥保留在你的设备上
me-security-ciphersuite = 加密套件
me-security-transport = 传输
me-security-groups = 已就绪的加密聊天
me-security-local = 本地数据库
me-security-local-value = 设备上的二进制文件，静态存储时未加密
me-security-note = 状态根据当前数据计算得出。端到端加密保护传输中的内容；下一步是用密码加密数据库文件。
story-yours = 你的动态
story-new-title = 新动态
story-body = 内容
story-body-ph = 想展示点什么？
story-ttl = 可见时长
story-ttl-15m = 15 分钟
story-ttl-1h = 1 小时
story-ttl-6h = 6 小时
story-ttl-24h = 24 小时
story-ttl-48h = 48 小时
story-ttl-7d = 7 天
story-publish = 发布
story-expired = 已过期
story-expires-in = { $time } 后过期
common-delete = 删除
common-close = 关闭
chats-section-groups = 群组（MLS）
chats-groups-hint = 每个已建立 MLS 的聊天都是一个加密群组。多人群组：计划中。
chat-wall-too-big = 壁纸文件太大（上限 2 MB）。
chat-media-expand = 放大
wall-media = 从文件选择壁纸
wall-pick-image = 图片
wall-pick-video = 视频
wall-clear = 移除壁纸
call-audio = 语音通话
call-video = 视频通话
call-preview-ok = 摄像头和麦克风工作正常。
call-preview-err = 无法启动摄像头/麦克风：{ $error }
call-preview-wait = 正在启动预览…
call-note = 这是本地预览。与对方的 P2P 通话需要 WebRTC 信令，正在准备中。
wallet-add-card = 添加卡片
wallet-card-default = 我的卡片
wallet-cards-empty = 还没有保存的卡片。
wallet-card-label = 标签
wallet-card-number = 卡号
wallet-card-expiry = 有效期至（月/年）
wallet-card-save = 保存卡片
service-blog = 博客
service-blog-desc = 关于隐私、功能以及应用未来方向的文章。
service-news = 新闻
service-news-desc = 来自项目、网络和安全的简短更新。
svc-blog-posts = 文章
svc-news-feed = 新闻
service-demo-note = 演示内容——用于展示布局。真正的内容源将随网络一起上线。
blog-read-more = 阅读更多
chats-filter-groups = 群组
chats-section-channels = 频道
groups-new = 新建群组
groups-create = 创建群组
groups-name = 名称
groups-members = 成员
groups-no-contacts = 请先添加联系人——群组需要有成员。
channels-new = 新建频道
channels-create = 创建频道
channels-subscribers = 订阅者
channel-readonly = 只有创建者可以发布
channel-readonly-note = 你订阅了此频道——可以阅读，不能发布。
chat-channel-sub = 频道 · 只读
chat-channel-owner-sub = 频道 · 由你发布
chat-group-sub = 群组 · { $count } 名成员
e2ee-group = 为每位成员单独加密（MLS）
svc-dating-people = 人
me-font-size = 字号
me-font-size-hint = 缩放整个界面——在小屏幕上很实用。

chats-group-tag = 群组
chats-channel-tag = 频道

# --- hasło bazy ---
lock-title = 数据库已锁定
lock-sub = 输入密码以解锁聊天。
lock-password = 密码
lock-unlock = 解锁
lock-wrong = 密码错误，请重试。
db-security = 数据库保护
db-security-hint = 整个数据库（身份、密钥、聊天）都使用由密码派生的密钥以 ChaCha20-Poly1305 加密。没有密码就无法读取数据。
db-status-encrypted = 已加密
db-status-plain = 无密码
db-password = 新密码（至少 8 个字符）
db-password-confirm = 重复密码
db-set = 设置密码
db-change = 更改密码
db-remove = 移除密码
db-lock-now = 立即锁定
db-saved = 密码已设置。重启后会要求输入。
db-removed = 密码已移除 – 数据库将以未加密方式保存。
db-mismatch = 两次密码不一致。
db-too-short = 密码至少需要 8 个字符。
db-failed = 无法保存密码。
db-warn = 注意：忘记密码意味着数据丢失 – 没有密钥备份。

# --- podgląd mediów i plików ---
common-collapse = 收起
chat-text-expand = 展开全文
wall-pick-file = 选择文件
chat-zoom-in = 放大
chat-zoom-out = 缩小
chat-zoom-reset = 重置缩放
chat-media-save = 保存
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = 添加成员
groups-add = 添加

# --- eksport/import i czcionka ---
chats-filter-channels = 频道
me-font-smaller = 更小字体
me-font-bigger = 更大字体
transfer-title = 聊天备份
transfer-hint = 将带媒体的聊天导出为一个二进制文件，或在另一台设备上导入。
transfer-export = 导出
transfer-export-all = 全部导出
transfer-import = 导入
transfer-scope-all = 所有聊天
transfer-scope-chat = 此聊天
transfer-password = 文件密码（可选）
transfer-password-hint = 留空则不带密码保存。
transfer-download = 下载文件
transfer-import-title = 导入聊天
transfer-file = 数据库文件
transfer-decode = 读取文件
transfer-pick-chats = 选择要导入的聊天
transfer-import-selected = 导入所选
transfer-done = 已导入聊天：{ $count }
transfer-no-file = 请先选择文件。
transfer-bad-password = 无法读取文件（密码错误或文件损坏）。
transfer-export-done = 文件已可下载。

# --- serwery społeczności ---
server-new = 新服务器
server-create = 创建服务器
server-channels = 频道
server-channels-count = 频道数：{ $count }
server-new-channel = 新频道
server-kind-text = 文本
server-kind-announce = 公告
server-empty = 还没有服务器。创建第一个吧。
server-delete-confirm = 删除服务器“{ $name }”？其频道将保留为普通聊天。
server-permissions-hint = 权限：所有者创建频道并删除服务器；“公告”频道只有所有者可发布，“文本”频道所有成员均可发言。
server-open = 打开
server-owner-tag = 所有者
server-no-channels = 还没有频道。
server-channel-kind = 频道类型
server-channel-readonly-hint = 此处只有所有者可发布。
server-channel-text-hint = 所有成员均可发言。

chat-delete-message = 删除消息
common-saved = 已保存

me-material = 表面材质
me-material-hint = 卡片、气泡和导航栏的外观。
material-default = 默认
material-matte = 磨砂
material-glass = 液态玻璃
language-default = 默认（{ $language }）
material-frosted = 磨砂玻璃
material-noir = 黑色玻璃

thought-placeholder = 最近在忙什么？
thought-send = 分享

qr-save = 保存二维码
qr-saved = 已保存到 { $path }
contact-qr-load = 读取二维码
contact-qr-invalid = 此图片中没有二维码。

a11y-enter-sends = Enter 发送消息
a11y-enter-sends-hint = 关闭时 Enter 换行（Shift+Enter 始终换行）。
a11y-high-contrast = 高对比度
a11y-high-contrast-hint = 更鲜明的颜色和边框。
a11y-large-targets = 更大的按钮
a11y-large-targets-hint = 为行动不便者提供更大的触控区域。
a11y-notifications = 通知
a11y-notifications-hint = 应用在后台时，收到消息会显示系统通知。
a11y-read-aloud = 朗读消息
a11y-read-aloud-hint = 新消息由系统语音合成朗读。
a11y-read-message = 朗读
a11y-secure-screen = 禁止截屏
a11y-secure-screen-hint = 在截图和最近应用预览中隐藏内容（FLAG_SECURE）。返回应用后生效。
chat-copy = 复制
chat-edit = 编辑
chat-edited = 已编辑
chat-record-stop = 停止录音
chat-reply = 回复
chat-voice = 语音消息
me-accessibility = 无障碍
me-updates = 更新
notify-test = 发送测试通知
search-contacts = 联系人
search-empty = 无结果。
search-messages = 消息
search-placeholder = 搜索联系人和消息…
search-title = 搜索
update-available = 版本 {$version} 可用。
update-check = 检查更新
update-checking = 正在检查更新…
update-current = 已安装版本：{$version}
update-error = 无法检查或下载更新。
update-latest = 已是最新版本。
update-ready = 已下载并验证。安装并重启？
update-restart = 安装并重启
code-wrap = 自动换行
code-unwrap = 不换行

chat-files = 文件
files-images = 照片
files-videos = 视频
files-audio = 音频
files-documents = 文档
files-empty = 此对话还没有文件。
files-download = 下载

invites-title = 通知
invites-empty = 没有待处理的邀请。
invite-from = 来自 { $name } 的邀请
invite-accept = 接受
invite-decline = 拒绝

disappearing = 阅后即焚
disappearing-hint = 此对话中的消息会在所选时间后消失（双方都设置时两边都会消失）。
disappearing-off = 关闭
disappearing-1h = 1 小时
disappearing-24h = 24 小时
disappearing-7d = 7 天

chat-play = 播放

feedback-title = 反馈
feedback-hint = 错误和建议直接提交到我们的 GitHub。
feedback-open = 报告问题
feedback-type = 类型
feedback-type-bug = 错误
feedback-type-feature = 功能
feedback-type-other = 其他
feedback-subject = 主题
feedback-body = 描述
feedback-diagnostics = 附加诊断信息
feedback-diagnostics-hint = 版本、平台和语言会添加到报告中。
feedback-open-github = 在 GitHub 打开

contact-block = 屏蔽
contact-unblock = 取消屏蔽

preview-title = 预览
preview-them = 嗨！最近怎么样？
preview-me = 不错 – 聊天会是这样。
me-theme-hint = 主题会改变整个应用的颜色 – 上方预览会实时更新。

app-lock = 应用锁
app-lock-hint = 用 PIN 保护应用。数据库加密是独立的。
app-lock-on = 应用锁已开启。
app-lock-off = 关闭
app-lock-timeout = 锁定时长
app-pin = PIN（4-8 位）
app-pin-confirm = 重复 PIN
app-pin-set = 设置 PIN
app-pin-remove = 移除锁定
app-pin-too-short = PIN 必须为 4-8 位数字。
app-pin-mismatch = 两次 PIN 不一致。
app-locked-title = 应用已锁定
app-locked-sub = 输入 PIN 继续。
app-pin-wrong = PIN 错误。
app-unlock = 解锁

presence-online = 在线
presence-just-now = 刚刚在线
presence-last-seen = { $time }前在线
chats-mark-read = 标为已读
attach-media = 照片或视频
attach-file = 文件
attach-location = 位置
app-unlock-biometric = 用指纹解锁

media-unavailable = Attachment unavailable
poll-new = 新投票
poll-question = 问题
poll-option = 选项 { $n }
poll-add-option = 添加选项
poll-create = 创建投票
poll-votes = 票数：{ $n }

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
me-avatar-change = 更换头像
me-avatar-remove = 移除头像
compression-avatar = 头像照片
compression-avatar-enable = 压缩头像（WebP 无损）
compression-avatar-enable-hint = 头像照片会被缩小并保存为无损 WebP。你可以为头像照片关闭此选项。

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
