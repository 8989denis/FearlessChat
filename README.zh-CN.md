# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Rust+%E6%9E%84%E5%BB%BA%E7%9A%84%E7%A7%81%E5%AF%86%E9%80%9A%E8%AE%AF%EF%BC%9A%E9%80%9A%E8%BF%87+Nym+mixnet+%E7%9A%84+MLS+%E7%AB%AF%E5%88%B0%E7%AB%AF%E5%8A%A0%E5%AF%86%E3%80%82&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**属于你的私密通讯。** 本地优先：身份、联系人和历史记录都保存在你的设备上。消息通过 **Nym mixnet** 传输，并使用 **MLS (OpenMLS)** 进行端到端加密——没有任何应用服务器可以读取、出售或丢失它们。

使用 Rust + [Dioxus 0.7](https://dioxuslabs.com) 构建，支持桌面、Android 和 Web。

## 为什么选择 FearlessChat？
- **无账号、无手机号、无邮箱。** 你的身份就是设备上的密钥。
- **匿名传输。** Nym mixnet 隐藏谁在和谁通信。
- **具备前向保密的端到端加密**（MLS）。
- **本地优先存储。** 紧凑的二进制数据库，可选密码加密。
- **媒体不膨胀数据库。** 图片、GIF、视频和音频在 **Rust WASM worker** 中压缩。
- **你的语言。** 12+ 种界面语言，px 字体大小，主题。

## 功能
- **1:1 聊天、MLS 群组、频道**
- **消息内媒体：图片、GIF、视频、音频；文件/文本/JSON 预览，全屏查看**
- **回复/引用、编辑、删除、送达状态**
- **动态（文字或照片/视频，TTL）**
- **钱包卡片、敏感数据、多身份**
- **二维码邀请（`souls://chat/<nym address>`）、剪贴板、深度链接**

## 截图

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat profile" />
</div>

## 运行

要求：[Rust](https://rustup.rs)（stable）+ `wasm32-unknown-unknown` 目标。

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## 包与发布

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## 工作原理（简述）

1. 每个设备创建 MLS 身份并发布 key package。
2. 通过 Nym 地址或二维码添加联系人。
3. MLS 握手建立共享密钥；每条消息都是通过 Nym mixnet 发送的 MLS 密文。
4. 所有数据本地存储；数据库可加密。

无需注册。无用户目录。无可被攻破的服务器。

## 架构

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## 安全与隐私

- 端到端加密。
- 传输隐私：mixnet 隐藏元数据。
- 无遥测、无分析、无跟踪器。

参见 [docs/threat-model.md](docs/threat-model.md) 和 [SECURITY.md](SECURITY.md)。

## 参与贡献

通过 issues 和 pull requests 贡献——参见 [CONTRIBUTING.md](CONTRIBUTING.md)。`stable` 分支受保护。

## 支持项目

FearlessChat 以开源方式开发。如果它对你有帮助，可以赞助：**[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**。

## 许可证

GNU Affero General Public License v3.0 或更高版本（`AGPL-3.0-or-later`）——参见 [LICENSE.md](LICENSE.md)。
