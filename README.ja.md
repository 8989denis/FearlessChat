# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Rust%E8%A3%BD%E3%81%AE%E3%83%97%E3%83%A9%E3%82%A4%E3%83%99%E3%83%BC%E3%83%88%E3%83%A1%E3%83%83%E3%82%BB%E3%83%B3%E3%82%B8%E3%83%A3%E3%83%BC%EF%BC%9ANym+mixnet%E4%B8%8A%E3%81%AEMLS%E3%82%A8%E3%83%B3%E3%83%89%E3%83%84%E3%83%BC%E3%82%A8%E3%83%B3%E3%83%89%E6%9A%97%E5%8F%B7%E5%8C%96%E3%80%82&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

[![GitHub Stars](https://www.shieldcn.dev/github/stars/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/stargazers)
[![GitHub Forks](https://www.shieldcn.dev/github/forks/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/forks)
[![Watchers](https://www.shieldcn.dev/github/watchers/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/watchers)
[![Branches](https://www.shieldcn.dev/github/branches/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/branches)
[![Contributors](https://www.shieldcn.dev/github/contributors/Secure-Your-Soul/FearlessChat?theme=emerald&variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/graphs/contributors)
[![Last commit](https://www.shieldcn.dev/github/last-commit/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/commits/stable/)
[![Open issues](https://www.shieldcn.dev/github/open-issues/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/issues)
[![Open PRs](https://www.shieldcn.dev/github/open-prs/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/pulls)
[![Merged PRs](https://www.shieldcn.dev/github/merged-prs/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/pulls?q=is%3Apr+state%3Amerged)
[![Release](https://www.shieldcn.dev/github/release/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/releases/latest)
[![CI](https://www.shieldcn.dev/github/ci/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/actions/workflows/ci.yml?query=branch%3Astable)
[![License](https://www.shieldcn.dev/github/license/Secure-Your-Soul/FearlessChat?variant=ghost&size=sm&mode=dark&font=geist-mono)](https://github.com/Secure-Your-Soul/FearlessChat/blob/stable/LICENSE.md)

<p align="center">
  <a href="README.md">English</a> |
  <a href="README.de.md">Deutsch</a> |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.pl.md">Polski</a> |
  <a href="README.pt-BR.md">Português (Brasil)</a> |
  <a href="README.ru.md">Русский</a> |
  <a href="README.szl.md">Ślōnski</a> |
  <a href="README.uk.md">Українська</a> |
  <a href="README.zh-CN.md">中文（简体）</a> |
  <a href="README.zh-TW.md">中文（繁體）</a>
</p>

</div>

**あなたのものになるプライベートメッセージング。** ローカルファースト：ID、連絡先、履歴はあなたのデバイスに保存されます。メッセージは **Nym mixnet** を通って送信され、**MLS (OpenMLS)** でエンドツーエンド暗号化されます。アプリケーションサーバーが内容を読んだり、販売したり、失ったりすることはありません。

Rust + [Dioxus 0.7](https://dioxuslabs.com) でデスクトップ、Android、Web 向けに構築。

## なぜ FearlessChat？
- **アカウント不要、電話番号不要、メール不要。** ID はデバイス上の鍵です。
- **匿名トランスポート。** Nym mixnet が誰と誰が話しているかを隠します。
- **前方秘匿性付きエンドツーエンド暗号化** (MLS)。
- **ローカルファースト保存。** コンパクトなバイナリDB、任意でパスワード暗号化。
- **DBを肥大化させないメディア。** 画像/GIF/動画/音声は **Rust WASM worker** で圧縮。
- **あなたの言語。** 12以上のUI言語、px単位のフォントサイズ、テーマ。

## 機能
- **1:1チャット、MLSグループ、チャンネル**
- **画像/GIF/動画/音声のインライン表示、ファイル/テキスト/JSONプレビュー、全画面表示**
- **返信/引用、編集、削除、配信状態**
- **ストーリー（テキストまたは写真/動画、TTL）**
- **ウォレットカード、機密データ、複数ID**
- **QR招待（`souls://chat/<nym address>`）、クリップボード、ディープリンク**

## スクリーンショット

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat profile" />
</div>

## 実行

要件: [Rust](https://rustup.rs) (stable) + `wasm32-unknown-unknown` ターゲット。

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## パッケージとリリース

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## 仕組み（概要）

1. 各デバイスがMLS IDを作成し、key packageを公開します。
2. NymアドレスまたはQRで連絡先を追加します。
3. MLSハンドシェイクで共有秘密を確立し、各メッセージはNym mixnet経由でMLS暗号文として送信されます。
4. すべてローカルに保存され、DBは暗号化できます。

登録なし。ユーザーディレクトリなし。侵害されるサーバーなし。

## アーキテクチャ

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## セキュリティとプライバシー

- エンドツーエンド暗号化。
- トランスポートのプライバシー：mixnetがメタデータを隠します。
- テレメトリなし、分析なし、トラッカーなし。

[docs/threat-model.md](docs/threat-model.md) と [SECURITY.md](SECURITY.md) を参照。

## 貢献

Issue と Pull Request で貢献できます。[CONTRIBUTING.md](CONTRIBUTING.md) を参照。`stable` は保護されています。

## プロジェクトを支援

FearlessChat はオープンに開発されています。役に立ったらスポンサーをご検討ください: **[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**。

## ライセンス

GNU Affero General Public License v3.0 以降 (`AGPL-3.0-or-later`) - [LICENSE.md](LICENSE.md) を参照。
