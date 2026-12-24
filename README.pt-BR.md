# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=8989denis%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Mensageiro+privado+em+Rust%3A+criptografia+MLS+de+ponta+a+ponta+sobre+a+mixnet+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2F8989denis%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Mensagens privadas que pertencem a você.** Local-first: identidades, contatos
e histórico ficam no seu dispositivo. As mensagens viajam pela **mixnet Nym** e
são criptografadas de ponta a ponta com **MLS (OpenMLS)** - não há servidor de aplicação
que possa lê-las, vendê-las ou perdê-las.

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
- **Mídia inline, prévia de arquivos**
- **Responder/citar, editar, excluir, status de entrega**
- **Stories (texto ou foto/vídeo, TTL)**
- **Convites QR, área de transferência, deep links**

## Executar

Requisitos: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
dx serve --platform desktop
dx serve --platform web
dx serve --platform android
```

## Segurança e privacidade

Veja [docs/threat-model.md](docs/threat-model.md) e [SECURITY.md](SECURITY.md).

## Licença

GNU Affero General Public License v3.0 ou posterior (`AGPL-3.0-or-later`) - veja [LICENSE.md](LICENSE.md).
