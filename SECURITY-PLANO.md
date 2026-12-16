# Plano de correção de segurança — PontoLAN

**Criado em:** 13/12/2026
**Status:** ⏸️ **adiado por decisão do dono do projeto (sistema em beta). Nada foi alterado.**
**Documento de achados:** [`SECURITY-REPORT.md`](./SECURITY-REPORT.md) (evidências, arquivo:linha, resultados das ferramentas).

Este arquivo é o "como fazer". Ele existe para que a correção possa ser retomada depois, sem depender do histórico do chat.

---

## 0. Como usar

- Trabalhe **uma fase por vez**, na ordem das seções 4 a 12.
- Cada fase tem: objetivo, mudanças, testes e critério de conclusão.
- Não misture a Fase 0 (configuração no GitHub) com mudanças de código no mesmo commit.
- Antes de começar qualquer fase de código: `git status` — existem alterações não commitadas de outra sessão (`src-tauri/gen/schemas/capabilities.json`, `DescobrirModal.svelte`, `GruposModal.svelte`, `NotasModal.svelte`). **Não sobrescrever.**

---

## 1. Estado atual (verificado em 13/12/2026)

Código:

- Versão 0.8.6, 35 testes Rust verdes, release publicada com `latest.json`.
- Canal cifrado com X25519 + HKDF + ChaCha20-Poly1305; `hello` assinado com Ed25519.
- SQL 100% parametrizado (sem SQL injection).
- Nenhum segredo real no repositório (gitleaks: só falsos positivos).
- `npm audit` e Trivy: 0 vulnerabilidades.

GitHub (consultado via `gh api`, conta `alefdias`):

| Item | Estado |
|---|---|
| Colaboradores | **1** (`alefdias`, admin) |
| Proteção da `main` | **nenhuma** (`Branch not protected`) |
| Rulesets | **0** |
| Environments | **0** |
| Secrets | 4, todos em **nível de repositório** |
| `allowed_actions` | `all` |
| `sha_pinning_required` | `false` |
| Secret scanning / push protection | **desligados** |
| Dependabot security updates | **desligado** |
| Publica release | em **todo push na `main`** e em tag `v*` |

Workflow: **um único job** (`build-windows`) com `permissions: contents: write`, secrets de assinatura e publicação — tudo na mesma sala (ver M5/M6).

---

## 2. Prioridade (probabilidade × impacto)

| Ordem | Item | Precisa do quê | Prob. | Impacto | Nota |
|---|---|---|---|---|---|
| 1 | **C1** controle remoto sem consentimento | estar na LAN | altíssima | máquina inteira | 25 |
| 2 | **C2** auto-contato + auto-conexão | estar na LAN | altíssima | potencializa C1 | 20 |
| 3 | **H1** fingerprint só alerta / MITM | estar na LAN no 1º contato | alta | impersonação | 16 |
| 4 | **H2/H3** arquivos e limites | estar na LAN | alta | DoS / disco | 12 |
| 5 | **M5/M6** cadeia de publicação | conta/token/action comprometido | baixa | **frota inteira** | 10–15 |
| 6 | **M4** chave privada local | cópia do perfil/backup | média | impersonação permanente | 10 |
| 7 | **M3** banco em texto claro | acesso local/backup | média | vazamento | 9 |
| 8 | **M2** caminhos em `open_file`/`send_path` | XSS (hoje inexistente) | baixa | execução local | 8 |
| 9 | **M1** CSP | XSS futuro | baixa | potencializa M2 | 6 |
| 10 | Baixos + ferramentas | — | — | — | — |

**Leitura correta:** C1/C2 são o incêndio (alcançável hoje, sem clique). M5/M6 são o seguro contra incêndio (consequência máxima, probabilidade baixa). Corrigir M5/M6 **não** reduz a exposição da LAN.

---

## 3. Decisões pendentes (responder antes da Fase 1)

- [ ] **Acesso remoto:** manter com consentimento explícito por sessão + expiração, ou **desligar nesta fase beta**?
      *Sugestão para beta:* desligar (caminho mais rápido e seguro); reintroduzir depois com consentimento.
- [ ] **Contato desconhecido:** perguntar ("X quer conectar — Aceitar/Recusar") ou aceitar somente quem já está na agenda?
      *Sugestão:* só agenda; desconhecido aparece na aba "Descobrir" para o usuário adicionar.
