# Prompt para o Antigravity — tarefas paralelas

Copie o bloco abaixo e cole no Antigravity, com a pasta `/home/alef/PontoLAN`
aberta como workspace (atenção ao espaço no caminho).

---

## Contexto

Projeto **PontoLAN**: chat P2P de rede local, **sem contas e sem servidor**,
feito em **Rust + Tauri 2 + Svelte 5**. Alvo final: **Windows .exe** (rede cabeada,
IPs fixos, porta **47800/TCP**). Interface em **português**, tema escuro, acento verde,
inspirada no visual do Element — mas com código próprio (não é fork do Element).

## Regras obrigatórias (para não conflitar com o outro agente)

- Trabalhe **APENAS** criando/alterando arquivos dentro de:
  `design/`, `installer/`, `docs/`, e o arquivo `.github/workflows/build-windows.yml`.
- **NÃO** altere: `src/`, `src-tauri/`, `package.json`, `vite.config.js`,
  `svelte.config.js`, `index.html`, `PLANO.md`, `README.md`, `scripts/`.
- **NÃO** rode `npm`, `npx`, `cargo` nem qualquer build (há uma compilação em
  andamento; isso causaria conflito de lock em `node_modules` e `target/`).
- **NÃO** crie `package.json`, `Cargo.toml`, `tauri.conf.json` nem lockfiles.
- Se encontrar arquivos do app em construção, **ignore** — eles mudam a cada minuto.
- Nome do produto: **PontoLAN**. Binário Windows: `pontolan.exe`.

## Tarefas

### 1) Ícone e marca — `design/`

- `design/icon.svg`: 1024×1024, quadrado arredondado, fundo escuro
  (#0b0f14 → #11161d), motivo simples que remeta a **"pontolan" (píer/âncora) + balão de
  chat**, em verde (#0dbd8b), flat, **sem texto**, legível em 16px.
- Exporte `design/icon-1024.png` e `design/icon.ico` com tamanhos
  16, 24, 32, 48, 64, 128 e 256.
- `design/logo.svg`: wordmark horizontal **"PontoLAN"** (peso forte) + **"messenger"**
  (leve), versão clara para fundo escuro.
- `design/paleta.md`: lista das cores usadas com hex e função.

### 2) Manual do usuário — `docs/MANUAL.md`

Em PT-BR, didático, cobrindo:

- instalação no Windows (e observação sobre Linux);
- primeira execução: definir o **nome da máquina** (ex.: `farmacia`);
- **agenda de IPs** com o exemplo real:
  `farmacia 192.168.1.66`, `manutenção 192.168.1.68`, `cozinha 192.168.1.70`;
- conectar digitando o nome do computador;
- enviar arquivos (arrastar e soltar / botão de anexo);
- firewall: comando `netsh advfirewall` no Windows, `firewall-cmd` no Fedora;
- mensagens com a máquina desligada (fila de saída);
- o que fazer quando um IP muda;
- fingerprint/segurança (TOFU);
- perguntas frequentes;
- limitações do v1: só rede local, sem internet, sem grupos, sem chamadas de vídeo.

### 3) Instalador Windows — `installer/pontolan.iss`

Script **Inno Setup 6** com:

- instalação de `target\release\pontolan.exe` em `Program Files\PontoLAN`;
- atalhos no Menu Iniciar e na Área de Trabalho;
- **regra de firewall de entrada TCP 47800** criada na instalação
  (`netsh advfirewall firewall add rule name="PontoLAN" dir=in action=allow protocol=TCP localport=47800`)
  e removida na desinstalação;
- desinstalador, `AppId` estável, ícone `design/icon.ico`;
- todos os textos em PT-BR.

### 4) Checklist de testes — `docs/QA.md`

Roteiro manual para 3 máquinas (farmacia / manutenção / cozinha):

- descoberta na rede;
- conexão por nome;
- envio de texto nos dois sentidos;
- envio de arquivo (pequeno e grande);
- máquina offline → fila → entrega ao religar;
- reinício do app com histórico preservado;
- IP errado na agenda;
- firewall fechado;
- fingerprint alterado (alerta de segurança).

### 5) CI do Windows — `.github/workflows/build-windows.yml`

Workflow para `windows-latest`:

- checkout, Node 20, Rust stable, cache de `~/.cargo` e `node_modules`;
- `npm ci` (ou `npm install` se não houver lockfile);
- `npm run tauri build`;
- upload do `.exe`/`.msi` como artifact;
- **não** inventar secrets nem publicar release automaticamente.

## Critério de aceite

- Arquivos válidos, textos em PT-BR correto.
- Nenhum arquivo do app alterado.
- Nenhum build executado.
- No final, listar os arquivos criados.
