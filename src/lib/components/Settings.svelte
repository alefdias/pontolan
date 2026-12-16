<script>
  import Modal from './Modal.svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { check } from '@tauri-apps/plugin-updater'
  import { relaunch } from '@tauri-apps/plugin-process'
  import { api } from '../api.js'

  let {
    aberto = false,
    status = null,
    temaEscuro = false,
    onTema = () => {},
    onfechar = () => {},
    onatualizar = async () => {},
    toast = () => {}
  } = $props()

  let secao = $state('conta') // 'conta' | 'privacidade' | 'aparencia' | 'rede' | 'sistema'
  let nome = $state('')
  let invisivel = $state(false)
  let salvandoPrivacidade = $state(false)
  let senhaRemota = $state(localStorage.getItem('cais_remote_pass') || '')
  let respostaAuto = $state(
    localStorage.getItem('pontolan_auto_reply') ??
      'No momento estou ausente/ocupado, respondo em breve!'
  )
  let corTema = $state(localStorage.getItem('pontolan_accent') || '#2563eb')
  let avatarAtual = $state(localStorage.getItem('pontolan_avatar') || '')
  let cameraAberta = $state(false)
  let videoCamEl = $state(null)
  let streamCam = null

  async function abrirCamera() {
    try {
      streamCam = await navigator.mediaDevices.getUserMedia({ video: { width: 320, height: 320 }, audio: false })
      cameraAberta = true
      setTimeout(() => {
        if (videoCamEl && streamCam) {
          videoCamEl.srcObject = streamCam
          videoCamEl.play?.().catch(() => {})
        }
      }, 50)
    } catch {
      toast('Câmera não encontrada ou permissão negada', 'erro')
    }
  }

  function fecharCamera() {
    streamCam?.getTracks().forEach((t) => t.stop())
    streamCam = null
    cameraAberta = false
  }

  function capturarFoto() {
    if (!videoCamEl) return
    const canvas = document.createElement('canvas')
    const size = 160
    canvas.width = size
    canvas.height = size
    const ctx = canvas.getContext('2d')
    const vw = videoCamEl.videoWidth || size
    const vh = videoCamEl.videoHeight || size
    const min = Math.min(vw, vh)
    ctx.drawImage(videoCamEl, (vw - min) / 2, (vh - min) / 2, min, min, 0, 0, size, size)
    const dataUrl = canvas.toDataURL('image/jpeg', 0.85)
    avatarAtual = dataUrl
    localStorage.setItem('pontolan_avatar', dataUrl)
    window.dispatchEvent(new Event('pontolan-avatar'))
    fecharCamera()
    toast('Foto tirada e salva com sucesso!', 'ok')
  }

  function escolherAvatar(e) {
    const file = e.target?.files?.[0]
    if (!file) return
    const reader = new FileReader()
    reader.onload = () => {
      const img = new Image()
      img.onload = () => {
        const canvas = document.createElement('canvas')
        const size = 160
        canvas.width = size
        canvas.height = size
        const ctx = canvas.getContext('2d')
        const min = Math.min(img.width, img.height)
        const sx = (img.width - min) / 2
        const sy = (img.height - min) / 2
        ctx.drawImage(img, sx, sy, min, min, 0, 0, size, size)
        const dataUrl = canvas.toDataURL('image/jpeg', 0.85)
        avatarAtual = dataUrl
        localStorage.setItem('pontolan_avatar', dataUrl)
        window.dispatchEvent(new Event('pontolan-avatar'))
        toast('Foto de perfil atualizada!', 'ok')
      }
      img.src = reader.result
    }
    reader.readAsDataURL(file)
  }

  function removerAvatar() {
    avatarAtual = ''
    localStorage.removeItem('pontolan_avatar')
    window.dispatchEvent(new Event('pontolan-avatar'))
    toast('Foto de perfil removida', 'ok')
  }

  const coresTema = [
    { nome: 'Azul (Padrão)', hex: '#2563eb', strong: '#4f46e5', soft: 'rgba(37, 99, 235, 0.12)' },
    { nome: 'Roxo', hex: '#7c3aed', strong: '#6d28d9', soft: 'rgba(124, 58, 237, 0.12)' },
    { nome: 'Verde', hex: '#0dbd8b', strong: '#059669', soft: 'rgba(13, 189, 139, 0.12)' },
    { nome: 'Laranja', hex: '#ea580c', strong: '#c2410c', soft: 'rgba(234, 88, 12, 0.12)' }
  ]

  function escolherCor(c) {
    corTema = c.hex
    localStorage.setItem('pontolan_accent_default_blue', '1')
    localStorage.setItem('pontolan_accent', c.hex)
    localStorage.setItem('pontolan_accent_strong', c.strong)
    localStorage.setItem('pontolan_accent_soft', c.soft)
    document.documentElement.style.setProperty('--accent', c.hex)
    document.documentElement.style.setProperty('--accent-strong', c.strong)
    document.documentElement.style.setProperty('--accent-soft', c.soft)
    toast(`Cor alterada para ${c.nome}`, 'ok')
  }

  function salvarRespostaAuto() {
    localStorage.setItem('pontolan_auto_reply', respostaAuto.trim())
    toast('Resposta automática salva', 'ok')
  }
  let salvando = $state(false)
  let checandoUpdate = $state(false)
  let carregado = false

  $effect(() => {
    if (aberto && !carregado && status?.nome) {
      nome = status.nome
      invisivel = !!status.invisivel
      carregado = true
    } else if (!aberto) {
      carregado = false
    }
  })

  async function alternarInvisivel() {
    if (salvandoPrivacidade) return
    salvandoPrivacidade = true
    const novo = !invisivel
    try {
      await api.definirPrivacidade(novo)
      invisivel = novo
      toast(
        novo
          ? 'Modo Invisível ativado — você não aparece mais na busca automática da rede'
          : 'Modo Visível ativado — computadores da rede podem descobrir este PC',
        'ok'
      )
      await onatualizar()
    } catch (e) {
      toast(e, 'erro')
    } finally {
      salvandoPrivacidade = false
    }
  }

  const fingerprint = $derived(status?.fingerprint || '—')
  const ips = $derived(Array.isArray(status?.ips) ? status.ips : [])
  const porta = $derived(status?.porta ?? 47800)
  const dados = $derived(status?.dados || '—')
  const versao = $derived(status?.versao || '0.1.0')
  const online = $derived(status?.online ?? 0)

  async function salvar(e) {
    e?.preventDefault()
    const n = nome.trim()
    if (!n || salvando) return
    if (n === status?.nome) return
    salvando = true
    try {
      await api.configurar(n)
      toast('nome atualizado', 'ok')
      await onatualizar()
    } catch (err) {
      toast(err, 'erro')
    } finally {
      salvando = false
    }
  }

  function salvarSenhaRemota() {
    const s = senhaRemota.trim()
    if (s) {
      localStorage.setItem('cais_remote_pass', s)
      toast('senha de acesso remoto salva', 'ok')
    } else {
      localStorage.removeItem('cais_remote_pass')
      toast('senha de acesso remoto removida (sempre pedir permissão)', 'ok')
    }
  }

  async function exportarBackup() {
    try {
      const caminho = await api.exportarContatos()
      toast(`Backup salvo em: ${caminho}`, 'ok')
    } catch (e) {
      toast(`Erro ao exportar backup: ${e}`, 'erro')
    }
  }

  async function importarBackup() {
    try {
      const caminho = await open({
        multiple: false,
        title: 'Importar backup do PontoLAN',
        filters: [{ name: 'Backup JSON', extensions: ['json'] }]
      })
      if (!caminho || typeof caminho !== 'string') return
      await api.importarContatos(caminho)
      toast('Backup importado com sucesso!', 'ok')
      await onatualizar()
    } catch (e) {
      toast(`Erro ao importar backup: ${e}`, 'erro')
    }
  }

  async function verificarAtualizacao() {
    if (checandoUpdate) return
    checandoUpdate = true
    try {
      const update = await check()
      if (!update) {
        toast('Você já está na versão mais recente do PontoLAN!', 'ok')
        return
      }
      toast(`Atualização ${update.version} encontrada! Baixando e instalando...`, 'ok')
      await update.downloadAndInstall()
      if (!navigator.userAgent.includes('Windows')) {
        await relaunch()
      }
    } catch (e) {
      toast(`Não foi possível verificar atualizações: ${e}`, 'erro')
    } finally {
      checandoUpdate = false
    }
  }

  async function copiar(valor, rotulo) {
    try {
      await navigator.clipboard.writeText(valor)
      toast(`${rotulo} copiado`, 'ok')
    } catch {
      toast('não consegui copiar', 'erro')
    }
  }
