# Auditoria de Segurança — PontoLAN 0.8.6

**Data:** 13/12/2026
**Escopo:** código-fonte do PontoLAN (Rust/Tauri + frontend Svelte), dependências, CI e instaladores.
**Status:** **nenhuma correção foi aplicada.** Este documento é somente o levantamento, para sua verificação.

---

## 1. Resumo executivo

| Severidade | Quantidade |
|---|---|
| 🔴 Crítica | 2 |
| 🟠 Alta | 3 |
| 🟡 Média | 6 |
| 🔵 Baixa | 6 |
| ⚪ Informativo / ferramenta | 6 avisos de dependência + 7 achados de semgrep |

**Veredito:** a criptografia do canal está bem feita (Ed25519 + X25519 + HKDF + ChaCha20-Poly1305), o SQL é 100% parametrizado (sem SQL injection) e não há segredo vazado no repositório. **O problema não é a criptografia — é a autorização.** O app autentica *quem* está falando, mas não decide *o que aquela pessoa pode fazer*. Hoje, qualquer máquina na mesma rede que rode o PontoLAN (ou um cliente falso) pode, sem nenhum clique do usuário:

1. aparecer sozinha na lista de contatos;
2. ser aceita como um contato já existente;
3. **controlar mouse e teclado da vítima**.

Isso é o suficiente para comprometer totalmente a máquina, e é o que justifica a severidade crítica. Como o app inicia no logon, a exposição é permanente.

---

## 2. Como a auditoria foi feita

Ferramentas executadas localmente (binários em `/tmp/opencode/sec-tools`, sem envio de código para serviços externos):

| Ferramenta | Versão | Alvo | Resultado |
|---|---|---|---|
| gitleaks | 8.30.1 | histórico git + working dir | 1 achado no histórico, 7 no working dir — **todos falsos positivos** |
| npm audit | (npm atual) | `package-lock.json` | **0 vulnerabilidades** |
| Trivy (fs) | 0.77.0 | repositório | **0** vulnerabilidades / segredos / misconfigs nos lockfiles |
| OSV-Scanner | 2.7.1 | `package-lock.json`, `Cargo.lock` | 6 avisos em crates Rust |
| Semgrep (`p/default`) | 1.189.0 | arquivos rastreados pelo git | 7 achados (257 regras) |
| Revisão manual | — | Rust, Svelte, CI, instaladores | achados abaixo |

**Limites desta auditoria (importante):**
- Semgrep rodou só em arquivos versionados; não analisou `target/`, `dist/`, binários nem o instalador compilado.
- Nenhum teste dinâmico/exploratório foi executado contra uma máquina Windows real.
- Não houve revisão do `.exe` compilado, do NSIS/MSI nem da cadeia de assinatura em runtime.
- Regras do Semgrep tiveram erros internos em YAML/PowerShell; esses erros **não** são achados de segurança.
- Portanto: os achados abaixo são reais e verificáveis no código, mas a lista não é exaustiva.

---

## 3. Achados críticos

### C1 — Controle remoto de mouse e teclado sem consentimento

**Arquivo:** `src-tauri/src/net.rs:870-877` (handler) e `net.rs:1426-1460` (`aplicar_entrada_remota`)
**Relacionado:** `src-tauri/src/commands.rs:265-268`, `src/App.svelte:715-733`, `src/lib/components/RemoteModal.svelte:101-124`

**O que acontece:**
```rust
"remote-input" => {
    if let Some(ev) = interno.get("evento").cloned() {
        std::thread::spawn(move || {
            aplicar_entrada_remota(&ev);   // enigo: move_mouse / button / scroll / key
        });
    }
    Vec::new()
}
```

O backend aplica o evento **imediatamente**, sem consultar nenhum estado de sessão. Não existe no `AppState` (`net.rs:93-106`) nenhuma flag de "acesso remoto autorizado". O pedido de permissão existe **apenas na interface** (`RemoteModal.svelte`, botão "Permitir" que chama `aceitar()`), e é uma cortina de fumaça: quem envia os eventos não depende dela.

