# PontoLAN

Chat **ponto a ponto** para a rede local. Sem conta, sem senha, sem servidor e sem nuvem:
os computadores conversam **direto entre si**, pela porta **47800/TCP**.

Feito para redes cabeadas com IP fixo — farmácia, oficina, cozinha, escritório — onde
todo mundo só precisa falar com as máquinas do lado.

- Mensagens de texto com histórico local e **fila para quem está offline**
- Mensagens de **voz** (áudio) e envio de **arquivos e pastas inteiras** (a pasta vira um `.zip`) com SHA-256 e progresso — áudios e arquivos também ficam pendentes e saem sozinhos quando o destinatário conectar
- Chamadas de **voz e vídeo** P2P na LAN (WebRTC direto, sem STUN/TURN)
- **Histórico de chamadas** com contador de chamadas não atendidas
- **Busca no histórico** de todas as conversas (`Ctrl+K`)
- **Status de presença** por máquina (disponível, ocupado, ausente, não perturbe)
- **Wake-on-LAN**: liga uma máquina desligada pelo MAC cadastrado na agenda
- **Atualização automática** pelo GitHub Releases (sem baixar instalador na mão)
- Agenda local de computadores por nome (`farmacia`, `manutencao`, `cozinha`)
- Descoberta automática por mDNS (conveniência; a agenda é o caminho principal)
- Interface em português, tema escuro, acento verde `#0dbd8b`

## Como funciona

| Item | Valor |
| --- | --- |
| Protocolo | WebSocket sobre TCP |
| Porta | `47800/TCP` (fixa) |
| Descoberta | agenda de IPs + mDNS `_cais._tcp.local.` |
| Identidade | Ed25519 (fingerprint por máquina, confiança TOFU) |
| Sessão | X25519 efêmero + HKDF-SHA256 |
| Cifra | ChaCha20-Poly1305, nonce novo a cada frame |
| Banco | SQLite local (`rusqlite`, WAL) |
| Chamadas | WebRTC direto, candidatos de host apenas |

Nada sai da rede local. Não existe relay, servidor de sinalização nem telemetria.

## Requisitos

- Windows 10/11 64 bits (alvo principal) ou Linux com WebKitGTK (desenvolvimento)
- Rede local cabeada, com as máquinas na mesma sub-rede
- Porta `47800/TCP` liberada em **cada** máquina
- Relógios das máquinas com diferença menor que **10 minutos**

## Instalação no Windows

1. Rode `PontoLAN-Setup-0.3.0.exe` (ou `PontoLAN_0.3.0_x64-setup.exe`).
2. O instalador copia o app para `Arquivos de Programas\Cais Messenger`, cria atalhos e
   libera a porta `47800/TCP` e o executável no firewall — **apenas** para redes
   privadas e de domínio.
3. Abra o app em cada máquina, uma vez, para gerar a identidade local.

Repita em todas as máquinas. Não há servidor para configurar.

## Liberar a porta manualmente no Windows

Se o instalador não puder mexer no firewall (política de domínio, por exemplo), rode em
um PowerShell **como administrador**:

```powershell
netsh advfirewall firewall add rule name="Cais Messenger" dir=in action=allow protocol=TCP localport=47800 profile=domain,private
netsh advfirewall firewall add rule name="Cais Messenger (app)" dir=in action=allow program="C:\Program Files\Cais Messenger\cais-messenger.exe" enable=yes profile=domain,private
```

Para remover:

```powershell
netsh advfirewall firewall delete rule name="Cais Messenger"
netsh advfirewall firewall delete rule name="Cais Messenger (app)"
```

## Liberar a porta no Linux

```bash
npm run firewall        # ou: bash scripts/firewall.sh
```

O script detecta `ufw` ou `firewalld`, pede `sudo` e abre apenas a porta `47800/TCP`
na zona/regra padrão. Veja o conteúdo em [`scripts/firewall.sh`](scripts/firewall.sh).

## Uso

1. Abra **Agenda** e cadastre as máquinas: nome + IP.
   Exemplo: `farmacia` → `192.168.1.66`.
2. Clique no computador na lista lateral para conectar.
3. Escreva e envie. Se o outro lado estiver offline, a mensagem, o áudio ou o arquivo
   fica **pendente** e é entregue quando ele voltar.
4. Arraste um arquivo **ou uma pasta** para dentro da conversa para enviar
   (a pasta é compactada em `.zip` antes de sair).
5. Clique no telefone (voz) ou na câmera (vídeo) no topo da conversa para ligar.
6. `Ctrl+K` busca em todo o histórico; o ícone 📞 abre o histórico de chamadas.

Detalhes em [`docs/MANUAL.md`](docs/MANUAL.md) e [`docs/GUIA-RAPIDO.md`](docs/GUIA-RAPIDO.md).
Problemas? [`docs/SOLUCAO-PROBLEMAS.md`](docs/SOLUCAO-PROBLEMAS.md).

## Onde ficam os dados

