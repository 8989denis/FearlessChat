locale-name = 日本語
settings = 設定

profile = プロフィール
    .avatar = プロフィール画像
    .avatar-change = 画像を変更
    .avatar-remove = 画像を削除
    .status-online = オンライン

chat-last-seen = { $minutes ->
    [0] たった今オンライン
    [1] 1分前にオンライン
   *[other] { $minutes }分前にオンライン
}

copy = コピー
copied = コピーしました

account = アカウント
appearance = 外観

# --- ナビゲーション ---
nav-chats = チャット
nav-contacts = 連絡先
nav-discover = 発見
nav-communities = コミュニティ
nav-me = 自分

# --- 共通 ---
common-cancel = キャンセル
common-save = 保存
common-back = 戻る

# --- 初回起動 ---
onboarding-badge = プライベート。サーバー不要。無料。
onboarding-title = あなたのアイデンティティはあなたのもの
onboarding-sub = FearlessChat はローカル優先のメッセンジャーです。データはこの端末に残り、メッセージは Nym mixnet を通ります。最初のアイデンティティを作成してください。
onboarding-name = 何と呼べばいいですか？
onboarding-name-ph = 例: Alex
onboarding-create = アイデンティティを作成
onboarding-note = メール、電話番号、パスワードは不要です。複数のアイデンティティを持って切り替えられます。

# --- チャット ---
chats-title = チャット
chats-empty-title = 静かです…
chats-empty-body = まだ会話がありません。連絡先の Nym アドレスを追加してください。自分のアドレスは「連絡先」にあります。
chats-add = 連絡先を追加
chats-you-prefix = あなた:

# --- 会話 ---
chat-private = mixnet 経由のプライベートチャット
chat-preview-mode = mixnet なしのプレビュー
chat-placeholder = メッセージを入力…
chat-send = 送信
chat-empty = 会話の始まりです。何か素敵なことを書いてみましょう。
chat-delivery-pending = 送信中…
chat-delivery-sent = mixnet に渡しました
chat-delivery-failed = 送信失敗
chat-delivery-local = ローカルのみ（プレビュー）

# --- 連絡先 ---
contacts-title = 連絡先
contacts-your-address = あなたの Nym アドレス
contacts-your-address-hint = このアドレスまたは QR コードを、話したい相手に共有してください。アドレスはこの端末のもので、クラウドアカウントのものではありません。
contacts-address-loading = mixnet に接続するとアドレスが表示されます。
contacts-copy-address = アドレスをコピー
contacts-list-title = 連絡先
contacts-empty = このアイデンティティには連絡先がありません。Nym アドレスで追加するか、QR コードをスキャンしてもらってください。
contacts-add = 連絡先を追加
contacts-delete = 連絡先を削除
contacts-note = メモ

contact-add-title = 新しい連絡先
contact-name = 名前
contact-name-ph = 例: Ola
contact-address = Nym アドレスまたは招待
contact-address-ph = souls://chat/… またはアドレスのみ
contact-address-hint = 招待をそのまま貼り付けられます — アプリがアドレスを抽出します。
contact-note-ph = メモ（任意）
contact-err-invalid = 有効な Nym アドレスに見えません。
contact-err-duplicate = この連絡先はすでにこのアイデンティティにあります。

# --- 発見 / Iskra ---
discover-title = 発見
discover-badge = 出会いモジュール・プレビュー
discover-demo-title = 中央サーバーなしの出会い
discover-demo-body = 下はデモプロフィール付きの動作するデッキのプレビューです。完全版では出会いプロフィールはアイデンティティの上に載る任意のレイヤーで、マッチとチャットは mixnet を通ります。
discover-like = いいね
discover-pass = スキップ
discover-liked-note = いいねを保存しました（デモ）。マッチとチャットはモジュール公開後に。
discover-end-title = 今はここまで
discover-end-body = デッキのプレビューでした。実際のモジュールでは、プロフィールは自分のカードを意識的に共有した人から来ます。
discover-again = もう一度
discover-progress = プロフィール { $current } / { $total }