**Exploração:** qualquer peer que conclua o handshake envia um frame cifrado
`{"type":"remote-input","evento":{"tipo":"move","x":0.5,"y":0.5}}` — o cursor da vítima se move. Com `down`/`up`/`key` o atacante abre o menu Iniciar, executa comandos, instala o que quiser. O PontoLAN roda com o usuário logado, no logon, sem UAC — ou seja, o atacante herda a sessão do usuário.

**Agravantes:**
- combinado com C2 e H1, o atacante não precisa de nenhuma interação da vítima;
- cada evento cria uma **thread do sistema** (`std::thread::spawn`) sem limite, então o mesmo canal serve para exaurir a máquina;
- o `enigo` no Windows injeta via `SendInput`, que é indistinguível de input humano para o resto do sistema.

**Correção recomendada (não aplicada):** manter no `AppState` um mapa `sessao_remota: HashMap<peer_id, EstadoSessao>` com estados `Nenhuma/Solicitada/Ativa`, criado **somente** por um comando local (`remote_accept`) e com expiração; `remote-input` só aplica se `Ativa` **e** o `peer_id` da conexão for o autorizado; descartar eventos fora de taxa (ex.: 200/s) e nunca criar thread por evento (fila única).

---

### C2 — Qualquer máquina da LAN entra como contato e é conectada automaticamente

**Arquivo:** `src-tauri/src/discovery.rs:94-122` e `src-tauri/src/net.rs:650-678`

**O que acontece:**
```rust
if let ServiceEvent::ServiceResolved(info) = evento {
    if let Some(descoberto) = converter(&info, ...) {
        estado_busca.atualizar_descoberto(descoberto);
        // salva o contato no banco sem confirmação
        estado_busca.db().salvar_contato(&nome_d, &host_d, porta_d);
        // e disca para ele
        let _ = net::discar(st, alvo).await;
    }
}
```
E no handshake, `preparar_contato` grava qualquer remetente desconhecido como contato:
```rust
if existente.is_none() {
    if let Some(endereco) = origem {
        state.db().salvar_contato(nome_remoto, &endereco.ip().to_string(), PORTA_PADRAO)?;
    }
}
```

**Impacto:** o nome e o endereço vêm de campos controlados pelo atacante (`nome` no TXT do mDNS e no `hello`, ambos texto livre). Não há confirmação do usuário, nem vínculo entre o nome anunciado e a identidade. Com C1, isso transforma "alguém na rede" em "controle da máquina" sem clique algum. Em uma rede de 50+ PCs, qualquer máquina comprometida (ou um notebook pessoal plugado no switch) vira atacante.

**Correção recomendada:** descoberta mDNS apenas *sugere* (lista "na rede"), sem gravar contato nem discar; `preparar_contato` nunca cria contato automaticamente — no máximo emite `peer-desconhecido` para o usuário aceitar; separar "contato conhecido" (aceito uma vez) de "peer visto".

---

## 4. Achados altos

### H1 — Troca de chave (TOFU) só avisa e a conexão continua — impersonação/MITM

**Arquivo:** `src-tauri/src/net.rs:684-697`; `net.rs:562` e `protocol.rs:51-122`
**Relacionado:** achado do Semgrep `detect-insecure-websocket` em `net.rs:492`

```rust
let anterior = state.db().definir_fingerprint(nome_remoto, fingerprint)?;
if let Some(anterior) = anterior {
    if anterior != fingerprint {
        state.emitir("alerta", json!({ "mensagem": "... o fingerprint mudou ..." }));
    }
}
```
O alerta é emitido **depois** de o fingerprint novo já ter sido gravado com `definir_fingerprint`, e a conexão segue normalmente. A partir daí o impostor recebe todas as mensagens, arquivos e — com C1 — o controle da máquina.

