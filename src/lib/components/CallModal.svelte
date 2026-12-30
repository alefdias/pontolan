<script>
  import { t } from '../i18n.svelte.js'
  import { onDestroy } from 'svelte'
  import { api } from '../api.js'

  const LIMITE_ICE = 200

  let {
    contato = null,
    chamadaAtiva = false,
    chamadaRecebida = null,
    comVideo = true,
    chatAberto = false,
    onAlternarChat = () => {},
    onEncerrar,
    onAtendida,
    onErro = () => {},
    onAviso = () => {}
  } = $props()

  let pc = null
  let atendendo = $state(false)
  let temCamera = $state(true)
  let streamLocal = $state(null)
  let streamRemoto = $state(null)
  let videoLocalEl = $state(null)
  let videoRemotoEl = $state(null)
  let mudo = $state(false)
  let cameraOff = $state(false)
  let telaCheia = $state(false)
  let compartilhandoTela = $state(false)
  let telaTrack = null
  let status = $state(t('Conectando...'))
  // Candidatos ICE que chegam antes de o peer local existir ou antes de a
  // oferta ser aplicada. Sem esta fila o lado que atende perde os candidatos
  // do chamador e a chamada fica eternamente em "Conectando".
  let icePendentes = []
  // Nome do peer da chamada em andamento; sobrevive mesmo sem conversa aberta.
  let parChamada = $state(null)

  $effect(() => {
    if (videoLocalEl && streamLocal) {
      videoLocalEl.srcObject = streamLocal
      videoLocalEl.play?.().catch(() => {})
    }
  })

  $effect(() => {
    if (videoRemotoEl && streamRemoto) {
      videoRemotoEl.srcObject = streamRemoto
      videoRemotoEl.play?.().catch(() => {})
    }
  })

  function mensagemErro(e) {
    const nome = e?.name || ''
    if (nome === 'NotAllowedError' || nome === 'PermissionDeniedError') {
      return t('permissão de microfone/câmera negada — permita o acesso e tente de novo')
    }
    if (nome === 'NotFoundError' || nome === 'DevicesNotFoundError') {
      return t('esta máquina não encontrou microfone ou câmera')
    }
    if (nome === 'NotReadableError' || nome === 'TrackStartError') {
      return t('microfone/câmera está em uso por outro programa')
    }
    if (nome === 'OverconstrainedError') {
      return t('a câmera não suporta o formato pedido')
    }
    if (nome === 'SecurityError') {
      return t('o sistema bloqueou o acesso a microfone/câmera')
    }
    return e?.message || t('não consegui iniciar o áudio/vídeo')
  }

  async function abrirMidia(video) {
    if (!navigator.mediaDevices?.getUserMedia) {
      throw new Error('este sistema não expõe microfone/câmera para o aplicativo')
    }
    const audio = { echoCancellation: true, noiseSuppression: true, autoGainControl: true }
    if (!video) {
      temCamera = false
      return navigator.mediaDevices.getUserMedia({ audio, video: false })
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        audio,
        video: { width: { ideal: 1280 }, height: { ideal: 720 } }
      })
      temCamera = stream.getVideoTracks().length > 0
      return stream
    } catch (e) {
      // Câmera ausente/ocupada não pode impedir a chamada: cai para voz.
      const semCamera = ['NotFoundError', 'NotReadableError', 'OverconstrainedError', 'AbortError']
      if (!semCamera.includes(e?.name)) throw e
      const stream = await navigator.mediaDevices.getUserMedia({ audio, video: false })
      temCamera = false
      onAviso?.(t('câmera indisponível nesta máquina — seguindo só com voz'))
      return stream
    }
  }

  export async function iniciar(alvo, video = true) {
    status = t('Chamando...')
    try {
      await prepararPeer(alvo, video, false)
      const offer = await pc.createOffer()
      await pc.setLocalDescription(offer)
      await api.enviarSinalChamada(alvo, {
        tipo: 'offer',
        sdp: offer.sdp,
        video: video && temCamera
      })
    } catch (e) {
      limpar()
      throw e
    }
  }

  export async function aceitar(alvo, offerSdp, video = true) {
    if (atendendo) return
    atendendo = true
    status = t('Atendendo…')
    try {
      // mantém os candidatos ICE que o chamador já mandou antes do clique
      await prepararPeer(alvo, video, true)
      await pc.setRemoteDescription({ type: 'offer', sdp: offerSdp })
      await drenarIce()
      const answer = await pc.createAnswer()
      await pc.setLocalDescription(answer)
      await api.enviarSinalChamada(alvo, { tipo: 'answer', sdp: answer.sdp })
      status = t('Em chamada (LAN)')
      onAtendida?.(video)
      await drenarIce()
    } catch (e) {
      limpar()
      onErro?.(mensagemErro(e))
    } finally {
      atendendo = false
    }
  }

  function doMesmoPar(quem) {
    if (!quem) return true
    if (parChamada) return quem === parChamada
    if (chamadaRecebida?.nome) return quem === chamadaRecebida.nome
    return false
  }

  export async function processarSinal(sinal, quem = null) {
    if (!sinal || !doMesmoPar(quem)) return

    if (sinal.tipo === 'hangup' || sinal.tipo === 'reject') {
      limpar()
      onEncerrar?.()
      return
    }

    if (sinal.tipo === 'ice') {
      if (!sinal.candidate) return
      if (!pc || !pc.remoteDescription) {
        if (icePendentes.length < LIMITE_ICE) icePendentes.push(sinal.candidate)
        return
      }
      try {
        await pc.addIceCandidate(sinal.candidate)
      } catch {
        // candidato duplicado/tardio
      }
      return
    }

    if (sinal.tipo === 'answer') {
      if (!pc || !sinal.sdp) return
      if (pc.signalingState !== 'have-local-offer') return
      try {
        await pc.setRemoteDescription({ type: 'answer', sdp: sinal.sdp })
        status = t('Em chamada (LAN)')
        await drenarIce()
      } catch {
        status = t('Falha ao conectar')
      }
    }
  }

  async function drenarIce() {
    if (!pc || !pc.remoteDescription) return
    const fila = icePendentes
    icePendentes = []
    for (const candidato of fila) {
      try {
        await pc.addIceCandidate(candidato)
      } catch {
        // candidato obsoleto
      }
    }
  }

  async function prepararPeer(alvo, video, manterIce) {
    const fila = manterIce ? icePendentes : []
    fecharMidia()
    if (!manterIce) icePendentes = []
    parChamada = alvo

    let stream = null
    try {
      stream = await abrirMidia(video)
    } catch {
      // Sem microfone/câmera: entra apenas para ouvir e ver a outra pessoa
      temCamera = false
      onAviso(t('Sem microfone/câmera — entrando apenas para ouvir e ver'))
    }
    streamLocal = stream

    // Intranet P2P direto: sem STUN/TURN para latência mínima
    pc = new RTCPeerConnection({ iceServers: [] })

    if (stream) {
      stream.getTracks().forEach((track) => {
        pc.addTrack(track, stream)
      })
    } else {
      pc.addTransceiver('audio', { direction: 'recvonly' })
      if (video) {
        pc.addTransceiver('video', { direction: 'recvonly' })
      }
    }

    pc.ontrack = (ev) => {
      if (ev.streams && ev.streams[0]) {
        streamRemoto = ev.streams[0]
        status = t('Em chamada (LAN)')
      }
    }

    pc.onicecandidate = (ev) => {
      if (ev.candidate) {
        api
          .enviarSinalChamada(alvo, { tipo: 'ice', candidate: ev.candidate.toJSON() })
          .catch(() => {})
      }
    }

    pc.onconnectionstatechange = () => {
      if (!pc) return
      const estado = pc.connectionState
      if (estado === 'disconnected' || estado === 'failed') {
        status = t('Conexão perdida')
        encerrar()
      }
    }
  }

  function alternarMudo() {
    if (!streamLocal) return
    mudo = !mudo
    streamLocal.getAudioTracks().forEach((t) => (t.enabled = !mudo))
  }

  function alternarCamera() {
    if (!streamLocal) return
    cameraOff = !cameraOff
    streamLocal.getVideoTracks().forEach((t) => (t.enabled = !cameraOff))
  }

  async function alternarTela() {
    if (!pc) return
    const sender = pc.getSenders().find((s) => s.track?.kind === 'video')
    if (compartilhandoTela) {
      telaTrack?.stop()
      telaTrack = null
      compartilhandoTela = false
      const camTrack = streamLocal?.getVideoTracks()?.[0] || null
      if (sender && camTrack) await sender.replaceTrack(camTrack)
      if (videoLocalEl && streamLocal) videoLocalEl.srcObject = streamLocal
      return
    }
    try {
      const ds = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: false })
      const track = ds.getVideoTracks()[0]
      if (!track) return
      telaTrack = track
      compartilhandoTela = true
      track.onended = () => {
        if (compartilhandoTela) alternarTela()
      }
      if (sender) {
        await sender.replaceTrack(track)
      } else {
        pc.addTrack(track, ds)
      }
      if (videoLocalEl) videoLocalEl.srcObject = ds
    } catch {
      onAviso(t('Compartilhamento de tela cancelado'))
    }
  }

  export function encerrar() {
    const par = parChamada || contato || chamadaRecebida?.nome
    if (par) {
      api.enviarSinalChamada(par, { tipo: 'hangup' }).catch(() => {})
    }
    limpar()
    onEncerrar?.()
  }

  function recusar() {
    const par = chamadaRecebida?.nome || parChamada
    if (par) {
      api.enviarSinalChamada(par, { tipo: 'reject' }).catch(() => {})
    }
    limpar()
    onEncerrar?.('recusada')
  }

  // Fecha apenas a mídia/peer, preservando a fila de ICE (usado ao atender).
  function fecharMidia() {
    if (streamLocal) {
      streamLocal.getTracks().forEach((t) => t.stop())
      streamLocal = null
    }
    streamRemoto = null
    if (pc) {
      pc.onicecandidate = null
      pc.ontrack = null
      pc.onconnectionstatechange = null
      pc.close()
      pc = null
    }
    mudo = false
    cameraOff = false
  }

  function limpar() {
    fecharMidia()
    icePendentes = []
    parChamada = null
    status = t('Conectando...')
  }

  function aoTecla(e) {
    if (e.key !== 'Escape') return
    if (chamadaRecebida) recusar()
    else if (chamadaAtiva) encerrar()
  }

  onDestroy(() => limpar())