| O quê | Onde (Windows) | Onde (Linux) |
| --- | --- | --- |
| Identidade e banco | `%APPDATA%\cais-messenger\` | `~/.config/cais-messenger/` |
| Áudios (mensagens de voz) | `%APPDATA%\cais-messenger\sistema\` | `~/.config/cais-messenger/sistema/` |
| Arquivos recebidos | `Downloads\Cais Messenger\<contato>\` | `~/Downloads/Cais Messenger/<contato>/` |
| Exportações | `...\exportacoes\` | `.../exportacoes/` |

Áudios antigos que estavam em `Downloads` ou na pasta temporária são movidos
automaticamente para `sistema` ao abrir o app, e o histórico é atualizado.

Apagar a pasta de dados **destrói a identidade**: a outra máquina vai avisar que o
fingerprint mudou. Confirme por outro canal antes de continuar.

## Desenvolvimento

```bash
npm install
npm run dev            # só o frontend (Vite em :1420)
npm run tauri dev      # app completo (Rust + frontend)
npm run build          # build do frontend
npm test               # não há suíte JS; use cargo test
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build    # instalador (nsis + msi) no Windows
```

Estrutura:

```
src/                     frontend Svelte 5
src-tauri/src/           núcleo Rust
  crypto.rs              identidade, handshake, cifra
  protocol.rs            frames do protocolo
  net.rs                 conexões, sessões, arquivos, sinalização de chamada
  store.rs               SQLite
  discovery.rs           mDNS
  commands.rs            comandos expostos ao frontend
installer/               Inno Setup
scripts/firewall.sh      libera a porta no Linux
docs/                    manual, guia, chamadas, segurança, QA
design/                  paleta, estilo e telas de referência
```

## Rede grande (50+ máquinas)

A agenda foi pensada para redes com dezenas de estações:

- Cada computador precisa de um **nome único** e de um **IP fixo único**. A Agenda recusa
  nome repetido e IP já usado por outra entrada — assim não nascem duas conversas para a
  mesma máquina.
- A conexão é **sob demanda**: clique no computador e o app conecta. Não há 50 conexões
  abertas ao mesmo tempo.
- Acima de 6 conversas aparece um **campo de filtro** na lista lateral, para achar o nome
  digitando parte dele.
- A lista de "na rede" (mDNS) é limitada em altura e rola; a agenda também.

## Atualização automática

O app instalado consulta, ao abrir e a cada hora:

```
https://github.com/alefdias/pontolan/releases/latest/download/latest.json
```

Se a versão publicada for maior que a instalada, aparece uma faixa **“Nova versão
disponível”** e uma notificação nativa do sistema. O download roda em segundo plano, a assinatura minisign do arquivo é
conferida e o instalador NSIS roda em modo silencioso; o PontoLAN reabre já atualizado.
Isso é independente da assinatura Authenticode (que reduz o aviso do SmartScreen).

O `latest.json` é gerado pelo próprio workflow a cada build e publicado no release
mais recente:

```json
{
  "version": "0.3.0",
  "notes": "PontoLAN 0.3.0",
  "pub_date": "2026-12-10T23:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "signature": "dW50cnVzdGVkIGNvbW1lbnQ6...",
      "url": "https://github.com/alefdias/pontolan/releases/download/v0.3.0/PontoLAN_0.3.0_x64-setup.exe"
    }
  }
}
```

Segredos obrigatórios no repositório (Settings → Secrets and variables → Actions):

| Secret | Valor |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | conteúdo do arquivo `~/.tauri/pontolan.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | senha da chave (vazio se a chave não tiver senha) |
| `WIN_CERT_BASE64` / `WIN_CERT_PASSWORD` | certificado Authenticode (já usado) |

A chave **pública** já está em `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`).
Se a chave privada for perdida, os PCs instalados não conseguem mais se atualizar
sozinhos — só reinstalando. Se ela vazar, alguém pode publicar uma atualização
maliciosa: gere um par novo e reinstale as máquinas.

> Só funciona com o app **instalado** (não no `.exe` solto) e com internet. O updater
> baixa o instalador NSIS do Tauri; o instalador Inno Setup continua no release para
> quem prefere instalar manualmente.

## Publicar uma versão

O workflow **Build Windows** roda a cada push em `main` e publica os arquivos como
artifact. Para publicar um **Release** com download público e auto-update:

```bash
# 1. suba a versão em package.json, src-tauri/tauri.conf.json,
#    src-tauri/Cargo.toml e installer/pontolan.iss
# 2. atualize CHANGELOG.md
git add -A && git commit -m "chore: PontoLAN X.Y.Z"
git push origin main
```

Em cada push o workflow compila, roda os testes, assina o executável e o instalador,
gera o Inno Setup, o instalador NSIS (usado pelo auto-update), o `latest.json` e o
`SHA256SUMS.txt`, e publica tudo em **Releases**. A tag sai da versão do
`tauri.conf.json` (`v0.3.0`), então **basta subir a versão** para o auto-update
enxergar a nova build. Se o release já existir, os anexos são substituídos.

## Limites conhecidos

- Não funciona pela internet, entre redes diferentes ou atrás de NAT.
- Redes com isolamento de cliente (Wi-Fi de visitantes, hotel) bloqueiam a conexão.
- Uma conexão por máquina: se duas forem abertas ao mesmo tempo, uma vence a disputa.
- Chamadas não são em grupo.
- Sem criptografia de histórico em repouso — o banco é local, protegido pelas permissões
  do sistema operacional.

## Licença

Uso interno. Consulte `SECURITY.md` para o canal de relato de falhas de segurança.
