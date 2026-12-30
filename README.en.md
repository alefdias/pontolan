# PontoLAN

[![License: AGPL-3.0-or-later](https://img.shields.io/badge/license-AGPL--3.0--or--later-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.9.20-informational.svg)](https://github.com/alefdias/pontolan/releases)
[![Windows Build](https://github.com/alefdias/pontolan/actions/workflows/build-windows.yml/badge.svg)](https://github.com/alefdias/pontolan/actions/workflows/build-windows.yml)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-lightgrey.svg)](#requirements)
[![Languages](https://img.shields.io/badge/languages-pt--BR%20%7C%20English%20%7C%20Espa%C3%B1ol-success.svg)](#features)

[Português](README.md) | **English**

Peer-to-peer chat for the **local network**. No account, no password, no server and no
cloud: computers talk **directly to each other** over port **47800/TCP**.

Built for wired LANs with fixed IPs — pharmacy, workshop, kitchen, office — where all
machines need is to talk to the computer next door.

> ⭐ **Enjoying PontoLAN?** Star the repo on GitHub and share it with anyone who needs a
> private chat on their local network. It helps the project reach more people.

## Screenshots

These are real screenshots captured from the running app (light theme, pt-BR) by
[`scripts/capture_screenshots.py`](scripts/capture_screenshots.py). To regenerate:

```bash
npm run build
python3 scripts/capture_screenshots.py
```

### Terms of Use and Privacy Policy

![Terms of Use and Privacy Policy — top of the document](docs/screenshots/01-termos.png)

*Top of the document: the scroll status shows there is still text to read and acceptance stays locked.*

![Terms of Use and Privacy Policy — end of the document with acceptance enabled](docs/screenshots/02-termos-fim.png)

*End of the document: green status, acceptance box checked and accept button enabled.*

### First run and conversations

![PontoLAN welcome screen](docs/screenshots/03-onboarding.png)

*Onboarding: create this machine's profile or import a JSON backup of the address book and contacts.*

![Conversation with the pharmacy open](docs/screenshots/04-conversas.png)

*Conversation with history, sent/received bubbles, PDF file with progress and read status.*

### Address book, calls and search

![IP address book with latency diagnostics](docs/screenshots/05-agenda.png)

*Address book: name, IP, MAC, online state and diagnostics test with latency — plus a direct "Discover on network" button.*

![Call history with missed calls](docs/screenshots/06-chamadas.png)

*Voice and video call history, with missed-call filter and actions to call or open the chat.*

![Search across conversation history](docs/screenshots/07-busca.png)

*Global search (`Ctrl+K`): searches every conversation, not only the open one.*

### Settings

![Settings — Account tab](docs/screenshots/08-ajustes-conta.png)

*Account: machine name, profile photo, identity fingerprint, theme and accent color.*

![Settings — Privacy and Network tab](docs/screenshots/09-ajustes-privacidade.png)

*Privacy and Network: invisible mode, auto-reply, remote access password, antivirus protection and listening port.*

![Settings — System tab](docs/screenshots/10-ajustes-sistema.png)

*System: language selector (pt-BR, English, Español), version 0.9.20, Terms of Use/Privacy Policy and AGPL-3.0-or-later license with source link.*

### Network, groups, broadcasts and notes

![Discover on the network and search by IP](docs/screenshots/11-descobrir.png)

*Local network discovery (mDNS) and computer lookup by IP.*

![Chat groups (rooms) on the LAN](docs/screenshots/12-grupos.png)

*Chat groups: room tabs, messages from several participants and group sending.*

![Broadcast with read confirmation](docs/screenshots/13-broadcast.png)

*Broadcast: recipient selection, bulk sending and confirmation of who has read it.*

![Notes and reminders](docs/screenshots/14-notas.png)

*Local notes and reminders so you don't lose track of the daily routine.*

### Calls and effects

![Incoming video call](docs/screenshots/15-chamada.png)

*Incoming video call on the LAN, with accept or decline options.*

![Pixel effects gallery](docs/screenshots/16-efeitos.png)

*Local pixel effects (`pixelfx`, MIT) with Portuguese search and send to conversation.*

## Features

- Text messages with local history and an **offline queue**
- **Voice messages** and **file/folder sending** (folders are zipped) with SHA-256 and progress — pending audio and files are delivered automatically when the recipient reconnects
- **Voice and video calls** P2P over the LAN (direct WebRTC, no STUN/TURN) and **group calls**
- **Call history** with missed-call counter
- **Conversation history search** across all chats (`Ctrl+K`)
- Per-machine **presence status** (available, busy, away, do not disturb)
- **Groups (rooms)**, **Broadcast** with read confirmation, and **Notes & Reminders**
- Assisted **remote access** between machines, with consent on the other side
- Local **pixel effects** (`pixelfx`, MIT license)
- **Wake-on-LAN**: power on a sleeping machine using the MAC address stored in the address book
- **Automatic updates** through GitHub Releases
- Local address book of computers by name (`farmacia`, `manutencao`, `cozinha`)
- Automatic mDNS discovery (convenience; the address book is the main path)
- **Portuguese (pt-BR), English and Spanish** interface with instant switching in Settings
- Light and dark themes, blue accent `#2563eb` by default

## How it works

| Item | Value |
| --- | --- |
| Protocol | WebSocket over TCP |
| Port | `47800/TCP` (fixed) |
| Discovery | IP address book + mDNS `_pontolan._tcp.local.` |
| Identity | Ed25519 (per-machine fingerprint, TOFU trust) |
| Session | Ephemeral X25519 + HKDF-SHA256 |
| Cipher | ChaCha20-Poly1305, fresh nonce per frame |
| Database | Local SQLite (`rusqlite`, WAL) |
| Calls | Direct WebRTC, host candidates only |

Nothing leaves the local network. There is no relay, signaling server or telemetry.

## Requirements

- Windows 10/11 64-bit (main target) or Linux with WebKitGTK (development)
- Wired local network with machines on the same subnet
- Port `47800/TCP` open on **each** machine
- Machine clocks within **10 minutes** of each other

## Install on Windows (version 0.9.20)

1. Download an installer from the release:
   - **`PontoLAN-Setup-0.9.20.exe`** (Inno Setup, recommended) — choose the language
     (pt-BR, English or Español) and read the **Terms of Use and Privacy Policy** during
     installation; acceptance is only enabled after scrolling to the end.
   - **`PontoLAN_0.9.20_x64-setup.exe`** (NSIS, also used by auto-update) or the **`.msi`**
     for companies/GPO — both include the three languages and the terms text.
2. The installer copies the app to `C:\Program Files\PontoLAN`, creates shortcuts and opens
   port `47800/TCP` and the executable in the firewall — **only** for private and domain
   networks.
3. Open the app on each machine once to create the local identity and accept the
   **Terms of Use and Privacy Policy** (also requires scrolling to the end).

## License and terms

PontoLAN is free software under the **AGPL-3.0-or-later** license (full text in
[`LICENSE`](LICENSE)). The corresponding source code is available at
**https://github.com/alefdias/pontolan** — including for anyone who received only the
installer, as described in the Terms of Use and Privacy Policy.

- **Terms of Use and Privacy Policy** (pt-BR, English, Español) in [`legal/`](legal/),
  shown on first run, in the installer and available again in **Settings → System**.
- Third-party pixel effects: [`src/lib/pixelfx/`](src/lib/pixelfx/) keeps the original
  **MIT** license notices in `LICENSE` and `NOTICE.md`.
- Security reports: see [`SECURITY.md`](SECURITY.md).
