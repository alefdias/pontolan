# Prompt para o Antigravity — rodada 3

Copie o bloco abaixo e cole no Antigravity, com a pasta `/home/alef/PontoLAN`
aberta como workspace (atenção ao espaço no caminho).

A rodada 2 entregou só parte do que foi pedido (`docs/CHANGELOG.md`,
`docs/GUIA-RAPIDO.md`, `docs/MANUAL.md`, `docs/QA.md`). **Antes das tarefas novas,
confira o que da rodada 2 ainda falta e termine** — a lista está na Tarefa 0.
Depois vêm as tarefas desta rodada, que cobrem o recurso novo do app:
**chamadas de voz e vídeo**.

---

## Contexto atual do app

**PontoLAN**: chat P2P de rede local, sem conta e sem servidor.
Stack: **Rust + Tauri 2 + Svelte 5**. Alvo: **Windows `.exe`**, rede cabeada,
IPs fixos, porta **47800/TCP**. Interface em português, tema escuro, verde `#0dbd8b`.

**Novidade desta rodada:** o app agora tem **chamada de voz e vídeo P2P** entre
duas máquinas da mesma LAN, via WebRTC direto (`iceServers: []`, sem STUN/TURN).
O áudio/vídeo vai de uma máquina para a outra, sem servidor e sem gravação.
Também já existem: envio de arquivos com hash SHA-256, descoberta mDNS e
fingerprint de identidade (TOFU).

O outro agente cuida agora de `src/` e `src-tauri/`. **Não toque neles.**

## Regras obrigatórias

- Trabalhe **APENAS** dentro de: `installer/`, `docs/`, `design/`, `site/`,
  `CHANGELOG.md`, `SECURITY.md` e `.github/workflows/build-windows.yml`.
- **NÃO** altere: `src/`, `src-tauri/`, `package.json`, `vite.config.js`,
  `svelte.config.js`, `index.html`, `PLANO.md`, `README.md`, `scripts/`,
  `PROMPT-ANTIGRAVITY*.md`.
- **NÃO** rode `npm`, `npx`, `cargo`, `tauri` nem qualquer build.
- **NÃO** invente recurso que o app não tem. Se não tem certeza, escreva
  "não implementado nesta versão".
- Textos em **PT-BR** correto, tom direto, sem jargão.
- Produto: **PontoLAN**; binário: `pontolan.exe`.

---

## Tarefa 0 — Terminar a rodada 2 (só o que falta)

Verifique e crie, se ainda não existirem:

- `installer/ASSINATURA.md` e `installer/assinar.ps1`
- `design/telas/` com as 5 telas (`01-vazio`, `02-conversa`, `03-arquivo`,
  `04-agenda`, `05-ajustes`) e `design/ESTILO.md`
- `docs/SEGURANCA.md`, `docs/RELEASE.md`, `docs/ROADMAP.md`, `docs/ATALHOS.md`

Siga o que já está especificado em `PROMPT-ANTIGRAVITY-2.md`. Não refaça o que
já existe e está bom; só complete o que falta.

## Tarefa 1 — `docs/CHAMADAS.md` (novo)

Uma página e meia explicando, para quem não é técnico:

- **Como funciona:** as duas máquinas se falam direto pela rede local; o
  áudio/vídeo **não passa por servidor nenhum** e **não é gravado**.
- **O que é preciso:** as duas máquinas na **mesma rede local** (mesmo
  roteador/switch), o app aberto dos dois lados, e o contato **online**.
- **Limites reais e honestos:**
  - não funciona pela internet nem entre redes diferentes (não há relay);
  - redes com isolamento de cliente (Wi-Fi de hotel, rede de visitantes)
    bloqueiam a chamada;
  - VPN e VLANs separadas normalmente impedem;
  - é preciso permitir microfone/câmera no aviso do Windows na primeira chamada;
  - a qualidade depende do link local, não da internet.
- **Privacidade:** a mídia é cifrada pelo próprio WebRTC (DTLS-SRTP) entre as
  duas máquinas. Nada fica salvo em disco.
- **Se não houver áudio:** checklist curto (permissão do microfone, mudo,
  dispositivo padrão do Windows, firewall, testar na mesma sub-rede).
- Deixar claro que **não há chamada em grupo** nesta versão.

## Tarefa 2 — Atualizar `docs/MANUAL.md` e `docs/GUIA-RAPIDO.md`

O manual ainda diz "sem chamadas de voz ou vídeo". Corrigir e acrescentar uma
seção **"Chamadas de voz e vídeo"** com o passo a passo:

1. abrir a conversa com a máquina que está online;
2. clicar no botão de telefone (voz) ou de câmera (vídeo) no topo da conversa;
3. o outro lado recebe o aviso e clica em **Atender** ou **Recusar**;
4. durante a chamada: **Silenciar**, **Desligar câmera**, **Encerrar**.

No `GUIA-RAPIDO.md`, incluir em uma linha o teste de chamada e o lembrete de
que as duas máquinas precisam estar na mesma rede.

## Tarefa 3 — `docs/SOLUCAO-PROBLEMAS.md` (novo)

Tabela problema → causa provável → o que fazer, cobrindo no mínimo:

