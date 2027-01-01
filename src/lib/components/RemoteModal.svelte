<script>
  import { t } from '../i18n.svelte.js'
  import { onDestroy } from 'svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { desktopDir } from '@tauri-apps/api/path'
  import { api } from '../api.js'
  import { tamanho } from '../format.js'

  let {
    contato = null,
    ofertas = [],
    progressos = {},
    onAceitarArquivo = async () => {},
    onRecusarArquivo = async () => {},
    onAviso = () => {},
    onErro = () => {}
  } = $props()

  let modo = $state(null) // null | 'pedindo' | 'recebido' | 'controlando' | 'compartilhando'
  let par = $state(null)
  let pedido = $state(null)
  let senhaInput = $state('')
  let streamLocal = $state(null)
  let streamRemoto = $state(null)
  let frameRemoto = $state('')
  let modoNativo = $state(false)
  let videoEl = $state(null)
  let imgEl = $state(null)
  let pc = null
  let loopCapturaAtivo = false

  const ofertasSessao = $derived(
    par ? ofertas.filter((o) => o.contato === par) : []
  )

  const progressosSessao = $derived(
    par ? Object.values(progressos).filter((p) => p?.contato === par && p.total > 0 && p.enviado < p.total) : []
  )

  export function parAtivo() {
    return modo === 'controlando' || modo === 'compartilhando' ? par : null
  }

  async function enviarArquivoSessao() {
    if (!par) return
    try {
      const defaultPath = await desktopDir().catch(() => undefined)
      const escolha = await open({
        multiple: true,
        title: t('Enviar arquivo para {nome}', { nome: par }),
        defaultPath,
        filters: [{ name: t('Todos os arquivos (*.*)'), extensions: ['*'] }]
      })
      if (!escolha) return
      const caminhos = Array.isArray(escolha) ? escolha : [escolha]
      for (const c of caminhos) {
        await api.enviarCaminho(par, c)
      }
      onAviso(t('Arquivo(s) enviado(s) para {nome}', { nome: par }))
    } catch (e) {
      if (e) onErro(String(e))
    }
  }

  async function enviarPastaSessao() {
    if (!par) return
    try {
      const defaultPath = await desktopDir().catch(() => undefined)
      const escolha = await open({
        directory: true,
        multiple: false,
        title: t('Enviar pasta para {nome}', { nome: par }),
        defaultPath
      })
      if (!escolha) return
      const caminho = Array.isArray(escolha) ? escolha[0] : escolha
      await api.enviarCaminho(par, caminho)
      onAviso(t('Pasta enviada para {nome}', { nome: par }))
    } catch (e) {
      if (e) onErro(String(e))
    }
  }

  $effect(() => {
    if (videoEl && streamRemoto) {
      videoEl.srcObject = streamRemoto
      videoEl.play?.().catch(() => {})
    }
  })

  export function solicitar(alvo) {
    par = alvo
    senhaInput = ''
    modo = 'pedindo'
  }

  async function enviarPedido() {
    if (!par) return
    await api.enviarSinalRemoto(par, {
      tipo: 'request',
      senha: senhaInput.trim()
    })
    onAviso(t('Pedido de acesso remoto enviado para {nome}', { nome: par }))
  }

  export async function processarSinal(nome, sinal) {
    if (!sinal?.tipo) return

    if (sinal.tipo === 'request') {
      const senhaLocal = localStorage.getItem('pontolan_remote_pass') || ''
      if (senhaLocal && sinal.senha === senhaLocal) {
        await aceitar(nome)
        return
      }
      pedido = { nome }
      par = nome
      modo = 'recebido'
      return
    }

    if (sinal.tipo === 'reject') {
      onAviso(t('{nome} recusou o acesso remoto', { nome: nome }))
      limpar()
      return
    }

    if (sinal.tipo === 'stop') {
      onAviso(t('Sessão de acesso remoto encerrada'))
      limpar()
      return
    }

    if (sinal.tipo === 'native-start') {
      par = nome
      modoNativo = true
      modo = 'controlando'
      return
    }

    if (sinal.tipo === 'frame' && sinal.data) {
      if (modo !== 'controlando') {
        par = nome
        modoNativo = true
        modo = 'controlando'
      }
      frameRemoto = sinal.data
      return
    }

    if (sinal.tipo === 'offer') {
      par = nome
      modo = 'controlando'
      pc = new RTCPeerConnection({ iceServers: [] })
      pc.addTransceiver('video', { direction: 'recvonly' })
      pc.ontrack = (ev) => {
        if (ev.streams?.[0]) streamRemoto = ev.streams[0]
      }
      pc.onicecandidate = (ev) => {
        if (ev.candidate) {
          api.enviarSinalRemoto(nome, { tipo: 'ice', candidate: ev.candidate.toJSON() })
        }
      }
      await pc.setRemoteDescription({ type: 'offer', sdp: sinal.sdp })
      const answer = await pc.createAnswer()
      await pc.setLocalDescription(answer)
      await api.enviarSinalRemoto(nome, { tipo: 'answer', sdp: answer.sdp })
      return
    }

    if (sinal.tipo === 'answer' && pc) {
      await pc.setRemoteDescription({ type: 'answer', sdp: sinal.sdp })
      return
    }

    if (sinal.tipo === 'ice' && pc && sinal.candidate) {
      try {
        await pc.addIceCandidate(sinal.candidate)
      } catch {}
    }
  }

  async function iniciarLoopNativo(alvo) {
    loopCapturaAtivo = true
    await api.enviarSinalRemoto(alvo, { tipo: 'native-start' }).catch(() => {})
    while (loopCapturaAtivo && modo === 'compartilhando' && par === alvo) {
      const inicio = Date.now()
      try {
        const data = await api.capturarTela()
        if (!loopCapturaAtivo) break
        await api.enviarSinalRemoto(alvo, { tipo: 'frame', data })
      } catch {
        // try again on the next cycle
      }
      const gasto = Date.now() - inicio
      const espera = Math.max(30, 85 - gasto)
      await new Promise((r) => setTimeout(r, espera))
    }
  }

  async function aceitar(alvo) {
    // 1) Tries native full-screen capture on Windows (without opening a screen picker popup!)
    try {
      const primeiroFrame = await api.capturarTela()
      par = alvo
      pedido = null
      modoNativo = true
      modo = 'compartilhando'
      await api.enviarSinalRemoto(alvo, { tipo: 'native-start' })
      await api.enviarSinalRemoto(alvo, { tipo: 'frame', data: primeiroFrame })
      iniciarLoopNativo(alvo)
      return
    } catch {
      // Outside Windows or native capture error: falls back to WebRTC
    }

    try {
      streamLocal = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: false })
      par = alvo
      pedido = null
      modoNativo = false
      modo = 'compartilhando'
      pc = new RTCPeerConnection({ iceServers: [] })
      streamLocal.getTracks().forEach((t) => {
        t.onended = () => encerrar()
        pc.addTrack(t, streamLocal)
      })
      pc.onicecandidate = (ev) => {
        if (ev.candidate) {
          api.enviarSinalRemoto(alvo, { tipo: 'ice', candidate: ev.candidate.toJSON() })
        }
      }
      const offer = await pc.createOffer()
      await pc.setLocalDescription(offer)
      await api.enviarSinalRemoto(alvo, { tipo: 'offer', sdp: offer.sdp })
    } catch (e) {
      onErro(t('Não foi possível compartilhar a tela: {erro}', { erro: e?.message || e }))
      recusar()
    }
  }

  function recusar() {
    if (pedido?.nome) {
      api.enviarSinalRemoto(pedido.nome, { tipo: 'reject' }).catch(() => {})
    }
    limpar()
  }

  export function encerrar() {
    if (par) {
      api.enviarSinalRemoto(par, { tipo: 'stop' }).catch(() => {})
    }
    limpar()
  }

  function limpar() {
    loopCapturaAtivo = false
    streamLocal?.getTracks().forEach((t) => t.stop())
    streamLocal = null
    streamRemoto = null
    frameRemoto = ''
    modoNativo = false
    pc?.close()
    pc = null
    pedido = null
    par = null
    modo = null
  }

  function coords(e) {
    const alvoEl = modoNativo ? imgEl : videoEl
    if (!alvoEl) return { x: 0, y: 0 }
    const r = alvoEl.getBoundingClientRect()
    return {
      x: Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)),
      y: Math.max(0, Math.min(1, (e.clientY - r.top) / r.height))
    }
  }

  function onMove(e) {
    if (modo !== 'controlando' || !par || !(modoNativo ? imgEl : videoEl)) return
    const { x, y } = coords(e)
    api.enviarEntradaRemota(par, { tipo: 'move', x, y }).catch(() => {})
  }

  function onDown(e) {
    if (modo !== 'controlando' || !par) return
    api.enviarEntradaRemota(par, { tipo: 'down', botao: e.button }).catch(() => {})
  }

  function onUp(e) {
    if (modo !== 'controlando' || !par) return
    api.enviarEntradaRemota(par, { tipo: 'up', botao: e.button }).catch(() => {})
  }

  function onWheel(e) {
    if (modo !== 'controlando' || !par) return
    api.enviarEntradaRemota(par, { tipo: 'wheel', dy: Math.sign(e.deltaY) * -2 }).catch(() => {})
  }

  function onKey(e) {
    if (modo !== 'controlando' || !par) return
    e.preventDefault()
    api.enviarEntradaRemota(par, { tipo: 'key', tecla: e.key }).catch(() => {})
  }

  onDestroy(() => limpar())
