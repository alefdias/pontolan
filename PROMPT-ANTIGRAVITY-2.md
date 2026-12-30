# Prompt para o Antigravity — rodada 2

Copie o bloco abaixo e cole no Antigravity, com a pasta `/home/alef/PontoLAN`
aberta como workspace (atenção ao espaço no caminho).

A rodada 1 (ícone, paleta, manual, QA, instalador, CI) foi entregue. Esta rodada
**não repete** aquilo: corrige um erro no instalador, prepara assinatura, e produz
documentação de apoio.

---

## Contexto

**PontoLAN**: chat P2P de rede local, sem conta e sem servidor.
Stack: **Rust + Tauri 2 + Svelte 5**. Alvo: **Windows `.exe`**, rede cabeada,
IPs fixos, porta **47800/TCP**. Interface em português, tema escuro, acento verde.

O outro agente está escrevendo agora `src/` e `src-tauri/`. **Não toque neles.**

## Regras obrigatórias

- Trabalhe **APENAS** dentro de: `installer/`, `docs/`, `design/`, `site/`
  e `.github/workflows/build-windows.yml`.
- **NÃO** altere: `src/`, `src-tauri/`, `package.json`, `vite.config.js`,
  `svelte.config.js`, `index.html`, `PLANO.md`, `README.md`, `scripts/`,
  `PROMPT-ANTIGRAVITY*.md`.
- **NÃO** rode `npm`, `npx`, `cargo`, `tauri`, nem qualquer build.
  Há compilação em andamento (`node_modules` e `target` travariam).
- **NÃO** crie `package.json`, `Cargo.toml`, `tauri.conf.json` nem lockfiles.
- Textos em **PT-BR**, tom direto, sem jargão.
- Produto: **PontoLAN**; binário: `pontolan.exe`.

---

## Tarefa 1 — Corrigir o instalador (bug real)

Em `installer/pontolan.iss` o caminho do executável está errado. No Tauri 2 o binário
sai de `src-tauri/target/release/`, não de `target/release/`.

Ajuste em `[Files]`:

```
Source: "..\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
```

No mesmo arquivo:

1. `#define MyAppVersion "0.1.0"` — alinhar com `version` do `src-tauri/Cargo.toml`
   (apenas leia esse arquivo; não edite).
2. Adicionar `CloseApplications=yes` e `RestartApplications=no` em `[Setup]`.
3. Na regra de firewall, restringir aos perfis de rede local:
   `... protocol=TCP localport=47800 profile=domain,private`
   (evita abrir a porta em rede pública).
4. Na desinstalação, remover a regra **e** não falhar se ela não existir
   (`Flags: runhidden waituntilterminated` já basta; não use `Abort`).
5. Garantir que `OutputDir=..\dist-installer` continua igual.

Se `installer/LEIA-ME-ANTES.txt` ou `LEIA-ME-DEPOIS.txt` citarem caminho de build
errado, corrija.

## Tarefa 2 — Assinatura de código (preparar, não executar)

Criar `installer/ASSINATURA.md` explicando, em PT-BR:

- Por que o Windows mostra "editor desconhecido" (SmartScreen) e que isso **não**
  indica vírus.
- Opções reais de certificado:
  - **OV/EV Code Signing** (compra anual, token físico ou HSM em nuvem);
  - **Azure Trusted Signing** (assinatura por serviço, exige histórico
    verificável da empresa);
  - **Sem certificado**: distribuir assim mesmo, avisando o usuário.
- Que o repositório **nunca** guarda senha nem `.pfx`.

Criar `installer/assinar.ps1` que:

- recebe `-Pfx <caminho> -Senha <senha> -Arquivo <caminho.exe>`;
- usa `signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256`;
- falha com mensagem clara se `signtool` não existir;
- **não** grava a senha em arquivo nem em log.

## Tarefa 3 — CI: assinatura opcional + checksums

Editar `.github/workflows/build-windows.yml`:

1. Ler o certificado de secrets **sem quebrar o build quando não existir**:

```yaml
      - name: Assinar executáveis (opcional)
        if: env.WIN_CERT_BASE64 != ''
        env:
          WIN_CERT_BASE64: ${{ secrets.WIN_CERT_BASE64 }}
          WIN_CERT_PASSWORD: ${{ secrets.WIN_CERT_PASSWORD }}
        shell: pwsh
        run: |
          $pfx = Join-Path $env:RUNNER_TEMP 'cert.pfx'
          [IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WIN_CERT_BASE64))
          ./installer/assinar.ps1 -Pfx $pfx -Senha $env:WIN_CERT_PASSWORD -Arquivo src-tauri/target/release/pontolan.exe
```