**Por que o `ws://` importa aqui:** o `hello` é enviado **em texto claro** (`net.rs:562`, `enviar_texto`), com nome, `peer_id`, chaves públicas, timestamp e assinatura. A assinatura impede *adulterar* o hello, mas não impede um atacante que intercepta a primeira conexão de responder com o próprio hello: cada lado deriva uma chave com o atacante (MITM clássico). A única defesa seria o fingerprint, que é justamente o que não bloqueia. O `secure` posterior protege só o conteúdo — o canal já nasceu comprometido.

**Impacto:** leitura/escrita de todo o histórico futuro da conversa, envio de arquivos maliciosos em nome do contato e execução remota via C1.

**Correção recomendada:** comparar o fingerprint **antes** de `registrar`/`preparar_contato`; se mudou, **encerrar** a conexão e exigir confirmação explícita do usuário (com o fingerprint antigo e o novo visíveis); para contatos sem fingerprint, exigir aceite na primeira conexão (não TOFU silencioso); considerar pinagem por `peer_id` além do nome.

---

### H2 — Transferência de arquivos: sem limite real de tamanho, hash opcional e ofertas sem expiração

**Arquivo:** `src-tauri/src/net.rs:1072-1107` (`receber_bloco`), `net.rs:1131` (`concluir_recepcao`), `net.rs:896-904` (`file-offer`)

1. **Grava sem checar o tamanho ofertado.** `receber_bloco` faz `write_all` de todo bloco que chega, sem comparar com `recepcao.tamanho` nem com espaço livre em disco. Um remetente pode aceitar uma oferta de 1 KB e enviar 100 GB — o disco enche hasta falhar, e o `.part` fica no Downloads da vítima.
2. **Hash é opcional.** `if !sha_esperado.is_empty() && sha != sha_esperado` → um `file-end` **sem** `sha256` conclui a transferência sem verificação de integridade e grava a mensagem como "recebido". Isso anula a garantia de integridade que o protocolo promete.
3. **Ofertas nunca expiram e não têm limite.** `state.ofertas().insert(...)` sem TTL, sem contagem máxima e sem remoção quando o peer desconecta. Um peer pode inserir milhares de ofertas e crescer a memória indefinidamente; a mensagem de erro "oferta não encontrada ou expirada" (`net.rs:1268`) é enganosa, pois não existe expiração.

**Correção recomendada:** rejeitar bloco que exceda `tamanho - recebido`; abortar e apagar o arquivo parcial; exigir `sha256` com 64 hex no `file-end`; limitar ofertas (ex.: 32) e expirá-las (ex.: 5 min) e ao desconectar; checar espaço livre antes de aceitar.

---

### H3 — Sem limite de quadro/JSON, sem rate limit de conexões e thread por evento

**Arquivo:** `src-tauri/src/net.rs:1340-1347` (`ler_json`), accept loop (`net.rs` ~460-520), `net.rs:872`

- `ler_json` faz `serde_json::from_str` no texto recebido sem teto próprio. O limite efetivo é o padrão do `tungstenite` (64 MiB por mensagem) — suficiente para amplificação de memória e para travar a UI com payloads grandes durante o handshake.
- O accept loop não tem limite de conexões simultâneas nem de tentativas por IP; um script na LAN abre centenas de sockets e cada um ganha thread/tarefa.
- `remote-input` cria uma thread de SO por evento (ver C1).

**Impacto:** negação de serviço trivial na LAN, com o app rodando desde o logon — inclusive contra a máquina que só queria receber mensagens.

**Correção recomendada:** `WebSocketConfig { max_message_size: Some(64 * 1024), max_frame_size: Some(64 * 1024) }` no accept/connect, limite de conexões (ex.: 32) e de handshakes por IP/minuto, fila única para input remoto.

---

## 5. Achados médios

### M1 — CSP desligada (`null`)

**Arquivo:** `src-tauri/tauri.conf.json:28` → `"security": { "csp": null }`

Hoje o frontend escapa o texto das mensagens corretamente (Svelte `{texto}`, sem `{@html}` no código atual), então não há XSS conhecido. Mas sem CSP não existe segunda barreira: qualquer XSS futuro (biblioteca, `innerHTML`, erro injetado) ganha acesso total ao `invoke` do Tauri — e os comandos incluem `open_file`, `send_path`, `remote_input`.
**Correção:** definir CSP restritiva (`default-src 'self'`; `img-src 'self' data: blob:`; `media-src 'self' blob:`; `connect-src ipc: http://ipc.localhost`; sem `unsafe-eval`).