</script>

<svelte:window onkeydown={aoTecla} />

{#if chamadaRecebida}
  <div class="call-overlay">
    <div
      class="call-card"
      role="dialog"
      aria-modal="true"
      aria-label={t('Chamada recebida de {nome}', { nome: chamadaRecebida.nome })}
    >
      <div class="call-title">{t('Chamada recebida')}</div>
      <div class="call-peer">{chamadaRecebida.nome}</div>
      <div class="call-sub">
        {chamadaRecebida.video ? t('Chamada de vídeo (LAN)') : t('Chamada de voz (LAN)')}
      </div>
      <div class="call-actions">
        <button
          class="btn-accept"
          disabled={atendendo}
          onclick={() => aceitar(chamadaRecebida.nome, chamadaRecebida.sdp, chamadaRecebida.video)}
        >
          {atendendo ? t('Atendendo…') : t('Atender')}
        </button>
        <button class="btn-hangup" onclick={recusar}>{t('Recusar')}</button>
      </div>
    </div>
  </div>
{:else if chamadaAtiva}
  <div class:call-overlay={telaCheia} class:call-dock={!telaCheia}>
    <div
      class="call-stage"
      class:docked={!telaCheia}
      role="region"
      aria-label={t('Chamada com {nome}', { nome: contato })}
    >
      <div class="call-header">
        <span>🎥 {parChamada || contato || t('chamada')}</span>
        <span class="call-status">{status}</span>
      </div>

      <div class="video-grid" class:docked={!telaCheia}>
        <video bind:this={videoRemotoEl} autoplay playsinline class="video-remote"></video>
        {#if comVideo && temCamera}
          <video bind:this={videoLocalEl} autoplay playsinline muted class="video-local"></video>
        {/if}
      </div>

      <div class="call-actions">
        <button class="btn-ctrl" onclick={alternarMudo}>
          {mudo ? t('Ativar mic') : t('Silenciar')}
        </button>
        {#if comVideo && temCamera}
          <button class="btn-ctrl" onclick={alternarCamera}>
            {cameraOff ? t('Ligar câmera') : t('Desligar câmera')}
          </button>
        {/if}
        <button class="btn-ctrl" onclick={alternarTela}>
          {compartilhandoTela ? t('Parar tela') : t('🖥️ Tela')}
        </button>
        {#if !telaCheia}
          <button
            class="btn-ctrl"
            style={chatAberto ? 'background:var(--accent);color:#ffffff' : ''}
            onclick={onAlternarChat}
          >
            💬 {chatAberto ? t('Ocultar chat') : t('Chat')}
          </button>
        {/if}
        <button class="btn-ctrl" onclick={() => (telaCheia = !telaCheia)}>
          {telaCheia ? t('⤡ Voltar à janela') : t('⤢ Tela cheia')}
        </button>
        <button class="btn-hangup" onclick={encerrar}>{t('Encerrar')}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .call-overlay {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 999;
  }
  .call-dock {
    width: 100%;
    flex: 1;
    min-width: 0;
    min-height: 0;
    height: 100%;
    padding: 12px 14px;
    background: var(--bg);
    display: flex;
    flex-direction: column;
  }
  .call-stage.docked {
    width: 100%;
    flex: 1;
    min-height: 0;
    padding: 12px 14px;
    border-radius: 12px;
    gap: 10px;
  }
  .video-grid.docked {
    aspect-ratio: auto;
    flex: 1;
    min-height: 0;
  }
  .call-card,
  .call-stage {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 20px;
    color: var(--text);
  }
  .call-card {
    width: 340px;
    text-align: center;
  }
  .call-stage {
    width: min(860px, 92vw);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .call-header {
    display: flex;
    justify-content: space-between;
    font-weight: 600;
  }
  .call-status {
    color: var(--accent);
    font-size: 0.9rem;
  }
  .call-title {
    color: #9aa8b8;
    font-size: 0.9rem;
  }
  .call-peer {
    font-size: 1.4rem;
    font-weight: 700;
    margin: 8px 0 4px;
  }
  .call-sub {
    color: #9aa8b8;
    margin-bottom: 16px;
  }
  .video-grid {
    position: relative;
    background: #0b0f14;
    border-radius: 8px;
    overflow: hidden;
    aspect-ratio: 16 / 9;
  }
  .video-remote {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .video-local {
    position: absolute;
    right: 12px;
    bottom: 12px;
    width: 180px;
    border-radius: 8px;
    border: 2px solid var(--accent);
    background: #171e28;
  }
  .call-actions {
    display: flex;
    justify-content: center;
    gap: 10px;
  }
  button {
    border: none;
    border-radius: 8px;
    padding: 10px 16px;
    min-height: 32px;
    font-weight: 600;
    cursor: pointer;
    color: #f3f6fa;
  }
  .btn-accept {
    background: var(--accent);
    color: #0b0f14;
  }
  .btn-accept:disabled {
    opacity: 0.6;
    cursor: progress;
  }
  .btn-ctrl {
    background: #1e2733;
  }
  .btn-hangup {
    background: #e5534b;
  }
</style>

