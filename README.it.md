# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=8989denis%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Messenger+privato+in+Rust%3A+crittografia+end-to-end+MLS+sulla+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2F8989denis%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Messaggistica privata che ti appartiene.** Local-first: identità, contatti
e cronologia restano sul tuo dispositivo. I messaggi viaggiano sulla **mixnet Nym** e
sono cifrati end-to-end con **MLS (OpenMLS)** - nessun server applicativo
può leggerli, venderli o perderli.

Costruito in Rust + [Dioxus 0.7](https://dioxuslabs.com) per desktop, Android e web.

## Perché FearlessChat?

- **Nessun account, nessun numero di telefono, nessuna e-mail.** La tua identità è una chiave sul tuo dispositivo.
- **Trasporto anonimo.** La mixnet Nym nasconde chi parla con chi.
- **Crittografia end-to-end con forward secrecy** (MLS).
- **Storage local-first.** Database binario compatto, opzionalmente cifrato con password.
- **Media senza gonfiare il database.** Immagini, GIF, video e audio compressi in un **worker WASM Rust**.
- **La tua lingua.** 12+ lingue UI, dimensione font in px, temi.

## Funzionalità

- **Chat 1:1, gruppi MLS, canali**
- **Media inline, anteprima file**
- **Rispondi/cita, modifica, elimina, stato consegna**
- **Storie (testo o foto/video, TTL)**
- **Inviti QR, appunti, deep link**

## Esecuzione

Requisiti: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
dx serve --platform desktop
dx serve --platform web
dx serve --platform android
```

## Sicurezza e privacy

Vedi [docs/threat-model.md](docs/threat-model.md) e [SECURITY.md](SECURITY.md).

## Licenza

GNU Affero General Public License v3.0 o successiva (`AGPL-3.0-or-later`) - vedi [LICENSE.md](LICENSE.md).