### M2 — `open_file` / `open_folder` / `send_path` aceitam caminho arbitrário

**Arquivo:** `src-tauri/src/commands.rs:291-330` e `commands.rs:719-740`

`open_file` executa `cmd /C start "" <caminho>` com o caminho vindo do webview, sem validação. `open_folder` monta `explorer /select,<caminho>`. `send_path` lê **qualquer** arquivo legível pelo usuário e o envia para um contato. Não há confirmação de que o caminho veio de um diálogo nativo.
**Impacto:** se a webview for comprometida (ver M1), vira execução de comando (`&`, `|`, `"` são interpretados por `cmd`) e exfiltração de arquivos arbitrários. Mesmo sem comprometimento, um caminho remoto malicioso salvo no banco pode ser reaberto depois.
**Correção:** não usar `cmd /C start` (usar `ShellExecuteW` ou `tauri-plugin-opener`); restringir `open_file`/`open_folder` a caminhos dentro de `Downloads/PontoLAN`, `%TEMP%\pontolan-*` e pastas de exportação; validar que `send_path` está sob um diretório autorizado ou exigir seleção via diálogo no backend.

### M3 — Histórico de conversas em texto claro no disco

**Arquivo:** `src-tauri/src/lib.rs:25-34` + `src-tauri/src/store.rs:76-87`

Banco em `%APPDATA%\cais-messenger\cais.db`, SQLite sem cifra, com todas as mensagens, nomes de contatos, caminhos de arquivos e chamadas. Qualquer processo do mesmo usuário (ou backup/sincronização de perfil) lê tudo.
**Correção:** SQLCipher (ou cifrar os campos com chave derivada do DPAPI/Windows Credential Manager); documentar que o histórico é local e não protegido por senha.

### M4 — Chave privada de identidade em texto claro e sem ACL no Windows

**Arquivo:** `src-tauri/src/crypto.rs:65-73` e `crypto.rs:235-247`

O `identity.json` guarda `ed_privada` em base64 puro. `restringir_arquivo` é `#[cfg(unix)]` (0o600); **no Windows a função é vazia** (`Ok(())`), então o arquivo herda as ACLs do perfil. Além disso, a chave não é zerada da memória (`SigningKey` não implementa zeroize aqui) e o arquivo nunca é re-cifrado.
**Impacto:** cópia do perfil/backup = impersonação permanente do usuário, com todas as conexões aceitas automaticamente (H1).
**Correção:** proteger com DPAPI (`CryptProtectData`) ou ACL explícita `icacls` para o SID do usuário; opcionalmente mover para o Credential Manager; adicionar `zeroize` no material da chave.

### M5 — CI/CD: actions por tag mutável e material de assinatura no runner

**Arquivo:** `.github/workflows/build-windows.yml:20,23,28,31,163`; `installer/assinar.ps1:40`

- `actions/checkout@v4`, `setup-node@v4`, `dtolnay/rust-toolchain@stable`, `actions/cache@v4`, `upload-artifact@v4` — tags móveis. Se um desses repositórios for comprometido (caso real e recorrente em 2025/2026), o workflow executa código arbitrário **com os secrets do repositório** (certificado de assinatura e chave do updater). É o achado do Semgrep `github-actions-mutable-action-tag` (5 ocorrências).
- O `.pfx` é escrito em `$RUNNER_TEMP/cert.pfx` e **não é apagado** ao final; a senha vai como argumento de linha de comando para `signtool` (`-Senha $env:WIN_CERT_PASSWORD`), visível na lista de processos do runner.

**Correção:** fixar cada action por SHA completo (com comentário da versão); adicionar `Permissions` mínimas no workflow; apagar o `.pfx` num passo `if: always()`; passar a senha por variável de ambiente lida dentro do script em vez de argumento.