# --- コミュニティ ---
communities-title = コミュニティ
communities-status = 設計中
communities-lead = FearlessChat の公開部分はオープンなプロトコルで — 維持すべきサーバーはありません。
communities-nostr-title = 持ち運べるプロフィール（Nostr）
communities-nostr-body = あなたのアイデンティティは鍵ペアです。プロフィール、フォロワー、投稿は Nostr 対応のどのアプリにも持ち出せます — ここからでも、許可なく。
communities-groups-title = グループとチャンネル
communities-groups-body = メンバーがローカルでモデレーションするコミュニティ。プライベートな会話はエンドツーエンド暗号化。グローバルな検閲者も単一障害点もありません。
communities-media-title = メディア
communities-media-body = 写真やファイルは mixnet には収まりません。端末で暗号化して別の場所に保存し、mixnet にはポインタと鍵だけが通ります。
communities-note = 範囲と作業順は docs/ARCHITECTURE.md。

# --- ウォレット ---
wallet-title = ウォレット
wallet-status = 設計中
wallet-lead = 仲介者なしの P2P 決済 — 非カストディアル Lightning（Nostr Wallet Connect / LNURL）を予定。アプリは資金を預かりません。
wallet-lightning-title = 支払いとチップ
wallet-lightning-body = 自分の Lightning ウォレットで支払い・受け取り。FearlessChat 内に残高はなく、資金をロックしません。
wallet-legal-title = 本格稼働の前に
wallet-legal-body = 決済の仲介には規制上の義務（KYC/AML）、税金、アプリストアの規則が伴います。まず法務判断、次にコード — 偽の残高はありません。
wallet-note = 詳細と未決定事項: docs/ARCHITECTURE.md の「支払い」。
wallet-row = ウォレット
wallet-row-sub = P2P 決済 — 近日

# --- 自分 / プロフィール ---
me-title = 自分
me-identity = あなたのアイデンティティ
me-identities = アイデンティティ
me-add-identity = アイデンティティを追加
me-edit = プロフィールを編集
me-name = 名前
me-bio = 自己紹介
me-bio-ph = 一言どうぞ（任意）
me-save = プロフィールを保存
me-saved = 保存しました
me-verified = 認証済み
me-not-verified = 未認証
me-verification-title = アイデンティティ認証
me-verification-status = 準備中
me-verification-body = 「verified」バッジは、信頼できる発行者（例: mObywatel / eIDAS）が身分証明書を確認した後にのみ表示され、暗号学的に署名されます。プロフィール欄だけでは何も証明できないため、今は表示しません。
me-network = 接続
me-address-none = Nym アドレスはまだ準備できていません。
me-local-title = データはここに残ります
me-local-body = アイデンティティ、連絡先、会話履歴はこの端末にのみ保存されます。FearlessChat サーバーもクラウドアカウントも、あなたの管理外のコピーもありません。
me-about = FearlessChat 0.2.0 • Rust + Dioxus + Nym mixnet

# --- アイデンティティ追加 ---
identity-add-title = 新しいアイデンティティ
identity-name-ph = 例: Alex — プライベート
identity-create = アイデンティティを作成

qr-error = QR コードを生成できませんでした。

# --- ネットワーク状態 ---
net-starting = 起動中…
net-connecting = 接続中…
net-ready = 接続済み
net-error = 切断
net-preview = プレビュー

# --- 日付 ---
day-today = 今日
day-yesterday = 昨日

# --- モーダル / チャット ---
modal-close = 閉じる
chat-not-found = 会話が見つかりません
contacts-delete-confirm = 連絡先「{ $name }」と会話履歴を削除しますか？元に戻せません。

# --- E2EE / MLS ---
e2ee-ready = エンドツーエンド暗号化（MLS）
e2ee-waiting = 相手を待っています — メッセージは保留されます。
e2ee-retry = 再試行

# --- サービスハブ / 発見 ---
discover-hub-lead = 手元に置きたいサービスを有効にしてください。下部バーもそれに合わせて変わります。
service-dating = 出会い
service-dating-desc = プロフィールデッキ、いいね、マッチ。アイデンティティの上に載る任意のレイヤー。
service-social = コミュニティ
service-social-desc = オープンなプロトコル上の公開プロフィール、投稿、グループ（Nostr / MLS）。
service-auctions = オークション
service-inpost = InPost
service-auctions-desc = 仲介者なしの売買。モジュール準備中。
service-inpost-desc = 荷物とロッカー。外部サービスを予定。
service-ready = 利用可能
service-soon = 近日
service-open = 開く
service-enable = 有効にする
service-back = サービス一覧へ
service-planned-title = 準備中
service-planned-body = このモジュールにはまだ機能がありません。偽の画面ではなく計画を docs/ARCHITECTURE.md に示します。
service-about-title = モジュールについて
service-about-body = 範囲と作業順: リポジトリの docs/ARCHITECTURE.md。

