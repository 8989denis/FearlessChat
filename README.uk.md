# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=%D0%9F%D1%80%D0%B8%D0%B2%D0%B0%D1%82%D0%BD%D0%B8%D0%B9+%D0%BC%D0%B5%D1%81%D0%B5%D0%BD%D0%B4%D0%B6%D0%B5%D1%80+%D0%BD%D0%B0+Rust%3A+%D0%BD%D0%B0%D1%81%D0%BA%D1%80%D1%96%D0%B7%D0%BD%D0%B5+%D1%88%D0%B8%D1%84%D1%80%D1%83%D0%B2%D0%B0%D0%BD%D0%BD%D1%8F+MLS+%D1%87%D0%B5%D1%80%D0%B5%D0%B7+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Приватний месенджер, який належить вам.** Local-first: ідентичності, контакти та історія зберігаються на вашому пристрої. Повідомлення проходять через **mixnet Nym** і захищені наскрізним шифруванням **MLS (OpenMLS)** — немає сервера застосунку, який міг би їх прочитати, продати або втратити.

Створено на Rust + [Dioxus 0.7](https://dioxuslabs.com) для desktop, Android і web.

## Чому FearlessChat?
- **Без акаунтів, без номера телефону, без e-mail.** Ваша ідентичність — це ключ на вашому пристрої.
- **Анонімний транспорт.** Mixnet Nym приховує, хто з ким спілкується.
- **Наскрізне шифрування з forward secrecy** (MLS).
- **Локальне зберігання.** Компактна бінарна база, опційно зашифрована паролем.
- **Медіа без роздування бази.** Зображення, GIF, відео та аудіо стискаються в **Rust WASM worker**.
- **Ваша мова.** 12+ мов інтерфейсу, розмір шрифту в px, теми.

## Можливості
- **Чати 1:1, групи MLS, канали**
- **Медіа в повідомленнях, попередній перегляд файлів/тексту/JSON, повноекранний перегляд**
- **Відповідь/цитата, редагування, видалення, статус доставки**
- **Історії (текст або фото/відео, TTL)**
- **Картки гаманця, чутливі дані, кілька ідентичностей**
- **QR-запрошення (`souls://chat/<nym address>`), буфер обміну, deep links**

## Скріншоти

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat profile" />
</div>

## Запуск

Вимоги: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## Пакети та релізи

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## Як це працює (коротко)

1. Кожен пристрій створює MLS-ідентичність і публікує key package.
2. Ви додаєте контакт за адресою Nym або QR-кодом.
3. MLS-handshake встановлює спільний секрет; кожне повідомлення — це MLS-шифротекст, надісланий через mixnet Nym.
4. Усе зберігається локально; базу можна зашифрувати.

Без реєстрації. Без каталогу користувачів. Без сервера для компрометації.

## Архітектура

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## Безпека та приватність

- Наскрізне шифрування.
- Приватність транспорту: mixnet приховує метадані.
- Без телеметрії, без аналітики, без трекерів.

Див. [docs/threat-model.md](docs/threat-model.md) та [SECURITY.md](SECURITY.md).

## Внесок

Внесок через issues та pull requests — див. [CONTRIBUTING.md](CONTRIBUTING.md). `stable` захищена.

## Підтримати проєкт

FearlessChat розробляється відкрито. Якщо він корисний, можна підтримати: **[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**.

## Ліцензія

GNU Affero General Public License v3.0 або новіша (`AGPL-3.0-or-later`) — див. [LICENSE.md](LICENSE.md).