### M6 — Confiança do auto-update depende inteiramente do repositório

**Arquivo:** `src-tauri/tauri.conf.json` (`plugins.updater.endpoints`)

O `latest.json` vem de `https://github.com/alefdias/pontolan/releases/latest/download/latest.json` e o artefato é verificado pela chave minisign (bom). O que **não** está coberto: quem obtiver o token do GitHub/release pode publicar uma atualização **legitimamente assinada** por você, que será instalada em todas as máquinas no próximo boot. Não há pin de branch, revisão obrigatória nem 2FA documentada.
**Correção:** exigir 2FA e branch protection em `main`, environment `release` com revisores obrigatórios para publicar, e registrar a chave do updater como segredo de release (não como artefato de PR).

---

## 6. Achados baixos

| # | Achado | Local | Observação |
|---|---|---|---|
| L1 | `innerHTML` com `e.message`/stack na tela de erro | `src/main.js:7-15` | Baixo: o conteúdo vem de exceções locais, mas se uma mensagem de erro embutir texto remoto (ex.: JSON inválido) vira HTML. Usar `textContent`. |
| L2 | Escrita de bytes arbitrários em nome previsível | `commands.rs:271-288` | `pontolan-prints/print-<timestamp>.png` e `pontolan-audios/audio-<timestamp>.webm`: corrida/sobrescrita por outro processo local. |
| L3 | `ack` e status não são vinculados à conversa | `net.rs:824-833`, `store.rs:405-411` | Um peer pode marcar como "entregue" uma mensagem de **outra** conversa enviando o `id` dela. Impacto: integridade de recibos. |
| L4 | Nomes de arquivo recebidos aceitam `.exe/.lnk/.scr` | `net.rs:394-411`, `net.rs:1270-1273` | A sanitização impede traversal (bom), mas o arquivo executável cai no Downloads com nome "inofensivo". Não há aviso de tipo. |
| L5 | 6 avisos RUSTSEC em dependências | `Cargo.lock` (ver §7) | Higiene de dependências. |
| L6 | Limpeza de `%TEMP%\pontolan-envios` | `zipar.rs:241-259` | `remove_dir_all` em entradas antigas; no Windows o Rust não segue junções, mas a pasta é compartilhada no temp. Informativo. |

---

## 7. Resultados das ferramentas (com veredito)

### gitleaks — 1 achado no histórico, 7 no working dir → **falsos positivos**

- `generic-api-key` em `src-tauri/tauri.conf.json` (linha 56/65): é a **chave pública** do updater (minisign), pública por definição.
- 6 ocorrências em `src-tauri/target/debug/deps/*.rmeta`: artefatos de build (metadados do compilador), não segredos.

**Recomendação:** `.gitleaks.toml` com allowlist para `tauri.conf.json:pubkey` e exclusão de `src-tauri/target/`; sem isso todo dev verá ruído.

### npm audit — **0 vulnerabilidades** nas 105 dependências do frontend.

### Trivy (fs) — **0** vulnerabilidades, segredos ou misconfigurações nos lockfiles.

### OSV-Scanner — 6 avisos em `Cargo.lock` (582 pacotes)

| ID | Pacote | Versão | Assunto | Relevância para o PontoLAN |
|---|---|---|---|---|
| RUSTSEC-2026-0543 | chrono | 0.4.45 | sem manutenção | Baixa — usado só para formatação de datas |
| RUSTSEC-2026-0620 | curve25519-dalek | 4.1.3 | bug de multiplicação escalar no backend AVX-512 | Média — afeta X25519/Ed25519 **se** o backend AVX-512 for usado; build padrão do Windows não habilita, mas atualize |
| RUSTSEC-2026-0186 | memmap2 | 0.8.0 | offset de ponteiro não checado | Baixa — dependência transitiva |
| RUSTSEC-2026-0371 | zbus_names | 4.3.5 | sem manutenção | Baixa — stack Linux (`zbus`), não entra no build Windows |
| RUSTSEC-2026-0370 | zvariant | 5.15.1 | sem manutenção | Baixa — idem |
| RUSTSEC-2026-0372 | zvariant_derive | 5.15.1 | sem manutenção | Baixa — idem |

