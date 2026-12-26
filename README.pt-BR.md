# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Mensageiro+privado+em+Rust%3A+criptografia+MLS+de+ponta+a+ponta+sobre+a+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Mensagens privadas que pertencem a você.** Local-first: identidades, contatos e histórico ficam no seu dispositivo. As mensagens viajam pela **mixnet Nym** e são criptografadas de ponta a ponta com **MLS (OpenMLS)** - não há servidor de aplicação que possa lê-las, vendê-las ou perdê-las.

Feito em Rust + [Dioxus 0.7](https://dioxuslabs.com) para desktop, Android e web.

## Por que FearlessChat?
- **Sem contas, sem telefone, sem e-mail.** Sua identidade é uma chave no seu dispositivo.
- **Transporte anônimo.** A mixnet Nym esconde quem fala com quem.
- **Criptografia ponta a ponta com forward secrecy** (MLS).
- **Armazenamento local-first.** Banco binário compacto, opcionalmente criptografado por senha.
- **Mídia sem inflar o banco.** Imagens, GIFs, vídeo e áudio comprimidos em um **worker WASM em Rust**.
- **Seu idioma.** 12+ idiomas de UI, tamanho de fonte em px, temas.

## Recursos
- **Chats 1:1, grupos MLS, canais**
- **Mídia inline, prévia de arquivos/texto/JSON, tela cheia com zoom**
- **Responder/citar, editar, excluir, status de entrega**
- **Stories (texto ou foto/vídeo, TTL)**
- **Cartões de carteira, dados sensíveis, múltiplas identidades**
- **Convites QR (`souls://chat/<nym address>`), área de transferência, deep links**

## Capturas de tela

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat profile" />
</div>

## Executar

Requisitos: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## Pacotes e releases

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## Como funciona (resumo)

1. Cada dispositivo cria uma identidade MLS e publica seu key package.
2. Você adiciona um contato por endereço Nym ou QR.
3. Um handshake MLS estabelece um segredo compartilhado; cada mensagem é um ciphertext MLS enviado pela mixnet Nym.
4. Tudo é armazenado localmente; o banco pode ser criptografado em repouso.

Sem cadastro. Sem diretório de usuários. Sem servidor para comprometer.

## Arquitetura

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## Segurança e privacidade

- Criptografia de ponta a ponta.
- Privacidade de transporte: a mixnet esconde metadados.
- Sem telemetria, sem analytics, sem trackers.

Veja [docs/threat-model.md](docs/threat-model.md) e [SECURITY.md](SECURITY.md).

## Contribuindo

Contribuições via issues e pull requests - veja [CONTRIBUTING.md](CONTRIBUTING.md). `stable` é protegida.

## Apoie o projeto

FearlessChat é desenvolvido de forma aberta. Se ajudar você, patrocine: **[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**.

## Licença

GNU Affero General Public License v3.0 ou posterior (`AGPL-3.0-or-later`) - veja [LICENSE.md](LICENSE.md).
