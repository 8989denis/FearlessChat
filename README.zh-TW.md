# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Rust+%E6%89%93%E9%80%A0%E7%9A%84%E7%A7%81%E5%AF%86%E9%80%9A%E8%A8%8A%EF%BC%9A%E9%80%8F%E9%81%8E+Nym+mixnet+%E7%9A%84+MLS+%E7%AB%AF%E5%88%B0%E7%AB%AF%E5%8A%A0%E5%AF%86%E3%80%82&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**屬於你的私密通訊。** 本地優先：身份、聯絡人和歷史記錄都保存在你的裝置上。訊息透過 **Nym mixnet** 傳輸，並使用 **MLS (OpenMLS)** 進行端到端加密——沒有任何應用伺服器可以讀取、販售或遺失它們。

使用 Rust + [Dioxus 0.7](https://dioxuslabs.com) 建構，支援桌面、Android 與 Web。

## 為什麼選擇 FearlessChat？
- **無帳號、無電話號碼、無電子郵件。** 你的身份就是裝置上的金鑰。
- **匿名傳輸。** Nym mixnet 隱藏誰在和誰通訊。
- **具備前向保密的端到端加密**（MLS）。
- **本地優先儲存。** 緊湊的二進位資料庫，可選密碼加密。
- **媒體不會膨脹資料庫。** 圖片、GIF、影片和音訊在 **Rust WASM worker** 中壓縮。
- **你的語言。** 12+ 種介面語言，px 字體大小，主題。

## 功能
- **1:1 聊天、MLS 群組、頻道**
- **訊息內媒體：圖片、GIF、影片、音訊；檔案/文字/JSON 預覽，全螢幕查看**
- **回覆/引用、編輯、刪除、送達狀態**
- **限時動態（文字或照片/影片，TTL）**
- **錢包卡片、敏感資料、多身份**
- **QR 邀請（`souls://chat/<nym address>`）、剪貼簿、深度連結**

## 截圖

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat profile" />
</div>

## 執行

需求：[Rust](https://rustup.rs)（stable）+ `wasm32-unknown-unknown` 目標。

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## 套件與發布

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## 運作原理（簡述）

1. 每個裝置建立 MLS 身份並發布 key package。
2. 透過 Nym 地址或 QR 新增聯絡人。
3. MLS 交握建立共享密鑰；每則訊息都是透過 Nym mixnet 傳送的 MLS 密文。
4. 所有資料都儲存在本機；資料庫可加密。

無需註冊。無使用者目錄。無可被攻破的伺服器。

## 架構

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## 安全與隱私

- 端到端加密。
- 傳輸隱私：mixnet 隱藏中繼資料。
- 無遙測、無分析、無追蹤器。

參見 [docs/threat-model.md](docs/threat-model.md) 與 [SECURITY.md](SECURITY.md)。

## 參與貢獻

透過 issues 和 pull requests 貢獻——參見 [CONTRIBUTING.md](CONTRIBUTING.md)。`stable` 分支受保護。

## 支持專案

FearlessChat 以開源方式開發。如果它對你有幫助，可以贊助：**[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**。

## 授權

GNU Affero General Public License v3.0 或更新版本（`AGPL-3.0-or-later`）——參見 [LICENSE.md](LICENSE.md)。
