<script>
  import { onDestroy } from 'svelte'
  import { api } from '../api.js'

  let {
    contato = null,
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
    onAviso(`Pedido de acesso remoto enviado para ${par}`)
  }

  export async function processarSinal(nome, sinal) {
    if (!sinal?.tipo) return

    if (sinal.tipo === 'request') {
      const senhaLocal = localStorage.getItem('cais_remote_pass') || ''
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
      onAviso(`${nome} recusou o acesso remoto`)
      limpar()
      return
    }

    if (sinal.tipo === 'stop') {
      onAviso('Sessão de acesso remoto encerrada')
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
        // tenta no próximo ciclo
      }
      const gasto = Date.now() - inicio
      const espera = Math.max(30, 85 - gasto)
      await new Promise((r) => setTimeout(r, espera))
    }
  }

  async function aceitar(alvo) {
    // 1) Tenta captura nativa da tela inteira no Windows (sem abrir popup de escolher tela!)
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
      // Fora do Windows ou erro na captura nativa: cai no fallback WebRTC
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
      onErro(`Não foi possível compartilhar a tela: ${e?.message || e}`)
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
      <h3>Acesso remoto — {par}</h3>
      <p>Informe a senha do computador remoto (se configurada) ou deixe em branco para pedir permissão na tela.</p>
      <input type="password" bind:value={senhaInput} placeholder="Senha de acesso (opcional)" />
      <div class="rem-actions">
        <button class="btn-ok" onclick={enviarPedido}>Solicitar acesso</button>
        <button class="btn-cancel" onclick={limpar}>Cancelar</button>
      </div>
    </div>
  </div>
{:else if modo === 'recebido' && pedido}
  <div class="rem-overlay">
    <div class="rem-card">
      <h3>Pedido de acesso remoto</h3>
      <p><strong>{pedido.nome}</strong> pediu para ver e controlar este computador.</p>
      <div class="rem-actions">
        <button class="btn-ok" onclick={() => aceitar(pedido.nome)}>Permitir</button>
        <button class="btn-danger" onclick={recusar}>Recusar</button>
      </div>
    </div>
  </div>
{:else if modo === 'compartilhando'}
  <div class="rem-banner">
    <span>Compartilhando tela com <strong>{par}</strong> (controle remoto ativo)</span>
    <button class="btn-danger" onclick={encerrar}>Encerrar acesso</button>
  </div>
{:else if modo === 'controlando'}
  <div class="rem-overlay">
    <div class="rem-stage">
      <div class="rem-header">
        <span>Controlando: <strong>{par}</strong></span>
        <button class="btn-danger" onclick={encerrar}>Encerrar</button>
      </div>
      {#if modoNativo}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex a11y_no_noninteractive_element_interactions -->
        <img
          bind:this={imgEl}
          src={frameRemoto}
          alt={`Tela remota de ${par}`}
          tabindex="0"
          draggable="false"
          class="rem-video"
          onmousemove={onMove}
          onmousedown={onDown}
          onmouseup={onUp}
          onwheel={onWheel}
          onkeydown={onKey}
          oncontextmenu={(e) => e.preventDefault()}
        />
      {:else}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <video
          bind:this={videoEl}
          autoplay
          playsinline
          tabindex="0"
          class="rem-video"
          onmousemove={onMove}
          onmousedown={onDown}
          onmouseup={onUp}
          onwheel={onWheel}
          onkeydown={onKey}
          oncontextmenu={(e) => e.preventDefault()}
        ></video>
      {/if}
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
  .rem-video {
    width: 100%;
    max-height: 78vh;
    background: #0f172a;
    border-radius: 8px;
    outline: none;
    cursor: crosshair;
  }
  .rem-banner {
    position: fixed;
    bottom: 16px;
    right: 16px;
    background: #ffffff;
    border: 2px solid var(--accent);
    border-radius: 10px;
    padding: 10px 16px;
    display: flex;
    align-items: center;
    gap: 12px;
    z-index: 1000;
    box-shadow: 0 10px 25px rgba(0, 0, 0, 0.12);
    color: #0f172a;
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

