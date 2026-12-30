# Redes sociais e post técnico

## Post curto para X / Mastodon / LinkedIn

> Conheça o **PontoLAN**: chat ponto a ponto para rede local, sem conta, sem servidor e
> sem nuvem. Mensagens, áudio, arquivos, chamadas de voz/vídeo, grupos e aviso geral —
> tudo direto entre os computadores da LAN.
>
> Software livre sob AGPL-3.0-or-later, com instaladores para Windows e interface em
> pt-BR, English e Español.
>
> Código e releases: https://github.com/alefdias/pontolan
>
> #opensource #rust #tauri #svelte #privacidade #redelocal

## LinkedIn (versão mais longa)

> Apresento o **PontoLAN**, um aplicativo de mensagens ponto a ponto para redes locais
> que desenvolvi com Tauri, Rust e Svelte.
>
> A ideia é simples: computadores na mesma rede cabeadas (farmácia, oficina, escritório,
> recepção) conversam diretamente entre si, sem servidor central, sem nuvem e sem conta.
> Cada máquina tem identidade criptográfica própria (Ed25519), as sessões usam X25519 +
> ChaCha20-Poly1305 e o histórico fica em SQLite local.
>
> Recursos: texto e áudio, envio de arquivos e pastas, chamadas de voz e vídeo, grupos,
> Aviso Geral com confirmação de leitura, notas, acesso remoto assistido e Wake-on-LAN.
> Interface em pt-BR, English e Español, com temas claro e escuro.
>
> É software livre sob AGPL-3.0-or-later. Código, prints e instaladores:
> https://github.com/alefdias/pontolan
>
> #softwarelivre #opensource #rust #tauri #svelte #seguranca #redes

## Roteiro de post técnico (Dev.to / Medium / blog)

**Título:** Como construí um chat P2P para rede local com Tauri 2, Rust e Svelte 5

1. **O problema:** comunicação interna em LAN sem nuvem, conta ou servidor central.
2. **Arquitetura:** app desktop Tauri + backend Rust + frontend Svelte; WebSocket em TCP
   47800; SQLite local.
3. **Identidade e handshake:** Ed25519, X25519 efêmero, HKDF-SHA256, ChaCha20-Poly1305,
   proteção contra replay e relógio com tolerância.
4. **Descoberta:** mDNS `_pontolan._tcp.local.` + fallback UDP broadcast + Agenda de IPs.
5. **Transferência de arquivos:** oferta/aceite, progresso, SHA-256, pasta zipada,
   fila offline e migração de áudios.
6. **Chamadas:** WebRTC direto com candidatos de host, sem STUN/TURN.
7. **Empacotamento:** instaladores Inno Setup, NSIS e MSI trilíngues, assinatura de código
   e GitHub Actions.
8. **Licença e privacidade:** AGPL-3.0-or-later, termos trilíngues com rolagem obrigatória
   e oferta de código-fonte.
9. **Lições aprendidas e limitações:** dependência de relógio sincronizado, multicast
   bloqueado em algumas redes, histórico local sem cifra em repouso.
10. **Convite:** link para o repositório, releases e issues abertas.

## Vídeo curto (15–30s) para redes sociais

1. Tela inicial do PontoLAN com o nome da máquina.
2. Abrir a Agenda e clicar em **Descobrir na rede**.
3. Mostrar duas máquinas conversando e um arquivo sendo enviado.
4. Mostrar uma chamada de voz/vídeo recebida.
5. Fechar com a frase: *"Sem nuvem, sem conta, sem servidor. Código aberto no GitHub."*
   e o endereço do repositório.
