# FearlessChat

<div align="center">

![FearlessChat Header](https://shieldcn.dev/header/transparent.svg?title=Secure-Your-Soul%2FFearlessChat&size=square&mode=dark&font=geist&subtitle=Mensajero+privado+en+Rust%3A+cifrado+MLS+de+extremo+a+extremo+sobre+la+mixnet+de+Nym.&image=https%3A%2F%2Fraw.githubusercontent.com%2FSecure-Your-Soul%2FFearlessChat%2Fstable%2Flogo.jpg&overlay=0.6)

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

**Mensajería privada que te pertenece.** Local-first: identidades, contactos e historial viven en tu dispositivo. Los mensajes viajan por la **mixnet de Nym** y están cifrados de extremo a extremo con **MLS (OpenMLS)** - no hay servidor de aplicación que pueda leerlos, venderlos o perderlos.

Construido en Rust + [Dioxus 0.7](https://dioxuslabs.com) para escritorio, Android y web.

## ¿Por qué FearlessChat?
- **Sin cuentas, sin número de teléfono, sin correo.** Tu identidad es una clave en tu dispositivo; puedes tener varias y cambiar entre ellas.
- **Transporte anónimo.** La mixnet de Nym oculta quién habla con quién - sin servidor central, sin pila de metadatos.
- **Cifrado de extremo a extremo con forward secrecy** (MLS). Los grupos usan claves MLS compartidas reales.
- **Almacenamiento local-first.** Base de datos binaria compacta, opcionalmente cifrada con contraseña (ChaCha20-Poly1305 + HKDF-SHA256 iterado).
- **Medios sin inflar la base de datos.** Imágenes, GIFs, video y audio se comprimen en un **worker WASM en Rust** (WebP sin pérdida, AVIF/AV1, JPEG).
- **Tu idioma.** 12+ idiomas de interfaz, tamaño de fuente en px, temas.
- **Árbol de dependencias pequeño, Rust auditable.**

## Funciones
- **Chats 1:1, grupos MLS, canales (solo el propietario publica)**
- **Medios en burbujas: imagen, GIF, video, audio; vista previa de archivos/texto/JSON, pantalla completa con zoom**
- **Responder/citar, editar, eliminar, estado de entrega**
- **Historias (texto o foto/video, TTL)**
- **Tarjetas de billetera, datos sensibles, múltiples identidades**
- **Invitaciones QR (`souls://chat/<nym address>`), portapapeles, deep links**
- **Android arm64 con permisos mínimos**

## Capturas

<div align="center">
  <img src="docs/screenshots/desktop-lock-screen.png" width="24%" alt="FearlessChat lock screen" />
  <img src="docs/screenshots/desktop-onboarding.png" width="24%" alt="FearlessChat onboarding" />
  <img src="docs/screenshots/desktop-contacts.png" width="24%" alt="FearlessChat contacts" />
  <img src="docs/screenshots/desktop-me.png" width="24%" alt="FearlessChat profile" />
</div>

## Ejecutar

Requisitos: [Rust](https://rustup.rs) (stable) + target `wasm32-unknown-unknown`.

```sh
# desktop
dx serve --platform desktop

# web (browser)
dx serve --platform web

# Android (needs the Dioxus Android toolchain + NDK, see docs/android.md)
dx serve --platform android
```

## Paquetes y lanzamientos

- **GitHub Releases**: AppImage (Linux), `.deb`, `.dmg` (macOS), `.exe`/NSIS (Windows), `.apk` (Android arm64) - [`.github/workflows/release.yml`](.github/workflows/release.yml).
- **Flathub**: `flatpak/pl.secureyoursoul.FearlessChat.yml`.

## Cómo funciona (resumen)

1. Cada dispositivo crea una identidad MLS y publica su key package.
2. Añades un contacto por dirección Nym o QR.
3. Un handshake MLS establece un secreto compartido; cada mensaje es un ciphertext MLS enviado por la mixnet Nym.
4. Todo se guarda localmente; la base puede cifrarse en reposo.

Sin registro. Sin directorio de usuarios. Sin servidor que comprometer.

## Arquitectura

| Layer | Technology |
|---|---|
| UI | Dioxus 0.7 (Rust, desktop/Android/web) |
| E2E crypto | OpenMLS (RFC 9420) |
| Transport | Nym SDK (`mixnet`) |
| Storage | local postcard DB + blob files; optional whole-DB encryption |
| Media compression | Rust `image` + `webp` + `ravif` (AVIF) in WASM worker |

## Seguridad y privacidad

- Cifrado de extremo a extremo.
- Privacidad de transporte: la mixnet oculta metadatos.
- Sin telemetría, sin analítica, sin rastreadores.

Ver [docs/threat-model.md](docs/threat-model.md) y [SECURITY.md](SECURITY.md).

## Contribuir

Contribuciones por issues y pull requests - ver [CONTRIBUTING.md](CONTRIBUTING.md). `stable` está protegida.

## Apoyar el proyecto

FearlessChat se construye en abierto. Si te ayuda, puedes patrocinar el trabajo: **[github.com/sponsors/Secure-Your-Soul](https://github.com/sponsors/Secure-Your-Soul)**.

## Licencia

GNU Affero General Public License v3.0 o posterior (`AGPL-3.0-or-later`) - ver [LICENSE.md](LICENSE.md).