- [ ] **Fingerprint mudou:** bloquear a conexão (recomendado) ou manter alerta?
- [ ] **mDNS:** manter só como sugestão visual, sem gravar contato e sem discar? *(sugestão: sim)*
- [ ] **Escopo da próxima versão:** só críticos+altos (0.8.7) ou bloco completo (0.9.0)?

---

## 4. Fase 0 — Configuração do GitHub (sem tocar em código)

**Objetivo:** tirar o "tudo na mesma sala" e colocar um portão humano. ~30 min, risco zero.

### 4.1 Conta

- [ ] Ativar 2FA/passkey em `github.com/settings/security`.
- [ ] Revisar sessões ativas (`/settings/sessions`) e tokens (`/settings/tokens`); revogar o que não usa.
- [ ] Confirmar que o token do `gh` local é o esperado.

### 4.2 Environments

- [ ] **Settings → Environments → New environment** → `build` (sem revisor).
- [ ] **New environment** → `release`:
  - [ ] **Required reviewers** → você.
  - [ ] **Não** marcar "Prevent self-review" (é o único mantenedor).
  - [ ] **Deployment branches and tags** → *Selected* → `main` e tag `v*`.
- [ ] Mover os 4 secrets para o environment `build`:
  - `TAURI_SIGNING_PRIVATE_KEY`
  - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
  - `WIN_CERT_BASE64`
  - `WIN_CERT_PASSWORD`
- [ ] Atualizar o workflow **no mesmo PR** para declarar `environment: build` (senão os secrets somem e o release quebra).

### 4.3 Regras de branch e tag

- [ ] **Settings → Rules → Rulesets → New branch ruleset** para `main`:
  - [ ] Require a pull request before merging.
  - [ ] Require status checks: `Build Windows`.
  - [ ] Block force pushes.
  - [ ] Block deletions.
- [ ] **New tag ruleset** para `v*`:
  - [ ] Restrict creations/updates/deletions a administradores.
  - [ ] Tags imutáveis (impedir mover tag existente).

> Enquanto a `main` não estiver protegida, o portão de aprovação (4.2) é contornável: basta commitar direto e esperar o próximo release.

### 4.4 Segurança do repositório (público)

- [ ] **Settings → Code security**: ligar **Secret scanning** e **Push protection**.
- [ ] Ligar **Dependabot security updates**.
- [ ] Opcional: **Settings → Actions → General → Workflow permissions** = *Read repository contents* (já está `read` por padrão; o workflow sobrescreve com `write`, o que será corrigido na Fase 5).

### 4.5 Verificação da Fase 0

```bash
gh api repos/alefdias/pontolan/environments --jq '.environments[].name'      # build, release
gh api repos/alefdias/pontolan/branches/main/protection >/dev/null && echo OK # deixa de dar 404
gh api repos/alefdias/pontolan/rulesets --jq '.[].name'
gh secret list                                                               # não deve listar os 4
gh api repos/alefdias/pontolan --jq '.security_and_analysis'
```

---

## 5. Fase 1 — C1: consentimento real para acesso remoto

**Arquivos:** `src-tauri/src/net.rs` (870-877, 1426-1460), `src-tauri/src/commands.rs` (265-268), `src/lib/components/RemoteModal.svelte`, `src/App.svelte` (715-733).
**Problema:** `remote-input` aplica mouse/teclado sem consultar nenhum estado; o "Permitir" é só UI.

### Opção rápida (recomendada para beta)

- [ ] Remover o handler `"remote-input"` e o comando `remote_input` (ou colocá-los atrás de `const ACESSO_REMOTO_ATIVO: bool = false`).
- [ ] Esconder o botão de acesso remoto na UI.
- [ ] Manter o código em branch/feature flag para reintroduzir depois.
- [ ] Teste: enviar `remote-input` de um cliente deve ser ignorado sem efeito.

### Opção completa (se mantiver o recurso)

- [ ] `AppState` ganha `consentimentos: RwLock<HashMap<String /*peer_id*/, Consentimento>>`.
- [ ] `enum Consentimento { Solicitado { desde }, Ativo { desde, expira_em } }`, TTL de 5–10 min.
- [ ] Novos comandos locais: `remote_accept(peer_id)`, `remote_deny(peer_id)`, `remote_stop(peer_id)`.
- [ ] `remote-input` só aplica se `Ativo` **e** o `peer_id` da conexão for o autorizado; caso contrário, descarta.
- [ ] Limpar consentimento ao desconectar e ao expirar.
- [ ] Fila única de eventos (sem `std::thread::spawn` por evento) + limite de taxa (ex.: 200 eventos/s).
- [ ] Registrar auditoria (tabela `remote_sessions` ou log): quem, quando, duração.
- [ ] UI: pedido mostra nome + fingerprint; aceite explícito; botão "parar" visível durante a sessão.