2. Gerar `dist-installer/SHA256SUMS.txt` com `Get-FileHash` dos `.exe` gerados.
3. Subir `SHA256SUMS.txt` junto no artifact.
4. Não publicar release, não inventar secrets.

## Tarefa 4 — Telas de referência visual — `design/telas/`

Cinco arquivos **SVG ou HTML estático** (sem framework, sem importar `src/`),
1920×1080 ou 1280×800:

1. `01-vazio.svg` — sidebar + estado vazio do chat.
2. `02-conversa.svg` — conversa com bolhas enviadas/recebidas, status, horário.
3. `03-arquivo.svg` — mensagem de arquivo com barra de progresso + oferta recebida.
4. `04-agenda.svg` — modal de agenda com 3 máquinas
   (`farmacia 192.168.1.66`, `manutenção 192.168.1.68`, `cozinha 192.168.1.70`).
5. `05-ajustes.svg` — modal de ajustes com nome, porta, fingerprint.

Usar **exatamente** a paleta de `design/paleta.md` e o verde `#0dbd8b`.
Criar `design/ESTILO.md` com: escala de espaçamento, tamanhos de fonte, raios de
borda, estados (hover, foco, desabilitado), altura mínima de botão (32px) e
contraste mínimo 4.5:1. Isso serve de referência para conferir a UI real.

## Tarefa 5 — `docs/SEGURANCA.md`

Explicação leiga, 1–2 páginas:

- o que é cifrado (mensagens e arquivos em trânsito) e o que **não** é
  (histórico no disco fica legível para quem tem acesso à máquina);
- o que é o **fingerprint** e o que significa TOFU (confiança na primeira conexão);
- o que fazer se o fingerprint de uma máquina mudar;
- por que não existe senha nem conta, e o que isso implica;
- que o app **não** protege contra máquina comprometida nem contra rede hostil;
- recomendação: usar em rede cabeada confiável, manter Windows atualizado;
- nota curta de LGPD: dados ficam só nas máquinas, sem nuvem.

## Tarefa 6 — `docs/GUIA-RAPIDO.md`

Uma página A4 imprimível para quem vai instalar nas 3 máquinas:

1. instalar o `.exe` (aceitar o aviso do Windows);
2. abrir e definir o nome da máquina;
3. preencher a agenda (tabela em branco para escrever os IPs);
4. testar com o botão **Testar**;
5. enviar a primeira mensagem;
6. o que fazer se não conectar (checklist de 4 itens: IP, porta, firewall, app aberto).

## Tarefa 7 — `docs/RELEASE.md` e `CHANGELOG.md`

- `docs/RELEASE.md`: versionamento semver, checklist antes de publicar
  (build limpo, teste em 2 máquinas, checksums, atualizar CHANGELOG), como gerar
  `.exe` e instalador, onde guardar os artifacts, como voltar atrás.
- `CHANGELOG.md` na raiz, formato Keep a Changelog, com a versão `0.1.0`
  (texto, arquivos, agenda, bandeja no Windows).

## Tarefa 8 — `docs/ROADMAP.md`

Curto e honesto:

- **v1.1** — notificações nativas, som, busca no histórico, backup/restauração.
- **v1.2** — chamadas de voz/vídeo e compartilhamento de tela via WebRTC
  (sinalização pelo WebSocket existente; risco: WebViewGTK no Linux).
- **v2** — grupos, transferência retomável, P2P fora da LAN (exigiria relay).
- Deixar claro o que **não** entra: conta, nuvem, servidor central.

## Tarefa 9 — `docs/ATALHOS.md` (especificação, não código)

Especificar para o agente de código implementar:

- `Enter` envia, `Shift+Enter` quebra linha;
- `Esc` fecha modal;
- `Ctrl+N` foca o campo de nova conversa;
- `Ctrl+K` abre a agenda;
- `Ctrl+,` abre ajustes;
- foco visível em todos os controles, ordem de tabulação lógica,
  `aria-label` em botões de ícone, contraste mínimo 4.5:1.

Marcar claramente: **"especificação — a implementação é do outro agente"**.

## Critério de aceite

- Nenhum arquivo de `src/`, `src-tauri/` ou configuração do app alterado.
- Nenhum build executado.
- Instalador aponta para `src-tauri\target\release\`.
- Documentos em PT-BR correto e sem promessa que o app não cumpre.
- No final, listar os arquivos criados/alterados.