</script>

<Modal titulo="Configurações do PontoLAN" {aberto} {onfechar} largura="680px">
  <div class="set-tabs" role="tablist" aria-label="Categorias de configurações">
    <button type="button" class="set-tab" class:ativo={secao === 'conta'} onclick={() => (secao = 'conta')}>
      👤 Conta
    </button>
    <button type="button" class="set-tab" class:ativo={secao === 'privacidade'} onclick={() => (secao = 'privacidade')}>
      🛡️ Privacidade
    </button>
    <button type="button" class="set-tab" class:ativo={secao === 'aparencia'} onclick={() => (secao = 'aparencia')}>
      🎨 Aparência
    </button>
    <button type="button" class="set-tab" class:ativo={secao === 'rede'} onclick={() => (secao = 'rede')}>
      🌐 Rede & Backup
    </button>
    <button type="button" class="set-tab" class:ativo={secao === 'sistema'} onclick={() => (secao === 'sistema')}>
      ⚙️ Sistema
    </button>
  </div>

  {#if secao === 'conta'}
    <div class="agenda-item" style="margin-bottom:16px;padding:12px 14px">
      <div
        class="avatar"
        style="width:54px;height:54px;flex:0 0 54px;font-size:18px;overflow:hidden;padding:0;border:2px solid var(--accent)"
      >
        {#if avatarAtual}
          <img
            src={avatarAtual}
            alt="Foto de perfil"
            style="width:100%;height:100%;object-fit:cover;display:block"
          />
        {:else}
          {(nome || status?.nome || 'PL').slice(0, 2).toUpperCase()}
        {/if}
      </div>
      <div class="info">
        <strong>Foto de perfil</strong>
        <div style="display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin-top:6px">
          <label class="btn primario" style="cursor:pointer;display:inline-flex;align-items:center;padding:6px 12px;font-size:12px">
            📁 Escolher foto
            <input type="file" accept="image/*" onchange={escolherAvatar} style="display:none" />
          </label>
          <button type="button" class="btn-ghost" onclick={abrirCamera} style="padding:6px 10px;font-size:12px">
            📷 Tirar foto
          </button>
          {#if avatarAtual}
            <button type="button" class="btn-ghost" onclick={removerAvatar} style="padding:6px 10px;font-size:12px">
              Remover
            </button>
          {/if}
        </div>
        {#if cameraAberta}
          <div style="margin-top:10px;display:flex;flex-direction:column;gap:8px;align-items:flex-start">
            <video
              bind:this={videoCamEl}
              autoplay
              playsinline
              muted
              style="width:180px;height:180px;border-radius:12px;object-fit:cover;background:#0f172a;border:2px solid var(--accent)"
            ></video>
            <div style="display:flex;gap:6px">
              <button type="button" class="btn primario" onclick={capturarFoto}>📸 Capturar</button>
              <button type="button" class="btn-ghost" onclick={fecharCamera}>Cancelar</button>
            </div>
          </div>
        {/if}
      </div>
    </div>

    <form onsubmit={salvar}>
      <div class="campo">
        <label for="aj-nome">Nome desta máquina</label>
        <input
          id="aj-nome"
          bind:value={nome}
          placeholder="farmacia"
          autocomplete="off"
          spellcheck="false"
        />
      </div>
      <button class="btn primario" type="submit" disabled={!nome.trim() || salvando}>
        Salvar nome
      </button>
    </form>

    <p class="muted" style="margin:10px 0 16px">
      Nome exibido aos outros computadores da rede (alterações sincronizam automaticamente com seus contatos).
    </p>

    <div class="agenda-lista">
      <div class="agenda-item">
        <div class="info">
          <strong>Resposta automática (Ausente / Ocupado)</strong>
          <input
            bind:value={respostaAuto}
            placeholder="Deixe vazio para desativar"
            style="margin-top:6px;width:100%"
          />
        </div>
        <button class="btn-ghost" onclick={salvarRespostaAuto}>Salvar</button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>Fingerprint da identidade</strong>
          <span style="overflow-wrap:anywhere">{fingerprint}</span>
        </div>
        <button class="btn-ghost" onclick={() => copiar(fingerprint, 'fingerprint')}>
          Copiar
        </button>
      </div>
    </div>

  {:else if secao === 'privacidade'}
    <div class="agenda-lista">
      <div class="agenda-item set-priv-card">
        <div class="info">
          <strong>🕵️ Modo Invisível (Ficar fora da rede)</strong>
          <span>
            {#if invisivel}
              Ativado — este computador está oculto na busca automática da LAN. Outros PCs só conseguem conversar se souberem seu IP e você aceitar o pedido.
            {:else}
              Desativado — este computador aparece normalmente na descoberta automática da rede local.
            {/if}
          </span>
        </div>
        <button
          type="button"
          class={invisivel ? 'btn primario' : 'btn-ghost'}
          onclick={alternarInvisivel}
          disabled={salvandoPrivacidade}
          style="flex-shrink:0"
        >
          {invisivel ? '✓ Invisível (Ativo)' : 'Ativar invisível'}
        </button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>🔐 Senha de acesso remoto (opcional)</strong>
          <span style="display:block;margin-top:2px">
            Se configurada, quem souber a senha conecta direto sem pedir confirmação na tela.
          </span>
          <input
            type="password"
            bind:value={senhaRemota}
            placeholder="Deixe vazio para sempre pedir permissão"
            style="margin-top:8px;width:100%"
          />
        </div>
        <button class="btn-ghost" onclick={salvarSenhaRemota}>Salvar senha</button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>🛡️ Proteção contra vírus nas transferências</strong>
          <span>
            Ativa em 3 camadas: varredura automática pelo Windows Defender, bloqueio de extensão dupla falsa (ex.: .pdf.exe) e Modo Protegido (Zone.Identifier) em documentos.
          </span>
        </div>
        <span class="tag ok">3 camadas</span>
      </div>
    </div>

  {:else if secao === 'aparencia'}
    <div class="agenda-lista">
      <div class="agenda-item">
        <div class="info">
          <strong>Modo de cores</strong>
          <span>{temaEscuro ? 'Modo Escuro (Carbono Neutro) ativo' : 'Modo Claro padrão ativo'}</span>
        </div>
        <button type="button" class="btn-ghost" onclick={onTema}>
          {temaEscuro ? '☀️ Mudar para Claro' : '🌙 Mudar para Escuro'}
        </button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>Cor de destaque</strong>
          <div style="display:flex;gap:8px;margin-top:8px">
            {#each coresTema as c (c.hex)}
              <button
                type="button"
                onclick={() => escolherCor(c)}
                title={c.nome}
                style="width:28px;height:28px;border-radius:999px;background:{c.hex};border:{corTema === c.hex ? '3px solid var(--text)' : '2px solid #ffffff'};cursor:pointer;box-shadow:0 1px 4px rgba(0,0,0,0.2)"
              ></button>
            {/each}
          </div>
        </div>
      </div>
    </div>

  {:else if secao === 'rede'}
    <div class="agenda-lista">
      <div class="agenda-item">
        <div class="info">
          <strong>Porta de escuta</strong>
          <span>{porta}/TCP</span>
        </div>
        <span class="tag ok">ativa</span>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>Endereços IP desta máquina</strong>
          <span>{ips.length ? ips.join(' · ') : 'sem rede detectada'}</span>
        </div>
        {#if ips[0]}
          <button class="btn-ghost" onclick={() => copiar(ips[0], 'IP')}>Copiar IP</button>
        {/if}
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>Conexões ativas</strong>
          <span>{online} computador(es) online</span>
        </div>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>Pasta das conversas e banco de dados</strong>
          <span style="overflow-wrap:anywhere">{dados}</span>
        </div>
        <button class="btn-ghost" onclick={() => copiar(dados, 'caminho')}>Copiar</button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>Backup de contatos e agenda</strong>
          <span>Exporte ou importe sua agenda ao formatar ou trocar de computador</span>
        </div>
        <div style="display:flex;gap:6px">
          <button class="btn-ghost" onclick={exportarBackup}>Exportar</button>
          <button class="btn-ghost" onclick={importarBackup}>Importar</button>
        </div>
      </div>
    </div>

    <p class="muted">
      Se outra máquina não conectar por IP, confirme se a porta {porta}/TCP está liberada na rede privada do Windows.
    </p>

  {:else if secao === 'sistema'}
    <div class="agenda-lista">
      <div class="agenda-item">
        <div class="info">
          <strong>Versão e atualizações</strong>
          <span>PontoLAN {versao}</span>
        </div>
        <button class="btn primario" onclick={verificarAtualizacao} disabled={checandoUpdate}>
          {checandoUpdate ? 'Verificando...' : 'Verificar atualização'}
        </button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>Inicialização com o Windows</strong>
          <span>O PontoLAN inicia automaticamente ao ligar o computador em modo de instância única.</span>
        </div>
        <span class="tag ok">ativo</span>
      </div>
    </div>
  {/if}

  {#snippet rodape()}
    <button class="btn primario" onclick={onfechar}>Fechar</button>
  {/snippet}
</Modal>

<style>
  .set-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 18px;
    padding-bottom: 12px;
    border-bottom: 1px solid var(--border);
  }
  .set-tab {
    padding: 7px 13px;
    border-radius: 999px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--muted);
    background: var(--bg-soft);
    border: 1px solid var(--border);
    cursor: pointer;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .set-tab:hover {
    color: var(--text);
    border-color: var(--accent);
  }
  .set-tab.ativo {
    background: var(--accent);
    color: #ffffff;
    border-color: var(--accent);
  }
  .set-priv-card {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
</style>