### Testes

- [ ] `remote-input` sem consentimento não chama `aplicar_entrada_remota`.
- [ ] Após `remote_accept`, aplica.
- [ ] Após expirar/desconectar, volta a ignorar.
- [ ] Eventos acima da taxa são descartados.

**Concluído quando:** um cliente que completa o handshake e envia `remote-input` não move o cursor em nenhuma hipótese sem aceite local.

---

## 6. Fase 2 — C2: parar de auto-adicionar e auto-conectar peers

**Arquivos:** `src-tauri/src/discovery.rs` (94-122), `src-tauri/src/net.rs` (650-678).

- [ ] `discovery.rs`: ao resolver um serviço, **somente** atualizar `descobertos` e emitir evento; remover `salvar_contato` e `discar`.
- [ ] `preparar_contato`: não criar contato automaticamente; se o nome não estiver na agenda, encerrar a conexão (ou emitir `peer-desconhecido` e recusar).
- [ ] Validar que o `nome` do `hello` corresponde ao nome cadastrado para aquele `peer_id`/fingerprint.
- [ ] UI "Descobrir" passa a ser o caminho para adicionar (o modal já existe: `DescobrirModal.svelte`).
- [ ] Teste: peer desconhecido anunciando via mDNS não vira contato nem recebe conexão.

**Concluído quando:** nenhuma conexão ou contato é criado sem ação do usuário.

---

## 7. Fase 3 — H1: bloquear troca de fingerprint

**Arquivo:** `src-tauri/src/net.rs` (684-697).

- [ ] Comparar o fingerprint **antes** de `registrar`/`preparar_contato`.
- [ ] Se mudou: enviar `bye`, encerrar, emitir alerta **bloqueante** com fingerprint antigo e novo.
- [ ] Só reconectar após ação explícita do usuário ("confiar no novo fingerprint").
- [ ] Primeiro contato sem fingerprint: exigir aceite (depende da Fase 2).
- [ ] Opcional: pinar por `peer_id` além do nome.
- [ ] Teste: segundo handshake com chave diferente não entrega mensagens nem arquivos.

**Concluído quando:** troca de chave nunca resulta em conversa silenciosa.

---

## 8. Fase 4 — H2/H3: arquivos, frames e conexões

**Arquivos:** `src-tauri/src/net.rs` (1072-1107, 1131, 896-904, 1340-1347, accept loop).

- [ ] `receber_bloco`: rejeitar bloco que exceda `tamanho - recebido`; abortar e apagar o parcial.
- [ ] `file-end`: exigir `sha256` com 64 hex; sem hash, descartar.
- [ ] Ofertas: máximo 32, TTL 5 min, remover ao desconectar.
- [ ] Checar espaço livre antes de aceitar.
- [ ] `WebSocketConfig { max_message_size: Some(128 * 1024), max_frame_size: Some(128 * 1024) }` no `accept_async` e no `connect_async`.
- [ ] Limite de conexões simultâneas (ex.: 32) e de handshakes por IP/minuto.
- [ ] Testes: chunk acima do ofertado é rejeitado; `file-end` sem sha é rejeitado; oferta expira.

**Concluído quando:** um peer não consegue encher o disco, a memória nem a lista de threads.

---

## 9. Fase 5 — M5/M6: workflow em dois jobs, SHA pinning, publicar só em tag

**Arquivo:** `.github/workflows/build-windows.yml`.

### Mudanças

- [ ] `permissions: contents: read` no topo.
- [ ] Job `build`:
  - [ ] `environment: build` (único lugar com secrets).
  - [ ] `permissions: contents: read`.
  - [ ] Receber os secrets só quando `startsWith(github.ref, 'refs/tags/v') || workflow_dispatch` (em PR e push normal, compilar sem assinatura).
  - [ ] Gerar instaladores, `latest.json`, `SHA256SUMS.txt`.
  - [ ] `actions/upload-artifact`.