svc-dating-deck = デッキ
svc-dating-liked = いいね
svc-about = 情報
svc-social-feed = チャンネル
svc-auctions-screen = オークション
svc-inpost-screen = 荷物
discover-liked-empty = まだ何もいいねしていません。

# --- 自分 / 設定 ---
me-settings-sub = アイデンティティ、テーマ、言語、プライバシー。
me-identities-hint = アイデンティティをタップで編集。長押しで切り替え。
me-theme = テーマ
me-language = 言語
me-language-hint = 未翻訳の部分は英語で補われます。
identity-edit-title = アイデンティティを編集

theme-deep-dark = Deep Dark
theme-midnight = Midnight
theme-ocean = Ocean
theme-forest = Forest
theme-sunset = Sunset
theme-light = Light

# --- チャット: 拡張 ---
chat-self-sub = この端末だけのメモ
chat-self-banner = 自分との会話です — 何も端末の外に出ません。
chat-emoji = 絵文字
chat-attach = ファイルを添付
chat-file-too-big = ファイルが大きすぎます（mixnet 経由は 32 KB まで）。
chat-file-open = 開く

service-disable = 無効にする

chat-wallpaper = チャット背景
wall-default = デフォルト
wall-aurora = オーロラ
wall-dusk = 夕暮れ
wall-mint = ミント
wall-rose = ローズ
wall-amber = アンバー

me-stats = この端末の会話
me-stats-hint = サイズはローカルデータベースに保存されたメッセージ本文と添付ファイルを含みます。
me-stats-line = { $count } 件のメッセージ • { $size }

