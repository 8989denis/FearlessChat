# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=8989denis%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Messagerie+priv%C3%A9e+en+Rust+%3A+chiffrement+de+bout+en+bout+MLS+sur+le+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2F8989denis%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Messagerie privée qui vous appartient.** Local-first : identités, contacts
et historique restent sur votre appareil. Les messages transitent par le **mixnet Nym** et
sont chiffrés de bout en bout avec **MLS (OpenMLS)** - aucun serveur applicatif
ne peut les lire, les vendre ou les perdre.

Construit en Rust + [Dioxus 0.7](https://dioxuslabs.com) pour bureau, Android et web.

## Pourquoi FearlessChat ?

- **Pas de compte, pas de numéro de téléphone, pas d'e-mail.** Votre identité est une clé sur votre appareil.
- **Transport anonyme.** Le mixnet Nym masque qui parle à qui.
- **Chiffrement de bout en bout avec forward secrecy** (MLS).
- **Stockage local-first.** Base binaire compacte, optionnellement chiffrée par mot de passe.
- **Médias sans gonfler la base.** Images, GIF, vidéo et audio compressés dans un **worker WASM Rust**.
- **Votre langue.** 12+ langues, taille de police en px, thèmes.

## Fonctionnalités

- **Chats 1:1, groupes MLS, canaux**
- **Médias intégrés, aperçu de fichiers**
- **Répondre/citer, modifier, supprimer, statut de livraison**
- **Stories (texte ou photo/vidéo, TTL)**
- **Invitations QR, presse-papiers, deep links**

## Lancer

Prérequis : [Rust](https://rustup.rs) (stable) + cible `wasm32-unknown-unknown`.

```sh
dx serve --platform desktop
dx serve --platform web
dx serve --platform android
```

## Sécurité et confidentialité

Voir [docs/threat-model.md](docs/threat-model.md) et [SECURITY.md](SECURITY.md).

## Licence

GNU Affero General Public License v3.0 ou ultérieure (`AGPL-3.0-or-later`) - voir [LICENSE.md](LICENSE.md).
