# TabNews

**Título:** PontoLAN: um chat P2P para rede local, sem servidor e sem nuvem

**Corpo:**

Criei o PontoLAN para resolver um problema bem específico: computadores em uma rede local
cabeada (farmácia, oficina, escritório, casa) que precisam trocar mensagens, arquivos e
fazer chamadas sem depender de nuvem, conta ou servidor central.

O app é desktop, feito com Tauri 2, Rust e Svelte 5. Os computadores falam diretamente
entre si pela porta 47800/TCP, usando WebSocket com handshake assinado (Ed25519),
sessão X25519 + HKDF-SHA256 e cifra ChaCha20-Poly1305. O histórico fica em SQLite local.
A descoberta na rede usa mDNS (`_pontolan._tcp.local.`), mas a Agenda de IPs continua
sendo o caminho principal.

Recursos:
- mensagens de texto e áudio, arquivos e pastas inteiras (com SHA-256 e progresso)
- chamadas de voz e vídeo ponto a ponto (WebRTC direto) e chamada em grupo
- grupos, Aviso Geral com confirmação de leitura, notas e lembretes
- acesso remoto assistido e Wake-on-LAN
- interface em pt-BR, English e Español, temas claro e escuro
- licença AGPL-3.0-or-later, Termos de Uso e Política de Privacidade trilíngues
- instaladores Windows (Inno Setup, NSIS, MSI) gerados no GitHub Actions

O que ficou de fora de propósito: nada de relay, nuvem ou telemetria. As limitações são
rede local apenas, porta 47800/TCP liberada em cada máquina, relógios com diferença
máxima de 10 minutos e histórico local sem cifra em repouso.

Código, prints e releases: https://github.com/alefdias/pontolan

Gostaria de feedback principalmente sobre a experiência de instalação e de descoberta
das máquinas na rede.

**Tags sugeridas:** `open-source`, `rust`, `tauri`, `svelte`, `p2p`, `redes`
