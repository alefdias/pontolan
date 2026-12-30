# Reddit

Regras variam por subreddit. Leia as regras de autopromoção antes de postar e prefira
participar das discussões antes de divulgar.

## r/selfhosted (ou r/opensource)

**Título:** PontoLAN – P2P chat, calls and file transfer for local networks (no server, no cloud, AGPL)

**Corpo:**

I built PontoLAN for small wired LANs where devices just need to communicate without an
account or a server. It is a desktop app (Tauri/Rust/Svelte) that connects machines
directly over TCP 47800 using a signed WebSocket handshake, X25519 + ChaCha20-Poly1305
session encryption, local SQLite history and WebRTC voice/video calls.

What it does:
- text, voice messages and file/folder transfer (SHA-256) with offline queue
- groups, broadcast with read receipts, notes/reminders
- remote assistance with consent, Wake-on-LAN
- mDNS discovery (`_pontolan._tcp.local.`) plus a manual IP address book
- pt-BR, English and Spanish UI; light/dark themes
- AGPL-3.0-or-later, source and signed Windows installers on GitHub

No relay, no cloud, no telemetry, no account.

Limitations: LAN-only (same subnet), port 47800/TCP must be allowed on each machine,
local history is not encrypted at rest, and it is Windows-first (Linux is for development).

If you try it, feedback on the discovery/pairing flow and the installer would be very
welcome.

https://github.com/alefdias/pontolan

## r/InternetBrasil (ou r/brasil)

**Título:** Fiz o PontoLAN: chat P2P para rede local, sem servidor e sem nuvem (código aberto)

**Corpo:**

Oi pessoal! Criei o PontoLAN para redes locais cabeadas — farmácia, oficina, escritório,
recepção — onde os computadores só precisam conversar entre si sem depender de nuvem,
conta ou servidor central.

Ele é um app desktop feito com Tauri, Rust e Svelte. A comunicação é direta entre as
máquinas na porta 47800/TCP, com identidade Ed25519, criptografia de sessão
(X25519 + ChaCha20-Poly1305) e histórico local em SQLite. Tem mensagens de texto, áudio,
envio de arquivos e pastas, chamadas de voz e vídeo, grupos, aviso geral com confirmação
de leitura, notas, acesso remoto assistido e Wake-on-LAN. A descoberta usa mDNS
(`_pontolan._tcp.local.`) e também dá para cadastrar IPs manualmente na Agenda.

Interface em pt-BR, English e Español, temas claro e escuro. Licença AGPL-3.0-or-later,
com Termos de Uso e Política de Privacidade trilíngues. Os instaladores para Windows são
gerados no GitHub Actions.

Limitações honestas: funciona só na rede local, precisa liberar a porta 47800/TCP em cada
máquina, o histórico local não é cifrado em repouso e o alvo principal é Windows (Linux
para desenvolvimento). Feedbacks são muito bem-vindos!

Código e releases: https://github.com/alefdias/pontolan

## Dica para posts em comunidades técnicas (r/rust, r/sveltejs, r/tauri)

Foque no aspecto técnico, não em autopromoção:

**Título:** Building a LAN-only P2P chat with Tauri 2, Rust and Svelte 5

Conte o que aprendeu: handshake assinado, gerenciamento de chaves, mDNS, descoberta em
rede local, empacotamento/assinatura de instaladores, i18n reativo no Svelte 5.
Inclua um link para o código no final.
