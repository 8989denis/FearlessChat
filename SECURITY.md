# Security policy

FearlessChat is built to protect people, not to collect them: no accounts, no
phone numbers, no e-mail. Messages travel through the Nym mixnet and are
end-to-end encrypted with MLS (OpenMLS). Local data lives in one binary file
that can be encrypted with a password.

## Supported versions

We are in the 0.x series: only the **latest release** gets security fixes.
Check the [releases page](https://github.com/Secure-Your-Soul/FearlessChat/releases).

## Reporting a vulnerability

**Please do not open a public issue for a serious vulnerability.**

- Use GitHub's private advisory: *Security → Report a vulnerability*, or
- e-mail **deniskontek@securesouls.com** (optionally encrypted).

Please include: affected version/platform, impact, reproduction steps and a
suggested fix if you have one. We aim to reply within a few days.

## Threat model (short version)

Covered:
- messages are end-to-end encrypted (MLS, forward secrecy),
- no central server that stores your metadata,
- the database is a single file, optionally password-encrypted.

Not covered yet (honest list):
- a compromised device / malware with your user permissions,
- offline delivery: both sides must be online (mixnet relays nothing),
- screenshot protection on Android is not configurable yet,
- post-quantum protection is on the roadmap.

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for details.
