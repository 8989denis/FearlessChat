# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=8989denis%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Prywatny+komunikat%C5%8Dr+w+Rust%3A+szyfrowanie+end-to-end+MLS+bez+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2F8989denis%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Prywatny komunikatōr, co noleży do Ciebie.** Local-first: tożsamości, kōntakty
i historyjo sōm na Twojim maszyni. Wiadōmości idōm bez **mixnet Nym** i
sōm szyfrowane end-to-end bez **MLS (OpenMLS)** - niy ma żodnego serwera aplikacyje,
co by je mōg czytać, sprzedować abo stracić.

Zbudowane we Rust + [Dioxus 0.7](https://dioxuslabs.com) na desktop, Android i web.

## Po co FearlessChat?

- **Bez kōnt, bez numeru telefonu, bez e-maila.** Twoja tożsamość to klucz na Twojim maszyni.
- **Anōnimowy transport.** Mixnet Nym skrywo, fto z kim godo.
- **Szyfrowanie end-to-end z forward secrecy** (MLS).
- **Local-first przechowowanie.** Jedna kōmpaktowo baza, ôpcyjōnalnie zaszyfrowano hasłym.
- **Media bez rozdymywanio bazy.** Ôbrazy, GIF-y, wideo i audio sōm kōmpresowane we **Rust WASM workerze**.
- **Twoja gŏdka.** 12+ gŏdek UI, miara pisma w px, tymaty.

## Funkcyje

- **Czaty 1:1, grupy MLS, kanały**
- **Media w dymkach, podglōnd zbiorōw**
- **Ôdpowiydź/cytat, edycyjo, kasowanie, status dostarczeniŏ**
- **Relacyje (tekst abo foto/wideo, TTL)**
- **Zaproszynia QR, skopiowanie, deep linki**

## Sztartnij

Potrzebne: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
dx serve --platform desktop
dx serve --platform web
dx serve --platform android
```

## Bezpieczyństwo i prywatność

Ôbejzdrzij [docs/threat-model.md](docs/threat-model.md) i [SECURITY.md](SECURITY.md).

## Licyncyjo

GNU Affero General Public License v3.0 abo nowszo (`AGPL-3.0-or-later`) - ôbejzdrzij [LICENSE.md](LICENSE.md).