# --- uzupełnienie tłumaczeń ---
settings-account = アカウント
settings-appearance = 外観
settings-language = 言語
settings-privacy = プライバシーとセキュリティ
settings-accessibility = アクセシビリティ
settings-data = データ
me-accent = アクセントカラー
me-accent-hint = すべてのテーマでボタン、バッジ、グラデーションの色を変えます。
me-accent-default = テーマの既定色
me-reset = リセット
chats-filter-all = すべて
chats-filter-unread = 未読
chats-filter-people = ユーザー
chats-filter-empty = フィルターに一致するものはありません。
chats-section-notes = メモ
chats-section-people = ユーザー
chats-self-tag = あなた
wall-custom = カスタムカラー
discover-block = ブロック
discover-swipe-hint = カードを左右にドラッグしてください。
people-meet-title = 人と出会う
people-meet-body = ランダムチャット（Omegle のような）には、オンラインの二人が出会える待ち合わせ場所が必要です。計画: オープンリレー上のロビー + mixnet 経由のシグナリング、音声/映像は直接 P2P（WebRTC）。
people-block-title = ブロック
people-block-body = ブロックした相手はデッキにもチャットにも戻ってきません。ブロックはアイデンティティ単位で機能し、将来的には認証済み ID 単位になります。
people-block-tag = ブロック • アイデンティティ
people-note = 全体の計画: docs/ARCHITECTURE.md。
settings-all = すべて
settings-all-hint = すべての設定を一か所に。上のタブで絞り込めます。
me-surname = 姓
me-identity-delete = アイデンティティを削除
me-identity-delete-confirm = アイデンティティ「{ $name }」を削除しますか？連絡先、鍵、会話履歴のすべてが削除されます。元に戻せません。
me-sensitive = 機密データ
me-sensitive-local = ローカルのみ
me-sensitive-hint = この端末のデータベースにのみ保存されます（ネットワークには送られません）。CVV や PIN は入力しないでください。
me-sensitive-empty = まだ保存されていません。
me-sensitive-label = ラベル（例: 身分証明書）
me-sensitive-value = 値
me-sensitive-add = ローカルに保存
me-controls = 操作
privacy-block-gifs = 知らない人からの GIF をブロック
privacy-block-gifs-hint = 連絡先以外からの GIF は単なるリンクとして表示されます（メディアを使った攻撃への対策）。
privacy-reduce-motion = 動きを減らす
privacy-reduce-motion-hint = アニメーションと遷移を無効にします — 非力な端末では電池を節約できます。
privacy-compact = コンパクト表示
privacy-compact-hint = 間隔を詰めて、画面により多く表示します。
me-security = セキュリティ
me-security-e2ee = メッセージ暗号化
me-security-mls = 鍵はあなたの端末に残ります
me-security-ciphersuite = 暗号スイート
me-security-transport = 通信経路
me-security-groups = 暗号化チャットの準備完了
me-security-local = ローカルデータベース
me-security-local-value = 端末上のバイナリファイル、保存時は暗号化されていません
me-security-note = 状態は現在のデータから算出されます。エンドツーエンド暗号化は転送中の内容を保護します。データベースファイルをパスワードで暗号化するのが次のステップです。
story-yours = あなたのストーリー
story-new-title = 新しいストーリー
story-body = 内容
story-body-ph = しばらく何を見せますか？
story-ttl = 表示期間
story-ttl-15m = 15 分
story-ttl-1h = 1 時間
story-ttl-6h = 6 時間
story-ttl-24h = 24 時間
story-ttl-48h = 48 時間
story-ttl-7d = 7 日
story-publish = 公開
story-expired = 期限切れ
story-expires-in = { $time } で期限切れ
common-delete = 削除
common-close = 閉じる
chats-section-groups = グループ
chats-groups-hint = MLS が確立したチャットはすべて暗号グループです。複数人グループ: 予定。
chat-wall-too-big = 背景ファイルが大きすぎます（2 MB まで）。
chat-media-expand = 拡大
wall-media = ファイルから背景
wall-pick-image = 画像
wall-pick-video = 動画
wall-clear = 背景を削除
call-audio = 音声通話
call-video = ビデオ通話
call-preview-ok = カメラとマイクは正常に動作しています。
call-preview-err = カメラ/マイクを開始できませんでした: { $error }
call-preview-wait = プレビューを開始中...
call-note = これはローカルプレビューです。相手との P2P 通話には WebRTC シグナリングが必要で、準備中です。
wallet-add-card = カードを追加
wallet-card-default = マイカード
wallet-cards-empty = 保存されたカードはまだありません。
wallet-card-label = ラベル
wallet-card-number = カード番号
wallet-card-expiry = 有効期限（MM/YY）
wallet-card-save = カードを保存
service-blog = ブログ
service-blog-desc = プライバシー、機能、アプリの今後についての投稿。
service-news = ニュース
service-news-desc = プロジェクト、ネットワーク、セキュリティの短い更新情報。
svc-blog-posts = 投稿
svc-news-feed = ニュース
service-demo-note = デモ内容です — レイアウトの確認用。実際のコンテンツ配信はネットワークとともに提供されます。
blog-read-more = 続きを読む
chats-filter-groups = グループ
chats-section-channels = チャンネル
groups-new = 新しいグループ
groups-create = グループを作成
groups-name = 名前
groups-members = メンバー
groups-no-contacts = 先に連絡先を追加してください - グループにはメンバーが必要です。
channels-new = 新しいチャンネル
channels-create = チャンネルを作成
channels-subscribers = 登録者
channel-readonly = 投稿できるのはオーナーだけです
channel-readonly-note = このチャンネルを購読しています - 読むことはできますが、投稿はできません。
chat-channel-sub = チャンネル · 読み取り専用
chat-channel-owner-sub = チャンネル · あなたが配信
chat-group-sub = グループ · { $count } 人
e2ee-group = メンバーごとに個別に暗号化（MLS）
svc-dating-people = ユーザー
me-font-size = 文字サイズ
me-font-size-hint = インターフェース全体を拡大縮小します - 小さい画面で便利です。

chats-group-tag = グループ
chats-channel-tag = チャンネル