- [ ] Job `publish`:
  - [ ] `needs: build`.
  - [ ] `if: startsWith(github.ref, 'refs/tags/v')`.
  - [ ] `environment: release` (pausa para aprovação).
  - [ ] `permissions: contents: write`.
  - [ ] **Sem** secrets de assinatura.
  - [ ] `actions/download-artifact` + `gh release create/upload`.
- [ ] Remover `push: branches: [main]` do gatilho de publicação (main pode continuar rodando testes, mas não publica).
- [ ] Fixar **todas** as actions por SHA de 40 caracteres, com comentário da versão:

```yaml
- uses: actions/checkout@<sha>        # v4.x.y
- uses: actions/setup-node@<sha>      # v4.x.y
- uses: dtolnay/rust-toolchain@<sha>  # stable (usar o SHA do commit, não o branch)
- uses: actions/cache@<sha>           # v4.x.y
- uses: actions/upload-artifact@<sha> # v4.x.y
- uses: actions/download-artifact@<sha> # v4.x.y
```

- [ ] `.pfx`: importar com `Import-PfxCertificate` (SecureString), assinar por `/sha1 <thumbprint>`, remover certificado e arquivo em passo `if: always()`.
- [ ] Fixar a versão do Inno Setup (ou baixar instalador com hash conferido), em vez de `choco install innosetup` sem versão.
- [ ] Opcional: `actions/attest-build-provenance` (pinned) para proveniência.

### Rascunho do desenho

```yaml
on:
  push:
    tags: ['v*']
  pull_request:
  workflow_dispatch:

permissions:
  contents: read

jobs:
  build:
    runs-on: windows-latest
    environment: build
    permissions:
      contents: read
    steps:
      # checkout/setup/cache (pinados por SHA)
      # npm ci, testes, build
      # assinatura apenas em tag/dispatch
      # latest.json + SHA256SUMS
      # upload-artifact

  publish:
    needs: build
    if: startsWith(github.ref, 'refs/tags/v')
    runs-on: ubuntu-latest
    environment: release      # <- aprovação humana
    permissions:
      contents: write
    steps:
      # download-artifact
      # gh release create/upload
```

### Verificação

- [ ] Push na `main`: roda build, **não** cria release.
- [ ] Push de tag: build roda; `publish` fica "Waiting for approval"; ao aprovar, release e `latest.json` saem.
- [ ] `grep -n "uses:" .github/workflows/*.yml` → todo `uses` termina em `@` + 40 hex.
- [ ] `gh run list` mostra o job de publicação aguardando aprovação.

---

## 10. Fase 6 — M1/M2: webview e caminhos

**Arquivos:** `src-tauri/tauri.conf.json` (28), `src-tauri/src/commands.rs` (291-330, 719), `src/main.js` (7-15).

- [ ] CSP em `app.security.csp`:
      `default-src 'self'; img-src 'self' data: blob:; media-src 'self' blob:; style-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost`
      (testar IPC e mídia antes de fechar).
- [ ] `main.js`: trocar `innerHTML` por `textContent` (evita HTML em mensagem de erro).
- [ ] `open_file`: trocar `cmd /C start` por `ShellExecuteW`/`tauri-plugin-opener`.
- [ ] `open_folder`: validar caminho antes de montar `/select,`.
- [ ] Restringir `open_file`/`open_folder` a `Downloads/PontoLAN`, `%TEMP%\pontolan-*` e pasta de exportação.
- [ ] `send_path`: exigir caminho sob diretório autorizado ou seleção via diálogo no backend.
- [ ] Testes: caminho fora da allowlist é rejeitado; CSP não quebra IPC.

---

## 11. Fase 7 — M3/M4: dados locais

**Arquivos:** `src-tauri/src/lib.rs` (25-34), `store.rs` (76-87), `crypto.rs` (65-73, 235-247).

- [ ] Banco: SQLCipher **ou** cifrar campos sensíveis com chave protegida pelo DPAPI.
- [ ] `PRAGMA secure_delete = ON` (hoje "limpar conversa" deixa dados recuperáveis nas páginas livres).
- [ ] `identity.json`: proteger com DPAPI (`CryptProtectData`, escopo usuário) ou Credential Manager.
- [ ] ACL explícita no Windows (`icacls`) para o SID do usuário.
- [ ] `zeroize` no material da chave.
- [ ] Aviso na UI: histórico local, sem senha.
- [ ] Migração: se o banco/chave já existem, prever caminho de upgrade (não perder histórico).

---

## 12. Fase 8 — Baixos e ferramentas

