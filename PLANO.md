# PontoLAN — Plano do projeto

Chat P2P para rede local, inspirado no **visual** do Element, **sem conta, sem servidor**
e sem nuvem. Conexão por **nome de computador** via **agenda de IPs**.
Stack: **Rust + Tauri 2 + Svelte 5 + Vite**, com **bandeja do sistema** e **SQLite**.

---

## 1. Objetivo

Computadores na mesma rede conversam diretamente entre si:

- Na instalação, o usuário define o **nome desta máquina** (ex.: `farmacia`).
- Cada máquina mantém uma **agenda**: `nome → IP:porta`
  (`farmacia → 192.168.1.66:47800`).
- Para conversar, digita/escolhe o **nome**. O app resolve o IP sozinho.
- Sem cadastro, sem login, sem servidor central, sem banco remoto.

Cenário de referência (rede cabeada, mesma faixa):

```
192.168.1.66  farmacia
192.168.1.68  manutenção
192.168.1.70  cozinha
porta 47800/TCP em todas
```

## 2. Escopo do v1

**Incluído**

- Conversa 1:1 em texto.
- **Envio de arquivos** por arrastar/soltar ou botão de anexo, com barra de progresso.
- Descoberta automática opcional (mDNS) como auto-completar da agenda.
- Conexão direta P2P por WebSocket (TCP).
- Criptografia ponta a ponta por sessão (X25519 + HKDF-SHA256 + ChaCha20-Poly1305).
- Identidade local (Ed25519) e verificação por fingerprint (TOFU).
- Histórico local em **SQLite**, sobrevive a desligar/ligar.
- Fila de saída: mensagem para máquina offline é entregue quando ela voltar.
- Status de mensagem: `pendente`, `enviado`, `entregue`.
- Indicador de digitação, presença online/offline.
- Agenda de IPs editável + exportação/importação.
- Diagnóstico de porta/firewall por contato.
- **Bandeja do sistema**: fecha a janela e continua recebendo (Windows nativo;
  Linux exige `libayatana-appindicator-gtk3-devel`).
- UI em português, tema escuro estilo Element.

**Fora do escopo do v1 (roadmap)**

- Chamadas de voz/vídeo e compartilhamento de tela (ver seção 12).
- Grupos/salas.
- P2P pela internet (NAT traversal / relay) — exigiria infraestrutura extra.
- Sincronização de histórico entre máquinas.
- Criptografia do histórico em repouso (opcional futuro).

## 3. Arquitetura

```
┌──────────────────────────┐    WebSocket direto     ┌──────────────────────────┐
│  farmacia (192.168.1.66) │  ws://ip:47800/p2p      │  cozinha (192.168.1.70)  │
│  ┌────────────────────┐  │ ◀═════════════════════▶ │  ┌────────────────────┐  │
│  │ WebView (Svelte)   │  │                         │  │ WebView (Svelte)   │  │
│  │        ↕ IPC       │  │                         │  │        ↕ IPC       │  │
│  │ Núcleo Rust        │  │                         │  │ Núcleo Rust        │  │
│  │ tokio + SQLite     │  │                         │  │ tokio + SQLite     │  │
│  └────────────────────┘  │                         │  └────────────────────┘  │
└──────────────────────────┘                         └──────────────────────────┘
```

- **Tauri** hospeda o WebView e expõe comandos/eventos para a UI (sem porta HTTP local).
- **Núcleo Rust** faz rede P2P, criptografia e persistência.
- Só a porta **47800/TCP** (P2P) fica exposta na rede.

## 4. Stack

| Camada | Escolha |
|---|---|
| App desktop | Tauri 2 (WebView do sistema) |
| Núcleo | Rust (tokio) |
| Rede | `tokio-tungstenite` (WebSocket P2P) |
| Descoberta | `mdns-sd` + `local-ip-address` |
| Cripto | `ed25519-dalek`, `x25519-dalek`, `hkdf`, `sha2`, `chacha20poly1305` |
| Banco | `rusqlite` com SQLite embutido (bundled) |
| UI | Svelte 5 + Vite |
| Bandeja | `tauri` feature `tray-icon` |

## 5. Handshake (por conexão)

1. Cada lado gera um par **X25519 efêmero** e envia `hello`:
   `{ v, peerId, nome, edPublic, ephPublic, ts, nonce, sig }`.
2. `sig` é assinatura **Ed25519** sobre o JSON canônico do hello.
3. Verifica-se a assinatura e se `peerId == SHA-256(edPublic)[0..16]`.
4. Segredo = `ECDH(efêmero_local, ephPublic_remoto)` → `HKDF-SHA256` (salt da sessão).
5. Cada lado envia `ready` cifrado para provar que a chave funciona.
6. Conexões duplicadas: vence a iniciada pelo **peerId lexicograficamente menor**.

## 6. Frames

Depois do handshake, tudo vai cifrado:

```json
{ "type": "secure", "e": { "n": "<nonce base64>", "c": "<ciphertext+tag base64>" } }
```

Conteúdo interno:

