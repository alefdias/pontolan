# PontoLAN

[![License: AGPL-3.0-or-later](https://img.shields.io/badge/license-AGPL--3.0--or--later-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.9.20-informational.svg)](https://github.com/alefdias/pontolan/releases)
[![Windows Build](https://github.com/alefdias/pontolan/actions/workflows/build-windows.yml/badge.svg)](https://github.com/alefdias/pontolan/actions/workflows/build-windows.yml)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-lightgrey.svg)](#requirements)
[![Languages](https://img.shields.io/badge/languages-pt--BR%20%7C%20English%20%7C%20Espa%C3%B1ol-success.svg)](#features)

**English** | [Português](README.pt-BR.md)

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

Shown on first use (and in the installer) in all three languages. Acceptance is only
enabled after scrolling the text to the end.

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

*Address book: name, IP, MAC, online state and diagnostics test with latency.*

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
- Per-machine **presence status** (available, busy, away, do not disturb), with automatic **busy after 5 minutes** of mouse/keyboard inactivity (configurable to 10 minutes or disabled), working even while the app is minimized
- **Groups (rooms)**, **Broadcast** with read confirmation, and **Notes & Reminders**
- Assisted **remote access** between machines, with consent on the other side
- Local **pixel effects** (`pixelfx`, MIT license) to send animations in the conversation
- **Wake-on-LAN**: power on a sleeping machine using the MAC address stored in the address book
- **Automatic updates** through GitHub Releases (no manual installer download)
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

Repeat on every machine. There is no server to configure.

## Open the port manually on Windows

If the installer cannot change the firewall (domain policy, for example), run the
following in a PowerShell **as administrator**:

```powershell
netsh advfirewall firewall add rule name="PontoLAN" dir=in action=allow protocol=TCP localport=47800 profile=domain,private
netsh advfirewall firewall add rule name="PontoLAN (app)" dir=in action=allow program="C:\Program Files\PontoLAN\pontolan.exe" enable=yes profile=domain,private
```

To remove them:

```powershell
netsh advfirewall firewall delete rule name="PontoLAN"
netsh advfirewall firewall delete rule name="PontoLAN (app)"
```

## Open the port on Linux

```bash
npm run firewall        # or: bash scripts/firewall.sh
```

The script detects `ufw` or `firewalld`, asks for `sudo` and opens only port `47800/TCP`
in the default zone/rule. See the contents in [`scripts/firewall.sh`](scripts/firewall.sh).

## Usage

1. Open **Address book** and register the machines: name + IP (MAC is optional, used by
   Wake-on-LAN). Example: `farmacia` → `192.168.1.66`.
2. Click the computer in the sidebar to connect.
3. Type and send. If the other side is offline, the message, audio or file stays
   **pending** and is delivered when it comes back.
4. Drag a file **or a folder** into the conversation to send it
   (the folder is zipped before sending).
5. Use the icons at the top of the conversation to call (voice/video), open remote access,
   notes and reminders, file gallery, conversation search or **Pixel effects**.
6. `Ctrl+K` searches the entire history; the 📞 icon opens call history; the `+`
   next to "Conversations" opens **Discover on network**, **Groups**, **Broadcast** and
   **Notes & Reminders**.
7. In **Settings → System**, change the language (pt-BR, English, Español) and check the
   **Terms of Use and Privacy Policy** at any time.

Details in [`docs/MANUAL.md`](docs/MANUAL.md) and [`docs/GUIA-RAPIDO.md`](docs/GUIA-RAPIDO.md).
Trouble? [`docs/SOLUCAO-PROBLEMAS.md`](docs/SOLUCAO-PROBLEMAS.md).

## Where data is stored

| What | Where (Windows) | Where (Linux) |
| --- | --- | --- |
| Identity and database | `%APPDATA%\pontolan\` | `~/.config/pontolan/` |
| Audio (voice messages) | `%APPDATA%\pontolan\sistema\` | `~/.config/pontolan/sistema/` |
| Received files | `Downloads\<contact>\` | `~/Downloads/<contact>/` |
| Exports | `Downloads\exportacoes\` | `~/Downloads/exportacoes/` |

Old audio files that were in `Downloads` or the temporary folder are moved
automatically to `sistema` when the app opens, and the history is updated.

Deleting the data folder **destroys the identity**: the other machine will warn that the
fingerprint changed. Confirm through another channel before continuing.

## Development

```bash
npm install
npm run dev            # frontend only (Vite on :1420)
npm run tauri dev      # full app (Rust + frontend)
npm run build          # frontend build
npm test               # JS tests (node --test): i18n, terms, license and fonts
npm run test:coverage  # JS tests with coverage thresholds (lines/branches >= 80%)
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build    # installer (nsis + msi) on Windows
```

Structure:

```
src/                     Svelte 5 frontend
  lib/i18n.js            language catalog (pt-BR, en, es)
  lib/termos.js          terms acceptance and scroll rules
  lib/components/        screens and modals
  lib/pixelfx/           pixel effects (MIT — see LICENSE and NOTICE.md)
src-tauri/src/           Rust core
  crypto.rs              identity, handshake, cipher
  protocol.rs            protocol frames
  net.rs                 connections, sessions, files, call signaling
  store.rs               SQLite
  discovery.rs           mDNS
  commands.rs            commands exposed to the frontend
legal/                   Terms of Use + Privacy Policy (pt-BR, en, es)
installer/               Inno Setup (pontolan.iss)
scripts/                 firewall.sh and capture_screenshots.py
docs/                    manual, guide, calls, security, QA and screenshots/
design/                  palette, style and reference screens
tests/                   JS tests (node --test)
```

## Large networks (50+ machines)

The address book is designed for networks with dozens of stations:

- Each computer needs a **unique name** and a **unique fixed IP**. The address book rejects
  duplicate names and IPs already used by another entry — so no two conversations are
  created for the same machine.
- Connections are **on demand**: click the computer and the app connects. There are no 50
  open connections at the same time.
- Above 6 conversations, a **filter field** appears in the sidebar to find a name by
  typing part of it.
- The "on the network" (mDNS) list has a limited height and scrolls; the address book does too.

## Automatic update

The installed app checks, on startup and every hour:

```
https://github.com/alefdias/pontolan/releases/latest/download/latest.json
```

If the published version is newer than the installed one, a **“New version available”**
banner and a native system notification appear. The download runs in the background, the
file's minisign signature is verified and the NSIS installer runs silently; PontoLAN
reopens already updated. This is independent of the Authenticode signature (which reduces
the SmartScreen warning).

`latest.json` is generated by the workflow itself on every build and published in the most
recent release:

```json
{
  "version": "0.9.20",
  "notes": "PontoLAN 0.9.20",
  "pub_date": "2026-12-30T12:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "dW50cnVzdGVkIGNvbW1lbnQ6...",
      "url": "https://github.com/alefdias/pontolan/releases/download/v0.9.20/PontoLAN_0.9.20_x64-setup.exe"
    }
  }
}
```

Required secrets in the repository (Settings → Secrets and variables → Actions):

| Secret | Value |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | contents of the `~/.tauri/pontolan.key` file |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | key password (empty if the key has no password) |
| `WIN_CERT_BASE64` / `WIN_CERT_PASSWORD` | Authenticode certificate (already in use) |

The **public** key is already in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`).
If the private key is lost, installed PCs can no longer update themselves — only by
reinstalling. If it leaks, someone can publish a malicious update: generate a new key pair
and reinstall the machines.

> Only works with the app **installed** (not the standalone `.exe`) and with internet
> access. The updater downloads Tauri's NSIS installer; the Inno Setup installer remains in
> the release for those who prefer to install manually.

## Publishing a release

The **Build Windows** workflow runs on every push to `main` and publishes the files as an
artifact. To publish a **Release** with a public download and auto-update:

```bash
# 1. bump the version in package.json, src-tauri/tauri.conf.json,
#    src-tauri/Cargo.toml, src-tauri/Cargo.lock and installer/pontolan.iss
# 2. update CHANGELOG.md
git add -A && git commit -m "chore: PontoLAN X.Y.Z"
git push origin main
```

On each push the workflow builds, checks frontend coverage (`npm run test:coverage`) and
Rust formatting/lints (`cargo fmt --check` and `cargo clippy -D warnings`), runs the tests
(`npm test` and `cargo test`), signs the
executable and the installer, generates the Inno Setup installer, the NSIS installer (used
by auto-update), `latest.json` and `SHA256SUMS.txt`, and publishes everything to
**Releases**. The tag comes from the version in `tauri.conf.json` (`v0.9.20`), so **just
bumping the version** is enough for auto-update to see the new build. If the release
already exists, the attachments are replaced.

## Known limitations

- Does not work over the internet, between different networks, or behind NAT.
- Networks with client isolation (guest Wi-Fi, hotel) block the connection.
- One connection per machine: if two are opened at the same time, one wins the race.
- No at-rest history encryption — the database is local, protected by operating system
  permissions.

## License and terms

PontoLAN is free software under the **AGPL-3.0-or-later** license (full text in
[`LICENSE`](LICENSE)). The corresponding source code is available at
**https://github.com/alefdias/pontolan** — including for anyone who received only the
installer, as described in the Terms of Use and Privacy Policy.

- **Terms of Use and Privacy Policy** (pt-BR, English, Español) in [`legal/`](legal/),
  shown on first run, in the installer and available again in **Settings → System**.
- The **Terms of Use** do not restrict the rights granted by AGPL-3.0-or-later:
  commercial use, modification and redistribution remain allowed under the license terms.
- Third-party pixel effects: [`src/lib/pixelfx/`](src/lib/pixelfx/) keeps the original
  **MIT** license notices in `LICENSE` and `NOTICE.md`.
- Security reports: see [`SECURITY.md`](SECURITY.md) for the reporting channel.
