# Show HN

**Título:** Show HN: PontoLAN – P2P chat and calls for local networks, no server

**URL:** https://github.com/alefdias/pontolan

**Texto:**

Hi HN, I built PontoLAN for small wired LANs (pharmacies, workshops, offices, home labs)
where machines just need to talk to each other without an account, cloud or server.

It is a desktop app (Tauri + Rust + Svelte) that talks directly over WebSocket on TCP
47800, with Ed25519 identity, X25519 + ChaCha20-Poly1305 session encryption, local SQLite
history, WebRTC voice/video calls (host candidates only), file/folder transfer with
SHA-256, groups, broadcast with read receipts, notes, remote assistance and Wake-on-LAN.
Discovery uses mDNS (`_pontolan._tcp.local.`) plus a manual IP address book.

Everything stays on the LAN: no relay, no central server, no telemetry. It ships under
AGPL-3.0-or-later, with Terms of Use/Privacy Policy in pt-BR, English and Spanish, and
Windows installers (Inno Setup, NSIS, MSI) built in GitHub Actions.

A few honest limitations: it is LAN-only, requires port 47800/TCP open on each machine,
assumes reasonably synchronized clocks (10 min tolerance), and the local history is not
encrypted at rest.

Happy to answer questions about the protocol, crypto, Tauri packaging or the LAN
discovery/pairing model.

**Primeiro comentário (autor):**

Source and releases: https://github.com/alefdias/pontolan

Some implementation details if anyone is curious:
- Protocol: custom JSON over WebSocket, with a signed `hello` carrying the Ed25519 public
  key and an ephemeral X25519 key; session keys derived with HKDF-SHA256.
- Crypto: ChaCha20-Poly1305 with a fresh nonce per frame.
- mDNS via `mdns-sd`, plus a UDP broadcast fallback on port 47801.
- UI: Svelte 5, i18n for pt-BR/en/es, light/dark themes.