| Sintoma | Pista verdadeira |
| --- | --- |
| "não conecta" | IP errado na agenda, app fechado do outro lado, porta 47800/TCP bloqueada |
| "conecta e cai" | outra conexão simultânea venceu a disputa (o app mantém uma só por máquina) |
| mensagem fica "pendente" | destinatário offline; ela é entregue quando ele voltar |
| "relógio fora da tolerância" | diferença de mais de **10 minutos** entre as máquinas; acertar a hora do Windows |
| alerta de **fingerprint mudou** | identidade da outra máquina foi recriada (formatação, pasta de dados apagada); confirmar por outro canal antes de continuar |
| arquivo recusado / "hash não confere" | transferência corrompida; pedir de novo |
| chamada sem áudio | microfone bloqueado no Windows, mudo ativo, dispositivo padrão errado |
| chamada não completa | redes diferentes, VLAN/VPN, Wi-Fi de visitantes |

Fechar com um bloco "como pedir ajuda" (o que anotar: versão, IP, porta,
fingerprint, horário).

## Tarefa 4 — Instalador: firewall também para a chamada

Em `installer/pontolan.iss`, além da regra de porta **47800/TCP** que já existe,
adicionar uma regra **por programa** (vale para TCP e UDP, que é o que o áudio
e o vídeo usam), restrita a redes locais:

```
netsh advfirewall firewall add rule name="PontoLAN (app)" dir=in action=allow
  program="{app}\{#MyAppExeName}" enable=yes profile=domain,private
```

- Na desinstalação, remover **as duas** regras, sem falhar se não existirem.
- Explicar em `installer/LEIA-ME-ANTES.txt` (1 frase) que o instalador libera
  o app no firewall apenas para redes **privadas/domínio**, nunca para rede
  pública.

## Tarefa 5 — Telas novas de referência

Em `design/telas/`, seguindo `design/paleta.md` e `design/ESTILO.md`:

- `06-chamada.svg` — tela de chamada de vídeo: vídeo remoto grande, vídeo local
  pequeno no canto, nome do contato, status "Em chamada (LAN)", botões
  Silenciar / Desligar câmera / Encerrar.
- `07-chamada-recebida.svg` — cartão de chamada recebida com Atender / Recusar.
- `08-erro.svg` — estado de erro de conexão com o botão "Reconectar".

Mesma linguagem visual das telas anteriores. Nada de elemento que o app não tenha.

## Tarefa 6 — `docs/ACESSIBILIDADE.md` (auditoria, só leitura)

Ler (sem alterar) `src/App.svelte`, `src/app.css` e os componentes em
`src/lib/components/`, e produzir uma tabela **PASS / PENDENTE / FALHA** para:

- contraste mínimo 4.5:1 nos textos e botões principais;
- foco visível em todos os controles;
- ordem de tabulação lógica na conversa e nos modais;
- `aria-label` nos botões só de ícone (anexo, enviar, telefone, câmera);
- área de toque mínima de 32×32 px;
- modais com `role="dialog"`, `aria-modal` e fechamento por `Esc`;
- mensagens de erro anunciadas (`aria-live` nos toasts).

Cada linha precisa citar **arquivo e seletor/linha** onde olhou. Não corrigir
nada — só relatar, porque a correção é do outro agente.

## Tarefa 7 — `site/index.html` (página offline, arquivo único)

Página de apresentação que abre **sem internet** (zero CDN, zero fonte externa):
nome, frase curta ("conversa direta entre os computadores da sua rede — sem
conta, sem servidor"), três blocos (mensagens, arquivos, chamadas), uma seção
"o que ele não faz" (não passa pela internet, não tem nuvem, não tem conta) e um
bloco de download apontando para `PontoLAN-Setup-0.2.0.exe` com aviso do
SmartScreen. Usar a paleta do app. Nada de JavaScript obrigatório.

## Tarefa 8 — `SECURITY.md` na raiz

Curto: como relatar falha de segurança (sem abrir issue pública), o que está no
escopo (protocolo, handshake, armazenamento local, transferência de arquivos),
o que está fora (rede hostil, máquina comprometida, Windows desatualizado),
compromisso de não coletar telemetria e de nunca versionar chaves.

## Tarefa 9 — `CHANGELOG.md` para 0.2.0

Adicionar a versão `0.2.0` no topo, formato Keep a Changelog, com:

- **Adicionado:** chamadas de voz e vídeo P2P na LAN; sinalização pelo canal
  cifrado existente; botões de chamada no cabeçalho da conversa; tela de
  chamada recebida; mudo e desligar câmera.
- **Corrigido:** (se houver algo real que você saiba — senão, omitir).

## Tarefa 10 — CI: verificar antes de empacotar

Em `.github/workflows/build-windows.yml`, antes do passo de bundle:

1. `npm ci`
2. `npm run build`
3. `cargo test --manifest-path src-tauri/Cargo.toml`
4. `cargo build --release --manifest-path src-tauri/Cargo.toml`

Se algum falhar, o job para. Manter a assinatura opcional e o `SHA256SUMS.txt`
como estão. Não publicar release.

## Critério de aceite

- Nada de `src/`, `src-tauri/` ou configuração do app alterado.
- Nenhum build executado localmente.
- Nenhum documento promete recurso inexistente (grupo, nuvem, relay, gravação).
- O manual não diz mais que o app não tem chamadas.
- No final, listar arquivos criados e alterados, e o que da rodada 2 continuou faltando.