- [ ] `src/main.js`: `innerHTML` → `textContent` (coberto na Fase 6).
- [ ] `save_clipboard_image`/`save_voice_note`: nome aleatório + permissões restritas.
- [ ] `ack`/status: validar que o `id` pertence à conversa do peer.
- [ ] Aviso para arquivos `.exe/.lnk/.scr` recebidos.
- [ ] `.gitleaks.toml`: allowlist da pubkey do updater + excluir `src-tauri/target/`.
- [ ] `cargo update` para `curve25519-dalek` e `chrono`; revisar os avisos de `memmap2`/`zbus` (Linux).
- [ ] Revisar `zipar::limpar_antigos` (limpeza em `%TEMP%`).

---

## 13. Checklist final de verificação

- [ ] Cliente que completa handshake **não** move o cursor sem aceite.
- [ ] Peer desconhecido não vira contato nem recebe conexão.
- [ ] Troca de fingerprint encerra a conexão.
- [ ] Chunk acima do ofertado é rejeitado; `file-end` sem sha é rejeitado.
- [ ] Push na `main` não publica; tag publica só após aprovação.
- [ ] Todos os `uses:` pinados por SHA.
- [ ] Secrets só nos environments; nenhum no nível de repositório.
- [ ] `main` protegida; tags `v*` imutáveis; 2FA ativo; secret scanning ligado.
- [ ] CSP ativa e IPC funcionando.
- [ ] `cargo test` verde (35 + novos testes).
- [ ] `npm run build` verde.
- [ ] Release de teste (`v0.8.7-rc1` ou `v0.9.0-rc1`) instalado em uma máquina limpa.

---

## 14. Pegadinhas

1. **Rotação da chave minisign** (só se houver suspeita de vazamento): a pública está embutida no app. Ordem correta: gerar par novo → embutir a **nova pública** → publicar essa versão assinada com a **chave antiga** → só então trocar o secret para a nova. Inverter a ordem faz os clientes antigos pararem de atualizar.
2. **Working tree suja:** há alterações de outra sessão (`capabilities.json`, `DescobrirModal.svelte`, `GruposModal.svelte`, `NotasModal.svelte`). Conferir `git status` antes de editar.
3. **Autostart:** a correção de segurança não deve mexer em `HKCU\...\Run\PontoLAN` nem no `single-instance`.
4. **Secrets em environment:** o workflow precisa declarar `environment: build`, senão os secrets ficam indisponíveis e o release quebra.
5. **Semgrep/Trivy:** rerodar depois das mudanças; comparar com o baseline de `SECURITY-REPORT.md`.
6. **Beta:** é aceitável desligar o acesso remoto e o auto-contato nesta fase; reintroduzir com consentimento depois.
7. **Não** publicar release de segurança sem incrementar versão e atualizar o `CHANGELOG.md`.

---

## 15. O que NÃO fazer

- Não aplicar tudo de uma vez num único commit — impossível revisar e isolar regressão.
- Não publicar 0.9.0 sem testar a atualização a partir da 0.8.6 (é o caminho que todos os clientes vão percorrer).
- Não mover os secrets para environment sem atualizar o workflow no mesmo PR.
- Não "consertar" a criptografia (Ed25519/X25519/ChaCha20) — ela está correta; o problema é autorização.
- Não remover o `latest.json` nem mudar a URL do updater sem plano de migração.

---

## 16. Comandos úteis

```bash
# Estado do repositório
gh api repos/alefdias/pontolan/environments
gh api repos/alefdias/pontolan/branches/main/protection
gh api repos/alefdias/pontolan/rulesets
gh secret list
gh api repos/alefdias/pontolan/actions/permissions/workflow

# Runs e releases
gh run list --limit 10
gh release list --limit 5

# Testes
cargo test --manifest-path src-tauri/Cargo.toml
npm run build

# Reauditoria (binários em /tmp/opencode/sec-tools)
/tmp/opencode/sec-tools/gitleaks detect --source . --no-banner
/tmp/opencode/sec-tools/trivy fs --scanners vuln,secret,misconfig .
/tmp/opencode/sec-tools/osv-scanner_linux_amd64 scan source -L src-tauri/Cargo.lock
uvx --python 3.12 semgrep scan --config p/default --metrics off .
```

---

**Lembrete:** este plano não altera nada por si só. Ao retomar, escolha a fase, confirme as decisões da seção 3 e siga o critério de conclusão antes de passar para a próxima.
