# Awesome lists — textos para PR

Antes de abrir cada PR, leia o `CONTRIBUTING.md` e o formato exato da lista. Algumas
listas exigem que o projeto tenha release, licença OSI e descrição em inglês. Sempre
verifique se o PontoLAN ainda não está listado.

## awesome-selfhosted

Lista: https://github.com/awesome-selfhosted/awesome-selfhosted

Categoria sugerida: **Communication - Custom communication systems** (verifique a seção
exata no momento do PR).

Entrada sugerida (seguir o formato da lista, normalmente `[Nome](url) — descrição`):

```markdown
- [PontoLAN](https://github.com/alefdias/pontolan) - Peer-to-peer LAN chat with voice/video calls, file transfer, groups and broadcast; local SQLite history, no server or cloud. (`AGPL-3.0`, Windows)
```

Observação: o PontoLAN não tem servidor central e não é uma aplicação web; se a lista
exigir acesso via navegador ou servidor, talvez não seja elegível. Confira as regras da
lista antes de enviar.

## awesome-privacy

Lista: https://github.com/Lissy93/awesome-privacy

Categoria sugerida: **Communication → Instant Messaging** (conferir estrutura atual).

Texto para a descrição do PR:

> Adds PontoLAN, an open-source (AGPL-3.0-or-later) peer-to-peer chat for local area
> networks. It requires no account, has no central server, no cloud and no telemetry,
> and keeps history in a local SQLite database. Supports text/voice messages, file and
> folder transfer, voice/video calls, groups and broadcast over the LAN.

Verifique se a lista aceita ferramentas apenas para desktop/LAN e se o formato pede
links de download e código-fonte.

## awesome-tauri

Lista: https://github.com/tauri-apps/awesome-tauri

Categoria sugerida: **Applications → Communication** ou seção equivalente.

```markdown
- [PontoLAN](https://github.com/alefdias/pontolan) - Peer-to-peer chat and calls for local networks, built with Tauri 2, Rust and Svelte 5. (`AGPL-3.0`)
```

## awesome-rust

Lista: https://github.com/rust-unofficial/awesome-rust

O PontoLAN é uma aplicação e não uma biblioteca; algumas seções aceitam aplicações, mas
confirme as regras. Se aceito, use a seção de aplicações de rede/comunicação:

```markdown
- [PontoLAN](https://github.com/alefdias/pontolan) — P2P LAN chat and calls with WebSocket, Ed25519, X25519/ChaCha20-Poly1305 and mDNS.
```

## Open-source / privacidade (outras listas)

- **awesome-opensource-apps** — verificar seção de comunicação/desktop.
- **awesome-local-first** — bom encaixe conceitual se a lista existir e aceitar PRs.
- Listas brasileiras de open source: procure a seção de comunicação/ferramentas de rede.

## Descrição padrão para o corpo do PR

> Hi! I'd like to suggest PontoLAN, an AGPL-3.0-or-later desktop app for local area
> networks. It provides peer-to-peer chat, voice/video calls, file/folder transfer,
> groups, broadcast and remote assistance without any server, account, cloud or
> telemetry. Communication is direct over TCP 47800 with Ed25519 identity and
> X25519/ChaCha20-Poly1305 session encryption; discovery uses mDNS
> (`_pontolan._tcp.local.`) and a manual IP address book.
>
> - Source: https://github.com/alefdias/pontolan
> - Releases (Windows installers, pt-BR/EN/ES): https://github.com/alefdias/pontolan/releases
> - License: AGPL-3.0-or-later
> - Screenshots and full feature list are in the README.
>
> I've added it under <section> following the existing format. Happy to adjust anything
> if it doesn't fit the list's criteria. Thanks!

## Checklist antes de abrir o PR

- [ ] Li o `CONTRIBUTING.md` da lista.
- [ ] A entrada segue a ordem alfabética e o formato exato.
- [ ] O link aponta para o repositório/release correto.
- [ ] A licença está declarada (AGPL-3.0-or-later).
- [ ] O projeto não está duplicado na lista.
- [ ] O PR tem título curto, por exemplo: `Add PontoLAN to Communication`.