</script>

{#if modo === 'pedindo'}
  <div class="rem-overlay">
    <div class="rem-card">
      <h3>{t('Acesso remoto —')} {par}</h3>
      <p>{t('Informe a senha do computador remoto (se configurada) ou deixe em branco para pedir permissão na tela.')}</p>
      <input type="password" bind:value={senhaInput} placeholder="{t('Senha de acesso (opcional)')}" />
      <div class="rem-actions">
        <button class="btn-ok" onclick={enviarPedido}>{t('Solicitar acesso')}</button>
        <button class="btn-cancel" onclick={limpar}>{t('Cancelar')}</button>
      </div>
    </div>
  </div>
{:else if modo === 'recebido' && pedido}
  <div class="rem-overlay">
    <div class="rem-card">
      <h3>{t('Pedido de acesso remoto')}</h3>
      <p><strong>{pedido.nome}</strong> {t('pediu para ver e controlar este computador.')}</p>
      <div class="rem-actions">
        <button class="btn-ok" onclick={() => aceitar(pedido.nome)}>{t('Permitir')}</button>
        <button class="btn-danger" onclick={recusar}>{t('Recusar')}</button>
      </div>
    </div>
  </div>
{:else if modo === 'compartilhando'}
  <div class="rem-banner-wrap">
    <div class="rem-banner">
      <span>{t('Compartilhando tela com')} <strong>{par}</strong> {t('(controle remoto ativo)')}</span>
      <button type="button" class="btn-file" onclick={enviarArquivoSessao} title="{t('Enviar arquivo para quem está acessando')}">
        {t('📄 Enviar arquivo')}
      </button>
      <button type="button" class="btn-file" onclick={enviarPastaSessao} title="{t('Enviar pasta (.zip)')}">
        {t('📁 Pasta')}
      </button>
      <button class="btn-danger" onclick={encerrar}>{t('Encerrar acesso')}</button>
    </div>
    {#each ofertasSessao as o (o.id)}
      <div class="rem-file-toast">
        <span>📥 <strong>{o.nome}</strong> ({tamanho(o.tamanho)}{t(') de')} {par}</span>
        <div style="display:flex;gap:6px">
          <button type="button" class="btn-ok" style="padding:5px 10px;font-size:12px" onclick={() => onAceitarArquivo(o)}>
            {t('✅ Aceitar')}
          </button>
          <button type="button" class="btn-cancel" style="padding:5px 10px;font-size:12px" onclick={() => onRecusarArquivo(o)}>
            {t('Recusar')}
          </button>
        </div>
      </div>
    {/each}
    {#each progressosSessao as p (p.id)}
      <div class="rem-file-toast">
        <span>{t('⏳ Transferindo...')} {Math.round((p.enviado / p.total) * 100)}%</span>
      </div>
    {/each}
  </div>
{:else if modo === 'controlando'}
  <div class="rem-overlay">
    <div class="rem-stage">
      <div class="rem-header">
        <span>{t('Controlando:')} <strong>{par}</strong></span>
        <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
          <button type="button" class="btn-file" onclick={enviarArquivoSessao} title="Enviar arquivo desta máquina para {par}">
            {t('📤 Enviar arquivo')}
          </button>
          <button type="button" class="btn-file" onclick={enviarPastaSessao} title="Enviar pasta (.zip) para {par}">
            {t('📁 Enviar pasta')}
          </button>
          <button class="btn-danger" onclick={encerrar}>{t('Encerrar')}</button>
        </div>
      </div>
      {#if ofertasSessao.length > 0 || progressosSessao.length > 0}
        <div class="rem-files-bar">
          {#each ofertasSessao as o (o.id)}
            <div class="rem-file-chip">
              <span>📥 <strong>{o.nome}</strong> ({tamanho(o.tamanho)})</span>
              <button type="button" class="btn-ok" style="padding:4px 10px;font-size:12px" onclick={() => onAceitarArquivo(o)}>
                {t('✅ Aceitar em Downloads')}
              </button>
              <button type="button" class="btn-cancel" style="padding:4px 10px;font-size:12px" onclick={() => onRecusarArquivo(o)}>
                {t('Recusar')}
              </button>
            </div>
          {/each}
          {#each progressosSessao as p (p.id)}
            <div class="rem-file-chip">
              <span>⏳ {p.direcao === 'enviada' ? 'Enviando' : 'Recebendo'}: {Math.round((p.enviado / p.total) * 100)}%</span>
            </div>
          {/each}
        </div>
      {/if}
      <!-- The remote screen behaves like an application surface and captures input. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <div
        class="rem-screen"
        role="application"
        tabindex="0"
        aria-label={t('Tela remota de {nome}', { nome: par })}
        onmousemove={onMove}
        onmousedown={onDown}
        onmouseup={onUp}
        onwheel={onWheel}
        onkeydown={onKey}
        oncontextmenu={(e) => e.preventDefault()}
      >
        {#if modoNativo}
          <img
            bind:this={imgEl}
            src={frameRemoto}
            alt=""
            aria-hidden="true"
            draggable="false"
            class="rem-video"
          />
        {:else}
          <video
            bind:this={videoEl}
            autoplay
            playsinline
            class="rem-video"
            aria-hidden="true"
          ></video>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .rem-overlay {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1000;
  }
  .rem-card {
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 12px;
    padding: 20px;
    width: 380px;
    color: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .rem-card input {
    padding: 10px 12px;
    border: 1px solid #cbd5e1;
    border-radius: 8px;
    font-size: 14px;
  }
  .rem-stage {
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 12px;
    padding: 12px;
    width: min(1100px, 95vw);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .rem-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    color: #0f172a;
  }
  .rem-screen {
    width: 100%;
    border-radius: 8px;
    outline: none;
  }
  .rem-screen:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .rem-video {
    display: block;
    width: 100%;
    max-height: 78vh;
    background: #0f172a;
    border-radius: 8px;
    outline: none;
    cursor: crosshair;
    pointer-events: none;
  }
  .rem-banner-wrap {
    position: fixed;
    bottom: 16px;
    right: 16px;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
    z-index: 1000;
  }
  .rem-banner {
    background: var(--panel, #ffffff);
    border: 2px solid var(--accent);
    border-radius: 10px;
    padding: 10px 14px;
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    box-shadow: 0 10px 25px rgba(0, 0, 0, 0.14);
    color: var(--text, #0f172a);
  }
  .rem-files-bar {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 6px 8px;
    border-radius: 8px;
    background: var(--bg-soft, #f4f6fa);
    border: 1px solid var(--border, #e2e8f0);
  }
  .rem-file-chip,
  .rem-file-toast {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--panel, #ffffff);
    border: 1px solid var(--border, #e2e8f0);
    color: var(--text, #0f172a);
    font-size: 12.5px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.08);
  }
  .btn-file {
    background: var(--bg-soft, #f1f5f9);
    color: var(--text, #0f172a);
    border: 1px solid var(--border, #cbd5e1);
    font-size: 12.5px;
    padding: 6px 11px;
  }
  .btn-file:hover {
    border-color: var(--accent);
  }
  .rem-actions {
    display: flex;
    gap: 10px;
    justify-content: flex-end;
  }
  button {
    border: none;
    border-radius: 8px;
    padding: 8px 14px;
    font-weight: 600;
    cursor: pointer;
  }
  .btn-ok { background: var(--accent); color: #ffffff; }
  .btn-cancel { background: #e2e8f0; color: #0f172a; }
  .btn-danger { background: #dc2626; color: #ffffff; }
</style>