| type          | campos                          | função                       |
|---------------|---------------------------------|------------------------------|
| `ready`       | `nome`, `hora`                  | confirma handshake           |
| `msg`         | `id`, `ts`, `texto`             | mensagem de texto            |
| `ack`         | `id`                            | confirma entrega             |
| `typing`      | `on`                            | indicador de digitação       |
| `file-offer`  | `id`, `nome`, `tamanho`, `mime` | propõe envio de arquivo      |
| `file-accept` | `id`                            | aceita recebimento           |
| `file-reject` | `id`, `motivo`                  | recusa                       |
| `file-chunk`  | `id`, `seq`, `dados` (base64)   | bloco de 32 KiB              |
| `file-end`    | `id`, `sha256`                  | fim + verificação de hash    |
| `file-cancel` | `id`                            | cancelamento                 |

Controle em texto claro: `hello`, `ping`, `pong`, `bye`.

## 7. Armazenamento

```
~/.config/pontolan/      (Linux)
%APPDATA%\pontolan\      (Windows)
├── identity.json              # Ed25519 (0600)
└── pontolan.db                    # SQLite (WAL)
```

Tabelas: `settings`, `contacts`, `messages`, `outbox`.

- `messages.texto` guarda o texto; para arquivos, guarda metadados JSON
  (`nome`, `tamanho`, `caminho`, `sha256`, `status`).
- Arquivos recebidos vão para `~/Downloads/PontoLAN/<contato>/`.
- Cada máquina tem a **sua cópia**; não há sincronização central.
- Exportação de conversa em JSON para backup.

## 8. Rede e firewall

- Porta padrão **47800/TCP** (se ocupada, tenta as próximas).
- Só quem **recebe** precisa da porta aberta; quem inicia não.
- Recomendado liberar em todas para qualquer uma poder reconectar.
- Comandos no README (`firewall-cmd`, `netsh`, macOS).
- Diagnóstico integrado testa IP/porta de cada contato.

## 9. Segurança

- Identidade = chave local, não é conta.
- Primeira conexão = confiança (TOFU); fingerprint visível na UI.
- Se a chave de um contato mudar, o app alerta e pede verificação.
- Mensagens e arquivos autenticados/cifrados; GCM/Poly1305 detecta adulteração.
- Nome do arquivo é sanitizado; nada é gravado fora da pasta de downloads.

## 10. Interface

- Sidebar: identidade, agenda, conversas, descobertos na rede.
- Chat: bolhas, status, digitação, anexos com progresso.
- Modais: agenda (nome/IP/porta), configurações (nome da máquina, fingerprint).
- Tema escuro, acento verde (estilo Element), PT-BR.

## 11. Element vs PontoLAN (esclarecimento)

O repositório `element-hq` **não foi clonado nem reutilizado**. Ele serviu apenas de
referência visual. Motivos:

- Element é um **cliente Matrix**: funciona com **homeserver** (Synapse/Conduit),
  **contas** e federação. Isso contraria o requisito "sem conta, sem servidor".
- Reutilizar o código traria obrigações da licença **AGPLv3**.
- O PontoLAN é um produto diferente: P2P direto, agenda de IPs, sem servidor.

Portanto: **inspiração de UX**, não fork de código.

## 12. Chamadas de vídeo e compartilhamento de tela

**Não estão no v1.** Caminho técnico, se forem priorizadas:

- **WebRTC** no WebView (Tauri) para áudio/vídeo e `getDisplayMedia` para tela.
- **Sinalização** pelo WebSocket P2P que já existe (sem servidor novo).
- Na **LAN**, não é necessário STUN/TURN (conexão direta ICE host).
- Windows/WebView2: suporte bom a câmera, microfone e compartilhamento de tela.
- Linux/WebKitGTK: suporte irregular — principal risco dessa fase.
- Alternativa robusta: WebRTC nativo em Rust (`webrtc-rs` + GStreamer), bem mais trabalho.

Estimativa: fase própria (não cabe no v1 sem atrasar texto e arquivos).

## 13. Fases

1. Scaffold Rust + Tauri + Svelte (este documento).
2. Identidade e criptografia (testes).
3. Protocolo e validação (testes).
4. SQLite: contatos, mensagens, fila (testes).
5. Descoberta mDNS + agenda de IP.
6. Camada P2P: handshake, presença, fila, deduplicação.
7. Comandos Tauri + eventos.
8. UI Svelte estilo Element.
9. Envio de arquivos (oferta, chunks, progresso, hash).
10. Bandeja do sistema.
11. Teste de integração com dois nós reais.
12. README, firewall, workflow Windows (.exe).

## 14. Decisões registradas

- **Rust + Tauri** para gerar `.exe` nativo e leve.
- **Svelte 5 + Vite** na UI.
- **Agenda de IP** é o caminho principal; mDNS é conveniência.
- **SQLite embutido** (sem dependência externa).
- **Sem conta e sem servidor**: identidade local, mensagens só entre as pontas.
- **Mensagem offline**: fila do remetente, entregue ao reconectar.
- **Arquivo offline**: não envia; exige o destinatário online.
- **Bandeja**: habilitada no Windows; no Linux requer pacote de sistema.