# --- hasło bazy ---
lock-title = データベースはロックされています
lock-sub = パスワードを入力してチャットを解除してください。
lock-password = パスワード
lock-unlock = 解除
lock-wrong = パスワードが違います。もう一度お試しください。
db-security = データベースの保護
db-security-hint = データベース全体（ID・鍵・チャット）を、パスワードから導出した鍵で ChaCha20-Poly1305 暗号化します。パスワードなしでは読めません。
db-status-encrypted = 暗号化済み
db-status-plain = パスワードなし
db-password = 新しいパスワード（8文字以上）
db-password-confirm = パスワードを再入力
db-set = パスワードを設定
db-change = パスワードを変更
db-remove = パスワードを削除
db-lock-now = 今すぐロック
db-saved = パスワードを設定しました。再起動後に要求されます。
db-removed = パスワードを削除しました — データベースは暗号化されずに保存されます。
db-mismatch = パスワードが一致しません。
db-too-short = パスワードは8文字以上にしてください。
db-failed = パスワードを保存できませんでした。
db-warn = 注意: パスワードを忘れるとデータは失われます（鍵のバックアップはありません）。

# --- podgląd mediów i plików ---
common-collapse = 折りたたむ
chat-text-expand = 全文を表示
wall-pick-file = ファイルを選択
chat-zoom-in = 拡大
chat-zoom-out = 縮小
chat-zoom-reset = ズームをリセット
chat-media-save = 保存
file-from = { $name } · { $time }

# --- dodawanie członków ---
groups-add-member = メンバーを追加
groups-add = 追加

# --- eksport/import i czcionka ---
chats-filter-channels = チャンネル
me-font-smaller = 文字を小さく
me-font-bigger = 文字を大きく
transfer-title = チャットのバックアップ
transfer-hint = メディア付きのチャットを1つのバイナリファイルに書き出すか、別の端末で読み込めます。
transfer-export = 書き出し
transfer-export-all = すべて書き出す
transfer-import = 読み込み
transfer-scope-all = すべてのチャット
transfer-scope-chat = このチャット
transfer-password = ファイルのパスワード（任意）
transfer-password-hint = 空欄ならパスワードなしで保存します。
transfer-download = ファイルをダウンロード
transfer-import-title = チャットを読み込む
transfer-file = データベースファイル
transfer-decode = ファイルを読む
transfer-pick-chats = 読み込むチャットを選択
transfer-import-selected = 選択したものを読み込む
transfer-done = 読み込んだチャット: { $count }
transfer-no-file = まずファイルを選択してください。
transfer-bad-password = ファイルを読めませんでした（パスワードが違うか壊れています）。
transfer-export-done = ダウンロードの準備ができました。

# --- serwery społeczności ---
server-new = 新しいサーバー
server-create = サーバーを作成
server-channels = チャンネル
server-channels-count = チャンネル: { $count }
server-new-channel = 新しいチャンネル
server-kind-text = テキスト
server-kind-announce = お知らせ
server-empty = サーバーがありません。最初のサーバーを作成してください。
server-delete-confirm = サーバー「{ $name }」を削除しますか？チャンネルは通常のチャットとして残ります。
server-permissions-hint = 権限: オーナーがチャンネル作成とサーバー削除を行います。「お知らせ」はオーナーのみ投稿可、「テキスト」は全メンバーが書き込めます。
server-open = 開く
server-owner-tag = オーナー
server-no-channels = チャンネルがありません。
server-channel-kind = チャンネル種類
server-channel-readonly-hint = ここはオーナーのみ投稿できます。
server-channel-text-hint = 全メンバーが書き込めます。

chat-delete-message = メッセージを削除
common-saved = 保存しました

me-material = 表面マテリアル
me-material-hint = カード・吹き出し・ナビゲーションバーの見た目。
material-default = デフォルト
material-matte = マット
material-glass = リキッドグラス
language-default = デフォルト（{ $language }）
material-frosted = フロステッドガラス
material-noir = ノワールガラス

thought-placeholder = いまどうしてる？
thought-send = 共有

qr-save = QRコードを保存
qr-saved = { $path } に保存しました
contact-qr-load = QRコードを読み込む
contact-qr-invalid = この画像にQRコードはありません。

