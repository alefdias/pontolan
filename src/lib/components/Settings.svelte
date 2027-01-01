<script>
  import { t, obterIdioma, definirIdioma } from '../i18n.svelte.js'
  import { IDIOMAS } from '../i18n.js'
  import Modal from './Modal.svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { check } from '@tauri-apps/plugin-updater'
  import { relaunch } from '@tauri-apps/plugin-process'
  import { api } from '../api.js'
  import { VERSAO_TERMOS } from '../termos.js'

  const FONTE_URL = 'https://github.com/alefdias/pontolan'

  let {
    aberto = false,
    status = null,
    temaEscuro = false,
    onTema = () => {},
    ontermos = () => {},
    onfechar = () => {},
    onatualizar = async () => {},
    toast = () => {}
  } = $props()

  let secao = $state('conta') // 'conta' | 'privacidade' | 'sistema'
  const idiomaAtual = $derived(obterIdioma())
  let nome = $state('')
  let invisivel = $state(false)
  let salvandoPrivacidade = $state(false)
  let senhaRemota = $state(localStorage.getItem('pontolan_remote_pass') || '')
  let respostaAuto = $state('')
  let autoAwayMin = $state(5)
  // Without a saved custom reply, the default text follows the current language.
  $effect(() => {
    idiomaAtual
    respostaAuto = localStorage.getItem('pontolan_auto_reply') ??
      t('No momento estou ausente/ocupado, respondo em breve!')
  })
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
      toast(t('Câmera não encontrada ou permissão negada'), 'erro')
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
    toast(t('Foto tirada e salva com sucesso!'), 'ok')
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
        toast(t('Foto de perfil atualizada!'), 'ok')
      }
      img.src = reader.result
    }
    reader.readAsDataURL(file)
  }

  function removerAvatar() {
    avatarAtual = ''
    localStorage.removeItem('pontolan_avatar')
    window.dispatchEvent(new Event('pontolan-avatar'))
    toast(t('Foto de perfil removida'), 'ok')
  }

  const coresTema = [
    { nome: t('Azul (Padrão)'), hex: '#2563eb', strong: '#4f46e5', soft: 'rgba(37, 99, 235, 0.12)' },
    { nome: t('Roxo'), hex: '#7c3aed', strong: '#6d28d9', soft: 'rgba(124, 58, 237, 0.12)' },
    { nome: t('Verde'), hex: '#0dbd8b', strong: '#059669', soft: 'rgba(13, 189, 139, 0.12)' },
    { nome: t('Laranja'), hex: '#ea580c', strong: '#c2410c', soft: 'rgba(234, 88, 12, 0.12)' }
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
    toast(t('Cor alterada para {nome}', { nome: c.nome }), 'ok')
  }

  function salvarRespostaAuto() {
    localStorage.setItem('pontolan_auto_reply', respostaAuto.trim())
    toast(t('Resposta automática salva'), 'ok')
  }

  async function mudarAutoAway(valor) {
    const anterior = autoAwayMin
    autoAwayMin = valor
    try {
      await api.definirAutoAway(valor)
      toast(t('Status automático por inatividade atualizado'), 'ok')
      await onatualizar()
    } catch (err) {
      autoAwayMin = anterior
      toast(err, 'erro')
    }
  }
  let salvando = $state(false)
  let checandoUpdate = $state(false)
  let carregado = false

  $effect(() => {
    if (aberto && !carregado && status?.nome) {
      nome = status.nome
      invisivel = !!status.invisivel
      autoAwayMin = Number.isFinite(status.auto_away_min) ? status.auto_away_min : 5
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
          ? t('Modo Invisível ativado — você não aparece mais na busca automática da rede')
          : t('Modo Visível ativado — computadores da rede podem descobrir este PC'),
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
      toast(t('nome atualizado'), 'ok')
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
      localStorage.setItem('pontolan_remote_pass', s)
      toast(t('senha de acesso remoto salva'), 'ok')
    } else {
      localStorage.removeItem('pontolan_remote_pass')
      toast(t('senha de acesso remoto removida (sempre pedir permissão)'), 'ok')
    }
  }

  async function exportarBackup() {
    try {
      const caminho = await api.exportarContatos()
      toast(t('Backup salvo em: {caminho}', { caminho: caminho }), 'ok')
    } catch (e) {
      toast(t('Erro ao exportar backup: {erro}', { erro: e }), 'erro')
    }
  }

  async function importarBackup() {
    try {
      const caminho = await open({
        multiple: false,
        title: t('Importar backup do PontoLAN'),
        filters: [{ name: t('Backup JSON'), extensions: ['json', 'csv'] }]
      })
      if (!caminho || typeof caminho !== 'string') return
      await api.importarContatos(caminho)
      toast(t('Backup importado com sucesso!'), 'ok')
      await onatualizar()
    } catch (e) {
      toast(t('Erro ao importar backup: {erro}', { erro: e }), 'erro')
    }
  }

  let diagnostico = $state(null)
  let diagnosticando = $state(false)

  async function rodarDiagnostico() {
    diagnosticando = true
    try {
      diagnostico = await api.diagnosticoSistema()
    } catch (e) {
      toast(String(e), 'erro')
    } finally {
      diagnosticando = false
    }
  }

  async function exportarDiagnostico() {
    try {
      const r = await api.exportarDiagnostico()
      toast(t('Diagnóstico salvo em: {caminho}', { caminho: r.caminho }), 'ok')
    } catch (e) {
      toast(String(e), 'erro')
    }
  }

  async function verificarAtualizacao() {
    if (checandoUpdate) return
    checandoUpdate = true
    try {
      const update = await check()
      if (!update) {
        toast(t('Você já está na versão mais recente do PontoLAN!'), 'ok')
        return
      }
      toast(t('Atualização {versao} encontrada! Baixando e instalando...', { versao: update.version }), 'ok')
      await update.downloadAndInstall()
      if (!navigator.userAgent.includes('Windows')) {
        await relaunch()
      }
    } catch (e) {
      toast(t('Não foi possível verificar atualizações: {erro}', { erro: e }), 'erro')
    } finally {
      checandoUpdate = false
    }
  }

  async function copiar(valor, rotulo) {
    try {
      await navigator.clipboard.writeText(valor)
      toast(t('{rotulo} copiado', { rotulo: rotulo }), 'ok')
    } catch {
      toast(t('não consegui copiar'), 'erro')
    }
  }
</script>

<Modal titulo="Configurações do PontoLAN" {aberto} {onfechar} largura="680px">
  <div class="set-tabs" role="tablist" aria-label="{t('Categorias de configurações')}">
    <button type="button" class="set-tab" class:ativo={secao === 'conta'} onclick={() => (secao = 'conta')}>
      {t('👤 Conta')}
    </button>
    <button type="button" class="set-tab" class:ativo={secao === 'privacidade'} onclick={() => (secao = 'privacidade')}>
      {t('🛡️ Privacidade e Rede')}
    </button>
    <button type="button" class="set-tab" class:ativo={secao === 'sistema'} onclick={() => (secao = 'sistema')}>
      {t('⚙️ Sistema')}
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
            alt="{t('Foto de perfil')}"
            style="width:100%;height:100%;object-fit:cover;display:block"
          />
        {:else}
          {(nome || status?.nome || 'PL').slice(0, 2).toUpperCase()}
        {/if}
      </div>
      <div class="info">
        <strong>{t('Foto de perfil')}</strong>
        <div style="display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin-top:6px">
          <label class="btn primario" style="cursor:pointer;display:inline-flex;align-items:center;padding:6px 12px;font-size:12px">
            {t('📁 Escolher foto')}
            <input type="file" accept="image/*" onchange={escolherAvatar} style="display:none" />
          </label>
          <button type="button" class="btn-ghost" onclick={abrirCamera} style="padding:6px 10px;font-size:12px">
            {t('📷 Tirar foto')}
          </button>
          {#if avatarAtual}
            <button type="button" class="btn-ghost" onclick={removerAvatar} style="padding:6px 10px;font-size:12px">
              {t('Remover')}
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
              <button type="button" class="btn primario" onclick={capturarFoto}>{t('📸 Capturar')}</button>
              <button type="button" class="btn-ghost" onclick={fecharCamera}>{t('Cancelar')}</button>
            </div>
          </div>
        {/if}
      </div>
    </div>

    <form onsubmit={salvar}>
      <div class="campo">
        <label for="aj-nome">{t('Nome desta máquina')}</label>
        <input
          id="aj-nome"
          bind:value={nome}
          placeholder="{t('farmacia')}"
          autocomplete="off"
          spellcheck="false"
        />
      </div>
      <button class="btn primario" type="submit" disabled={!nome.trim() || salvando}>
        {t('Salvar nome')}
      </button>
    </form>

    <p class="muted" style="margin:10px 0 16px">
      {t('Nome exibido aos outros computadores da rede (alterações sincronizam automaticamente com seus contatos).')}
    </p>

    <div class="agenda-lista">
      <div class="agenda-item">
        <div class="info">
          <strong>{t('Fingerprint da identidade')}</strong>
          <span style="overflow-wrap:anywhere">{fingerprint}</span>
        </div>
        <button class="btn-ghost" onclick={() => copiar(fingerprint, 'fingerprint')}>
          {t('Copiar')}
        </button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Modo de cores')}</strong>
          <span>{temaEscuro ? t('Modo Escuro (Carbono Neutro) ativo') : t('Modo Claro padrão ativo')}</span>
        </div>
        <button type="button" class="btn-ghost" onclick={onTema}>
          {temaEscuro ? t('☀️ Mudar para Claro') : t('🌙 Mudar para Escuro')}
        </button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Cor de destaque')}</strong>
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

  {:else if secao === 'privacidade'}
    <div class="agenda-lista">
      <div class="agenda-item set-priv-card">
        <div class="info">
          <strong>{t('🕵️ Modo Invisível (Ficar fora da rede)')}</strong>
          <span>
            {#if invisivel}
              {t('Ativado — este computador está oculto na busca automática da LAN. Outros PCs só conseguem conversar se souberem seu IP e você aceitar o pedido.')}
            {:else}
              {t('Desativado — este computador aparece normalmente na descoberta automática da rede local.')}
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
          {invisivel ? t('✓ Invisível (Ativo)') : t('Ativar invisível')}
        </button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Resposta automática (Ausente / Ocupado)')}</strong>
          <input
            bind:value={respostaAuto}
            placeholder="{t('Deixe vazio para desativar')}"
            style="margin-top:6px;width:100%"
          />
        </div>
        <button class="btn-ghost" onclick={salvarRespostaAuto}>{t('Salvar')}</button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Status automático por inatividade')}</strong>
          <span style="display:block;margin-top:2px">
            {t('Fica como Ocupado depois de um período sem atividade (mouse/teclado) e volta a Disponível quando a atividade é retomada. Funciona mesmo com o aplicativo minimizado.')}
          </span>
          <select
            value={autoAwayMin}
            onchange={(e) => mudarAutoAway(Number(e.target.value))}
            aria-label="{t('Status automático por inatividade')}"
            style="margin-top:8px;width:100%"
          >
            <option value={0}>{t('Desativado')}</option>
            <option value={5}>{t('5 minutos (recomendado)')}</option>
            <option value={10}>{t('10 minutos')}</option>
          </select>
        </div>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('🔐 Senha de acesso remoto (opcional)')}</strong>
          <span style="display:block;margin-top:2px">
            {t('Se configurada, quem souber a senha conecta direto sem pedir confirmação na tela.')}
          </span>
          <input
            type="password"
            bind:value={senhaRemota}
            placeholder="{t('Deixe vazio para sempre pedir permissão')}"
            style="margin-top:8px;width:100%"
          />
        </div>
        <button class="btn-ghost" onclick={salvarSenhaRemota}>{t('Salvar senha')}</button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('🛡️ Proteção contra vírus nas transferências')}</strong>
          <span>
            {t('Ativa em 3 camadas: varredura automática pelo Windows Defender, bloqueio de extensão dupla falsa (ex.: .pdf.exe) e Modo Protegido (Zone.Identifier) em documentos.')}
          </span>
        </div>
        <span class="tag ok">{t('3 camadas')}</span>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Porta de escuta')}</strong>
          <span>{porta}{t('/TCP')}</span>
        </div>
        <span class="tag ok">{t('ativa')}</span>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Endereços IP desta máquina')}</strong>
          <span>{ips.length ? ips.join(' · ') : t('sem rede detectada')}</span>
        </div>
        {#if ips[0]}
          <button class="btn-ghost" onclick={() => copiar(ips[0], 'IP')}>{t('Copiar IP')}</button>
        {/if}
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Conexões ativas')}</strong>
          <span>{online} {t('computador(es) online')}</span>
        </div>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Pasta das conversas e banco de dados')}</strong>
          <span style="overflow-wrap:anywhere">{dados}</span>
        </div>
        <button class="btn-ghost" onclick={() => copiar(dados, 'caminho')}>{t('Copiar')}</button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Backup de contatos e agenda')}</strong>
          <span>{t('Exporte ou importe sua agenda ao formatar ou trocar de computador')}</span>
        </div>
        <div style="display:flex;gap:6px">
          <button class="btn-ghost" onclick={exportarBackup}>{t('Exportar')}</button>
          <button class="btn-ghost" onclick={importarBackup}>{t('Importar')}</button>
        </div>
      </div>
    </div>

    <p class="muted">
      {t('Se outra máquina não conectar por IP, confirme se a porta')} {porta}{t('/TCP está liberada na rede privada do Windows.')}
    </p>

  {:else if secao === 'sistema'}
    <div class="agenda-lista">
      <div class="agenda-item">
        <div class="info">
          <strong>{t('Idioma do aplicativo')}</strong>
          <span>{t('Escolha o idioma da interface, dos efeitos pixel e das buscas.')}</span>
          <div class="set-idiomas" role="group" aria-label="{t('Idioma')}">
            {#each IDIOMAS as op (op.id)}
              <button
                type="button"
                class="set-idioma"
                class:ativo={idiomaAtual === op.id}
                aria-pressed={idiomaAtual === op.id}
                onclick={() => definirIdioma(op.id)}
              >
                {op.bandeira} {op.nome}
              </button>
            {/each}
          </div>
        </div>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Versão e atualizações')}</strong>
          <span>{t('PontoLAN')} {versao}</span>
        </div>
        <button class="btn primario" onclick={verificarAtualizacao} disabled={checandoUpdate}>
          {checandoUpdate ? t('Verificando...') : t('Verificar atualização')}
        </button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Diagnóstico do sistema')}</strong>
          <span>{t('Verifica pasta de dados, banco, identidade, rede e logs, e gera um pacote ZIP sem senhas nem conversas.')}</span>
          {#if diagnostico}
            <ul class="diag-lista">
              {#each diagnostico.checks as c (c.nome)}
                <li class:falha={!c.ok}>{c.ok ? '✓' : '✗'} {c.nome}: {c.detalhe}</li>
              {/each}
            </ul>
          {/if}
        </div>
        <div style="display:flex;gap:6px;flex-wrap:wrap;flex-shrink:0">
          <button type="button" class="btn-ghost" onclick={rodarDiagnostico} disabled={diagnosticando}>
            {diagnosticando ? t('Verificando...') : t('Testar')}
          </button>
          <button type="button" class="btn-ghost" onclick={exportarDiagnostico}>{t('Exportar diagnóstico')}</button>
        </div>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Inicialização com o Windows')}</strong>
          <span>{t('O PontoLAN inicia automaticamente ao ligar o computador em modo de instância única.')}</span>
        </div>
        <span class="tag ok">{t('ativo')}</span>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Sobre o PontoLAN')}</strong>
          <span>{t('Chat P2P para rede local, sem conta e sem servidor central.')}</span>
        </div>
        <span class="tag">{t('v')}{versao}</span>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Termos de Uso e Política de Privacidade')}</strong>
          <span>{t('Versão {versao} — leia os termos e a política de privacidade do PontoLAN.', { versao: VERSAO_TERMOS })}</span>
        </div>
        <button type="button" class="btn-ghost" onclick={ontermos}>{t('Ler termos')}</button>
      </div>

      <div class="agenda-item">
        <div class="info">
          <strong>{t('Licença do software')}</strong>
          <span>{t('Software livre sob AGPL-3.0-or-later. O código-fonte está disponível em {url}.', { url: FONTE_URL })}</span>
        </div>
        <button type="button" class="btn-ghost" onclick={() => copiar(FONTE_URL, 'link')}>{t('Copiar link')}</button>
      </div>
    </div>
  {/if}

  {#snippet rodape()}
    <button class="btn primario" onclick={onfechar}>{t('Fechar')}</button>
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
  .diag-lista {
    margin: 8px 0 0;
    padding-left: 16px;
    font-size: 12px;
    color: var(--muted);
  }
  .diag-lista .falha {
    color: var(--danger);
  }
  .set-idiomas {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 8px;
  }
  .set-idioma {
    padding: 6px 12px;
    border-radius: 999px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--muted);
    background: var(--bg-soft);
    border: 1px solid var(--border);
    cursor: pointer;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .set-idioma:hover {
    color: var(--text);
    border-color: var(--accent);
  }
  .set-idioma.ativo {
    background: var(--accent);
    color: #ffffff;
    border-color: var(--accent);
  }
</style>
