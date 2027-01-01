# PontoLAN

[![Licença: AGPL-3.0-or-later](https://img.shields.io/badge/licen%C3%A7a-AGPL--3.0--or--later-blue.svg)](LICENSE)
[![Versão](https://img.shields.io/badge/vers%C3%A3o-0.9.20-informational.svg)](https://github.com/alefdias/pontolan/releases)
[![Build Windows](https://github.com/alefdias/pontolan/actions/workflows/build-windows.yml/badge.svg)](https://github.com/alefdias/pontolan/actions/workflows/build-windows.yml)
[![Plataformas](https://img.shields.io/badge/plataformas-Windows%20%7C%20Linux-lightgrey.svg)](#requisitos)
[![Idiomas](https://img.shields.io/badge/idiomas-pt--BR%20%7C%20English%20%7C%20Espa%C3%B1ol-success.svg)](#recursos)

**Português** | [English](README.md)

Chat **ponto a ponto** para a rede local. Sem conta, sem senha, sem servidor e sem nuvem:
os computadores conversam **direto entre si**, pela porta **47800/TCP**.

Feito para redes cabeadas com IP fixo — farmácia, oficina, cozinha, escritório — onde
todo mundo só precisa falar com as máquinas do lado.

> ⭐ **Gostou do PontoLAN?** Deixe uma estrela no GitHub e compartilhe com quem precisa
> de um chat privado na rede local. Isso ajuda o projeto a aparecer para mais pessoas.

## Telas do aplicativo

Os prints abaixo são reais, capturados do aplicativo em execução (tema claro, pt-BR) pelo
script [`scripts/capture_screenshots.py`](scripts/capture_screenshots.py). Para regerar:

```bash
npm run build
python3 scripts/capture_screenshots.py
```

### Termos de Uso e Política de Privacidade

Exibidos no primeiro uso (e no instalador) nos três idiomas. O aceite só é liberado depois
de rolar o texto até o fim.

![Termos de Uso e Política de Privacidade — início do texto](docs/screenshots/01-termos.png)

*Início do documento: o status de rolagem indica que ainda falta ler e o aceite fica bloqueado.*

![Termos de Uso e Política de Privacidade — fim do texto com aceite liberado](docs/screenshots/02-termos-fim.png)

*Fim do documento: status verde, caixa de aceite marcada e botão de aceite habilitado.*

### Primeiro uso e conversas

![Tela de boas-vindas do PontoLAN](docs/screenshots/03-onboarding.png)

*Onboarding: criar o perfil desta máquina ou importar um backup JSON da agenda e contatos.*

![Conversa com a farmácia aberta](docs/screenshots/04-conversas.png)

*Conversa com histórico, bolhas enviadas/recebidas, arquivo PDF com progresso e status de leitura.*

### Agenda, chamadas e busca

![Agenda de IPs com diagnóstico de latência](docs/screenshots/05-agenda.png)

*Agenda de computadores: nome, IP, MAC, estado online e teste de diagnóstico com latência.*

![Histórico de chamadas com chamadas perdidas](docs/screenshots/06-chamadas.png)

*Histórico de chamadas de voz e vídeo, com filtro de não atendidas e ações para ligar ou abrir a conversa.*

![Busca no histórico de todas as conversas](docs/screenshots/07-busca.png)

*Busca global (`Ctrl+K`): procura em todas as conversas, não só na conversa aberta.*

### Configurações

![Configurações — aba Conta](docs/screenshots/08-ajustes-conta.png)

*Conta: nome desta máquina, foto de perfil, fingerprint da identidade, tema e cor de destaque.*

![Configurações — aba Privacidade e Rede](docs/screenshots/09-ajustes-privacidade.png)

*Privacidade e Rede: modo invisível, resposta automática, senha de acesso remoto, proteção antivírus e porta de escuta.*

![Configurações — aba Sistema](docs/screenshots/10-ajustes-sistema.png)

*Sistema: seletor de idioma (pt-BR, English, Español), versão 0.9.20, Termos de Uso/Política de Privacidade e licença AGPL-3.0-or-later com link do código-fonte.*

### Rede, grupos, avisos e notas

![Descobrir na rede e buscar por IP](docs/screenshots/11-descobrir.png)

*Descoberta na rede local (mDNS) e busca de computador por IP.*

![Grupos de chat (salas) na LAN](docs/screenshots/12-grupos.png)

*Grupos de chat: abas por sala, mensagens de vários participantes e envio para o grupo.*

![Aviso Geral (Broadcast) com confirmação de leitura](docs/screenshots/13-broadcast.png)

*Aviso Geral: seleção de destinatários, envio em massa e confirmação de quem já leu.*

![Notas e lembretes](docs/screenshots/14-notas.png)

*Notas salvas e lembretes locais para não perder o fio da rotina.*

### Chamada e efeitos

![Chamada de vídeo recebida](docs/screenshots/15-chamada.png)

*Chamada de vídeo recebida na LAN, com opções de atender ou recusar.*

![Galeria de efeitos pixel](docs/screenshots/16-efeitos.png)

*Efeitos pixel locais (`pixelfx`, MIT) com busca em português e envio para a conversa.*

## Recursos

- Mensagens de texto com histórico local e **fila para quem está offline**
- Mensagens de **voz** (áudio) e envio de **arquivos e pastas inteiras** (a pasta vira um `.zip`) com SHA-256 e progresso — áudios e arquivos também ficam pendentes e saem sozinhos quando o destinatário conectar
- Chamadas de **voz e vídeo** P2P na LAN (WebRTC direto, sem STUN/TURN) e **chamada em grupo**
- **Histórico de chamadas** com contador de chamadas não atendidas
- **Busca no histórico** de todas as conversas (`Ctrl+K`)
- **Status de presença** por máquina (disponível, ocupado, ausente, não perturbe), com **Ocupado automático após 5 minutos** sem atividade de mouse/teclado (configurável para 10 minutos ou desativado), funcionando mesmo com o aplicativo minimizado
- **Grupos (salas)**, **Aviso Geral (Broadcast)** com confirmação de leitura e **Notas & Lembretes**
- **Acesso remoto** assistido entre máquinas, com aceite do outro lado
- **Efeitos pixel** locais (`pixelfx`, licença MIT) para enviar animações na conversa
- **Wake-on-LAN**: liga uma máquina desligada pelo MAC cadastrado na agenda
- **Atualização automática** pelo GitHub Releases (sem baixar instalador na mão)
- Agenda local de computadores por nome (`farmacia`, `manutencao`, `cozinha`)
- Descoberta automática por mDNS (conveniência; a agenda é o caminho principal)
- Interface em **português (pt-BR), English e Español** com troca imediata nas Configurações
- Temas claro e escuro, com acento azul `#2563eb` por padrão

## Como funciona

| Item | Valor |
| --- | --- |
| Protocolo | WebSocket sobre TCP |
| Porta | `47800/TCP` (fixa) |
| Descoberta | agenda de IPs + mDNS `_pontolan._tcp.local.` |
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

## Instalação no Windows (versão 0.9.20)

1. Baixe um dos instaladores do release:
   - **`PontoLAN-Setup-0.9.20.exe`** (Inno Setup, recomendado) — escolha o idioma
     (pt-BR, English ou Español) e leia **Termos de Uso e Política de Privacidade** na
     própria instalação; o aceite só é liberado depois de rolar o texto até o fim.
   - **`PontoLAN_0.9.20_x64-setup.exe`** (NSIS, usado também pela atualização automática)
     ou o **`.msi`** para empresas/GPO — ambos com os três idiomas e o texto dos termos.
2. O instalador copia o app para `C:\Program Files\PontoLAN`, cria atalhos e libera a
   porta `47800/TCP` e o executável no firewall — **apenas** para redes privadas e de
   domínio.
3. Abra o app em cada máquina, uma vez, para gerar a identidade local e aceitar os
   **Termos de Uso e Política de Privacidade** (também com rolagem obrigatória até o fim).

Repita em todas as máquinas. Não há servidor para configurar.

## Liberar a porta manualmente no Windows

Se o instalador não puder mexer no firewall (política de domínio, por exemplo), rode em
um PowerShell **como administrador**:

```powershell
netsh advfirewall firewall add rule name="PontoLAN" dir=in action=allow protocol=TCP localport=47800 profile=domain,private
netsh advfirewall firewall add rule name="PontoLAN (app)" dir=in action=allow program="C:\Program Files\PontoLAN\pontolan.exe" enable=yes profile=domain,private
```

Para remover:

```powershell
netsh advfirewall firewall delete rule name="PontoLAN"
netsh advfirewall firewall delete rule name="PontoLAN (app)"
```

## Liberar a porta no Linux

```bash
npm run firewall        # ou: bash scripts/firewall.sh
```

O script detecta `ufw` ou `firewalld`, pede `sudo` e abre apenas a porta `47800/TCP`
na zona/regra padrão. Veja o conteúdo em [`scripts/firewall.sh`](scripts/firewall.sh).

## Uso

1. Abra **Agenda** e cadastre as máquinas: nome + IP (o MAC é opcional, usado pelo
   Wake-on-LAN). Exemplo: `farmacia` → `192.168.1.66`.
2. Clique no computador na lista lateral para conectar.
3. Escreva e envie. Se o outro lado estiver offline, a mensagem, o áudio ou o arquivo
   fica **pendente** e é entregue quando ele voltar.
4. Arraste um arquivo **ou uma pasta** para dentro da conversa para enviar
   (a pasta é compactada em `.zip` antes de sair).
5. Use os ícones do topo da conversa para ligar (voz/vídeo), abrir acesso remoto,
   notas e lembretes, galeria de arquivos, busca na conversa ou **Efeitos pixel**.
6. `Ctrl+K` busca em todo o histórico; o ícone 📞 abre o histórico de chamadas; o `+`
   ao lado de "Conversas" abre **Descobrir na rede**, **Grupos**, **Aviso Geral** e
   **Notas & Lembretes**.
7. Em **Ajustes → Sistema** troque o idioma (pt-BR, English, Español) e consulte os
   **Termos de Uso e Política de Privacidade** a qualquer momento.

Detalhes em [`docs/MANUAL.pt-BR.md`](docs/MANUAL.pt-BR.md) e [`docs/GUIA-RAPIDO.pt-BR.md`](docs/GUIA-RAPIDO.pt-BR.md).
Problemas? [`docs/SOLUCAO-PROBLEMAS.pt-BR.md`](docs/SOLUCAO-PROBLEMAS.pt-BR.md).

## Onde ficam os dados

| O quê | Onde (Windows) | Onde (Linux) |
| --- | --- | --- |
| Identidade e banco | `%APPDATA%\pontolan\` | `~/.config/pontolan/` |
| Áudios (mensagens de voz) | `%APPDATA%\pontolan\sistema\` | `~/.config/pontolan/sistema/` |
| Arquivos recebidos | `Downloads\<contato>\` | `~/Downloads/<contato>/` |
| Exportações | `Downloads\exportacoes\` | `~/Downloads/exportacoes/` |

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
npm test               # testes JS (node --test): i18n, termos, licença e fontes
npm run test:coverage  # testes JS com cobertura mínima (linhas/branches >= 80%)
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build    # instalador (nsis + msi) no Windows
```

Estrutura:

```
src/                     frontend Svelte 5
  lib/i18n.js            catálogo de idiomas (pt-BR, en, es)
  lib/termos.js          regras de aceite e rolagem dos termos
  lib/components/        telas e modais
  lib/pixelfx/           efeitos pixel (MIT — veja LICENSE e NOTICE.md)
src-tauri/src/           núcleo Rust
  crypto.rs              identidade, handshake, cifra
  protocol.rs            frames do protocolo
  net.rs                 conexões, sessões, arquivos, sinalização de chamada
  store.rs               SQLite
  discovery.rs           mDNS
  commands.rs            comandos expostos ao frontend
legal/                   Termos de Uso + Política de Privacidade (pt-BR, en, es)
installer/               Inno Setup (pontolan.iss)
scripts/                 firewall.sh e capture_screenshots.py
docs/                    manual, guia, chamadas, segurança, QA e screenshots/
design/                  paleta, estilo e telas de referência
tests/                   testes JS (node --test)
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
#    src-tauri/Cargo.toml, src-tauri/Cargo.lock e installer/pontolan.iss
# 2. atualize CHANGELOG.md
git add -A && git commit -m "chore: PontoLAN X.Y.Z"
git push origin main
```

Em cada push o workflow compila, verifica a cobertura do frontend (`npm run test:coverage`)
e a formatação/lints do Rust (`cargo fmt --check` e `cargo clippy -D warnings`), roda os
testes (`npm test` e `cargo test`), assina o
executável e o instalador, gera o Inno Setup, o instalador NSIS (usado pelo auto-update),
o `latest.json` e o `SHA256SUMS.txt`, e publica tudo em **Releases**. A tag sai da versão
do `tauri.conf.json` (`v0.9.20`), então **basta subir a versão** para o auto-update
enxergar a nova build. Se o release já existir, os anexos são substituídos.

## Limites conhecidos

- Não funciona pela internet, entre redes diferentes ou atrás de NAT.
- Redes com isolamento de cliente (Wi-Fi de visitantes, hotel) bloqueiam a conexão.
- Uma conexão por máquina: se duas forem abertas ao mesmo tempo, uma vence a disputa.
- Sem criptografia de histórico em repouso — o banco é local, protegido pelas permissões
  do sistema operacional.

## Licença e termos

O PontoLAN é software livre sob a licença **AGPL-3.0-or-later** (texto integral em
[`LICENSE`](LICENSE)). O código-fonte correspondente está disponível em
**https://github.com/alefdias/pontolan** — inclusive para quem recebeu apenas o instalador,
conforme a oferta descrita nos **Termos de Uso e Política de Privacidade**.

- **Termos de Uso e Política de Privacidade** (pt-BR, English, Español) em [`legal/`](legal/),
  exibidos no primeiro uso do app, no instalador e reabríveis em **Ajustes → Sistema**.
- Os **Termos de Uso** não restringem os direitos garantidos pela AGPL-3.0-or-later:
  uso comercial, modificação e redistribuição continuam permitidos nos termos da licença.
- Efeitos pixel de terceiros: [`src/lib/pixelfx/`](src/lib/pixelfx/) mantém os avisos
  originais da licença **MIT** em `LICENSE` e `NOTICE.md`.
- Falhas de segurança: consulte [`SECURITY.md`](SECURITY.md) para o canal de relato.