a11y-enter-sends = Enter でメッセージを送信
a11y-enter-sends-hint = オフの場合、Enter は改行（Shift+Enter は常に改行）。
a11y-high-contrast = ハイコントラスト
a11y-high-contrast-hint = 色と境界線を強調。
a11y-large-targets = 大きいボタン
a11y-large-targets-hint = 運動機能に制限のある方向けの大きいタッチ領域。
a11y-notifications = 通知
a11y-notifications-hint = アプリがバックグラウンドのときにメッセージ受信をシステム通知で表示。
a11y-read-aloud = メッセージを読み上げ
a11y-read-aloud-hint = 新しいメッセージをシステムの音声合成で読み上げます。
a11y-read-message = 読み上げ
a11y-secure-screen = スクリーンショットをブロック
a11y-secure-screen-hint = スクリーンショットと最近のアプリのプレビューで内容を隠します（FLAG_SECURE）。アプリに戻ったときに適用されます。
chat-copy = コピー
chat-edit = 編集
chat-edited = 編集済み
chat-record-stop = 録音を停止
chat-reply = 返信
chat-voice = ボイスメッセージ
me-accessibility = アクセシビリティ
me-updates = アップデート
notify-test = テスト通知を送信
search-contacts = 連絡先
search-empty = 結果なし。
search-messages = メッセージ
search-placeholder = 連絡先とメッセージを検索…
search-title = 検索
update-available = バージョン {$version} が利用可能です。
update-check = アップデートを確認
update-checking = アップデートを確認中…
update-current = インストール済みバージョン: {$version}
update-error = アップデートの確認またはダウンロードに失敗しました。
update-latest = 最新バージョンです。
update-ready = ダウンロードと検証が完了しました。インストールして再起動しますか？
update-restart = インストールして再起動
code-wrap = 折り返し
code-unwrap = 折り返しなし

chat-files = ファイル
files-images = 写真
files-videos = 動画
files-audio = 音声
files-documents = ドキュメント
files-empty = この会話にはまだファイルがありません。
files-download = ダウンロード

invites-title = 通知
invites-empty = 保留中の招待はありません。
invite-from = { $name } からの招待
invite-accept = 参加
invite-decline = 辞退

disappearing = 消えるメッセージ
disappearing-hint = このチャットのメッセージは選んだ時間が経つと消えます（両方が設定した場合は双方で）。
disappearing-off = オフ
disappearing-1h = 1時間
disappearing-24h = 24時間
disappearing-7d = 7日間

chat-play = 再生

feedback-title = フィードバック
feedback-hint = バグやアイデアは私たちのGitHubへ直接届きます。
feedback-open = 報告する
feedback-type = 種類
feedback-type-bug = バグ
feedback-type-feature = 機能
feedback-type-other = その他
feedback-subject = 件名
feedback-body = 説明
feedback-diagnostics = 診断情報を添付
feedback-diagnostics-hint = バージョン・プラットフォーム・言語がレポートに追加されます。
feedback-open-github = GitHubで開く

contact-block = ブロック
contact-unblock = ブロック解除

preview-title = プレビュー
preview-them = やあ！元気？
preview-me = いいね – チャットはこんな感じになります。
me-theme-hint = テーマはアプリ全体の色を変えます – 上のプレビューがすぐ反映されます。

app-lock = アプリロック
app-lock-hint = PINでアプリを保護します。データベースの暗号化は別です。
app-lock-on = アプリロックはオンです。
app-lock-off = オフ
app-lock-timeout = ロックするまで
app-pin = PIN（4〜8桁）
app-pin-confirm = PINを再入力
app-pin-set = PINを設定
app-pin-remove = ロックを解除
app-pin-too-short = PINは4〜8桁で入力してください。
app-pin-mismatch = PINが一致しません。
app-locked-title = アプリはロックされています
app-locked-sub = PINを入力して続行してください。
app-pin-wrong = PINが違います。
app-unlock = ロック解除

presence-online = オンライン
presence-just-now = たった今オンライン
presence-last-seen = { $time }前にオンライン
chats-mark-read = 既読にする
attach-media = 写真または動画
attach-file = ファイル
attach-location = 位置情報
app-unlock-biometric = 指紋でロック解除

media-unavailable = Attachment unavailable
poll-new = 新しいアンケート
poll-question = 質問
poll-option = 選択肢 { $n }
poll-add-option = 選択肢を追加
poll-create = アンケートを作成
poll-votes = 投票数: { $n }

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
me-avatar-change = アバターを変更
me-avatar-remove = アバターを削除
compression-avatar = プロフィール写真
compression-avatar-enable = アバターを圧縮（WebPロスレス）
compression-avatar-enable-hint = プロフィール写真はサイズ調整され、ロスレスWebPとして保存されます。プロフィール写真の圧縮は無効にできます。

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