**Recomendação:** `cargo update -p curve25519-dalek` (≥ 4.1.3 corrigido) e atualizar chrono; os demais são avisos de manutenção, sem CVE explorável demonstrado. Nenhum é crítico para o modelo de ameaça da LAN.

### Semgrep `p/default` — 7 achados (257 regras, 90 arquivos)

| Regra | Local | Veredito |
|---|---|---|
| `github-actions-mutable-action-tag` ×5 | `build-windows.yml:20,23,28,31,163` | **Real** (M5) |
| `detect-insecure-websocket` | `src-tauri/src/net.rs:492` | Parcialmente real: o canal é cifrado na aplicação, mas o `hello` vai em claro e a troca de chave não bloqueia (H1) |
| `detect-insecure-websocket` | `PLANO.md:60` | Falso positivo: texto de documentação |

---

## 8. O que está bem feito (para não "consertar" o que já funciona)

- Handshake assina `peer_id + nome + chaves + ts + nonce` com Ed25519 e valida `peer_id = SHA-256(pubkey)[..8]` (`protocol.rs:89-104`) — impede forjar identidade **na primeira** conexão.
- Chaves de sessão por X25519 + HKDF com `INFO` fixo e paridade de ordenação (`crypto.rs`, `net.rs:571-572`) — sem reuso de nonce, ChaCha20-Poly1305 autentica cada frame.
- Tolerância de relógio de 10 min no `hello` — reduz replay.
- **Todas** as queries SQL são parametrizadas (`store.rs` inteiro), inclusive a busca com `ESCAPE` (`store.rs:451-477`) — sem SQL injection.
- Sanitização de nome de arquivo remove traversal (`net.rs:394-411`, testado em `net.rs:1478-1485`).
- ZIP é só gerado, nunca extraído — sem zip slip; symlinks são ignorados (`zipar.rs:69-70`).
- Wake-on-LAN valida o MAC e não aceita destino arbitrário (`wol.rs`).
- Atualização com chave pública fixada e assinatura minisign verificada.
- Nenhum segredo real no repositório nem nas dependências.

---

## 9. Ordem de correção sugerida (aguardando sua autorização)

1. **C1** — exigir consentimento no backend para `remote-input` (bloqueia o pior cenário sozinho).
2. **C2** — parar de auto-adicionar/auto-conectar peers desconhecidos.
3. **H1** — encerrar conexão quando o fingerprint mudar e exigir confirmação.
4. **H2/H3** — limites de tamanho, hash obrigatório, TTL de ofertas, limite de quadro/conexões.
5. **M1/M2** — CSP e restringir caminhos de arquivo.
6. **M3/M4** — proteção do banco e da chave privada.
7. **M5/M6** — endurecer CI e política de release.
8. **L1-L6** — limpeza.

---

## 10. Para você verificar

Pontos que valem uma decisão sua antes de qualquer mudança de código:

1. **Aceitar contato desconhecido:** hoje é automático. Prefere que o app **pergunte** (modal "X quer se conectar — Aceitar/Recusar") ou que só aceite contatos já cadastrados na agenda?
2. **Mudança de fingerprint:** bloquear a conexão (recomendado) ou manter o alerta e deixar o usuário decidir na hora?
3. **Acesso remoto:** manter a funcionalidade com consentimento explícito por sessão (e expiração), ou remover o recurso nesta versão?
4. **Descoberta mDNS:** manter apenas como sugestão visual, sem gravar contato e sem discar?
5. **Escopo da correção:** corrigir tudo de uma vez (C1→M6) em uma versão 0.9.0, ou primeiro só o bloco crítico/alto (C1, C2, H1, H2, H3) e publicar rápido?

Nada foi alterado no código, no `CHANGELOG` ou nas releases. Este relatório é um arquivo novo (`SECURITY-REPORT.md`) e pode ser apagado se preferir não versioná-lo.
