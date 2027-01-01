<script>
  import { t } from '../i18n.svelte.js'
  import { onDestroy } from 'svelte'
  import { api } from '../api.js'

  let {
    contatos = [],
    meuNome = '',
    chatAberto = false,
    onAlternarChat = () => {},
    onEstado = () => {},
    onAviso = () => {},
    onErro = () => {}
  } = $props()

  let modo = $state(null) // null | 'selecionar' | 'convite' | 'ativa'
  let selecionados = $state([])
  let convite = $state(null) // { de, salaId, participantes }
  let salaId = $state(null)
  let participantes = $state([]) // list of names in the room
  let streamLocal = $state(null)
  let videoLocalEl = $state(null)
  let remotos = $state({}) // { [nome]: MediaStream }
  let mudo = $state(false)
  let cameraOff = $state(false)

  const peers = new Map() // nome -> RTCPeerConnection
  const iceFila = new Map() // nome -> RTCIceCandidateInit[]

  const onlineContatos = $derived(contatos.filter((c) => c.online))

  $effect(() => {
    onEstado({ ativa: modo === 'ativa', convite: modo === 'convite' })
  })

  $effect(() => {
    if (videoLocalEl && streamLocal) {
      videoLocalEl.srcObject = streamLocal
      videoLocalEl.play?.().catch(() => {})
    }
  })

  function anexarVideo(node, stream) {
    function aplicar(s) {
      if (s) {
        node.srcObject = s
        node.play?.().catch(() => {})
      }
    }
    aplicar(stream)
    return {
      update(novo) {
        aplicar(novo)
      }
    }
  }

  export function abrirSeletor() {
    if (modo === 'ativa') return
    selecionados = onlineContatos.map((c) => c.nome)
    modo = 'selecionar'
  }

  function alternarSelecao(nome) {
    if (selecionados.includes(nome)) {
      selecionados = selecionados.filter((n) => n !== nome)
    } else {
      selecionados = [...selecionados, nome]
    }
  }

  async function abrirMidiaLocal() {
    try {
      return await navigator.mediaDevices.getUserMedia({
        audio: true,
        video: { width: { ideal: 640 }, height: { ideal: 360 } }
      })
    } catch {
      try {
        onAviso(t('Sem câmera — entrando no grupo apenas com áudio'))
        return await navigator.mediaDevices.getUserMedia({ audio: true, video: false })
      } catch {
        onAviso(t('Sem microfone/câmera — entrando apenas para ver e ouvir o grupo'))
        return null
      }
    }
  }

  async function iniciarGrupo() {
    if (selecionados.length === 0) {
      onErro(t('Selecione pelo menos um computador online'))
      return
    }
    streamLocal = await abrirMidiaLocal()
    salaId = `grp-${Date.now()}`
    participantes = [...selecionados]
    modo = 'ativa'

    const todos = [meuNome, ...selecionados].filter(Boolean)
    for (const alvo of selecionados) {
      api
        .enviarSinalChamada(alvo, {
          grupo: true,
          tipo: 'group-invite',
          salaId,
          participantes: todos
        })
        .catch(() => {})
    }
    onAviso(t('Convite de chamada em grupo enviado para {n} máquina(s)', { n: selecionados.length }))
  }

  async function criarPeer(alvo) {
    if (peers.has(alvo)) {
      peers.get(alvo).close()
      peers.delete(alvo)
    }
    const pc = new RTCPeerConnection({ iceServers: [] })
    peers.set(alvo, pc)

    if (streamLocal) {
      streamLocal.getTracks().forEach((t) => pc.addTrack(t, streamLocal))
    } else {
      pc.addTransceiver('audio', { direction: 'recvonly' })
      pc.addTransceiver('video', { direction: 'recvonly' })
    }

    pc.ontrack = (ev) => {
      if (ev.streams?.[0]) {
        remotos = { ...remotos, [alvo]: ev.streams[0] }
      }
    }

    pc.onicecandidate = (ev) => {
      if (ev.candidate) {
        api
          .enviarSinalChamada(alvo, {
            grupo: true,
            tipo: 'group-ice',
            salaId,
            candidate: ev.candidate.toJSON()
          })
          .catch(() => {})
      }
    }

    pc.onconnectionstatechange = () => {
      if (pc.connectionState === 'failed' || pc.connectionState === 'closed') {
        removerPeer(alvo)
      }
    }

    return pc
  }

  async function drenarIce(alvo, pc) {
    const fila = iceFila.get(alvo) || []
    iceFila.delete(alvo)
    for (const c of fila) {
      try {
        await pc.addIceCandidate(c)
      } catch {}
    }
  }

  async function aceitarConvite() {
    if (!convite) return
    const info = convite
    convite = null
    salaId = info.salaId
    const outros = (info.participantes || []).filter((n) => n && n !== meuNome)
    if (!outros.includes(info.de)) outros.unshift(info.de)
    participantes = outros

    streamLocal = await abrirMidiaLocal()
    modo = 'ativa'

    // Whoever joins sends an offer to each participant already in the room
    for (const alvo of outros) {
      try {
        const pc = await criarPeer(alvo)
        const offer = await pc.createOffer()
        await pc.setLocalDescription(offer)
        await api.enviarSinalChamada(alvo, {
          grupo: true,
          tipo: 'group-offer',
          salaId,
          sdp: offer.sdp
        })
      } catch {}
    }
  }

  function recusarConvite() {
    if (convite?.de) {
      api
        .enviarSinalChamada(convite.de, {
          grupo: true,
          tipo: 'group-reject',
          salaId: convite.salaId
        })
        .catch(() => {})
    }
    convite = null
    modo = null
  }

  export async function processarSinal(quem, sinal) {
    if (!sinal?.grupo) return

    if (sinal.tipo === 'group-invite') {
      if (modo === 'ativa') return
      convite = {
        de: quem,
        salaId: sinal.salaId,
        participantes: sinal.participantes || [quem]
      }
      modo = 'convite'
      return
    }

    if (sinal.tipo === 'group-offer' && modo === 'ativa' && sinal.salaId === salaId) {
      if (!participantes.includes(quem)) participantes = [...participantes, quem]
      const pc = await criarPeer(quem)
      await pc.setRemoteDescription({ type: 'offer', sdp: sinal.sdp })
      await drenarIce(quem, pc)
      const answer = await pc.createAnswer()
      await pc.setLocalDescription(answer)
      await api.enviarSinalChamada(quem, {
        grupo: true,
        tipo: 'group-answer',
        salaId,
        sdp: answer.sdp
      })
      return
    }

    if (sinal.tipo === 'group-answer' && modo === 'ativa' && sinal.salaId === salaId) {
      const pc = peers.get(quem)
      if (!pc || pc.signalingState !== 'have-local-offer') return
      await pc.setRemoteDescription({ type: 'answer', sdp: sinal.sdp })
      await drenarIce(quem, pc)
      return
    }

    if (sinal.tipo === 'group-ice' && sinal.candidate) {
      const pc = peers.get(quem)
      if (!pc || !pc.remoteDescription) {
        const fila = iceFila.get(quem) || []
        fila.push(sinal.candidate)
        iceFila.set(quem, fila)
        return
      }
      try {
        await pc.addIceCandidate(sinal.candidate)
      } catch {}
      return
    }

    if (sinal.tipo === 'group-leave') {
      removerPeer(quem)
      onAviso(t('{nome} saiu da chamada em grupo', { nome: quem }))
    }
  }

  function removerPeer(nome) {
    const pc = peers.get(nome)
    if (pc) {
      pc.close()
      peers.delete(nome)
    }
    iceFila.delete(nome)
    const copia = { ...remotos }
    delete copia[nome]
    remotos = copia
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

  export function sair() {
    for (const alvo of participantes) {
      api
        .enviarSinalChamada(alvo, { grupo: true, tipo: 'group-leave', salaId })
        .catch(() => {})
    }
    limpar()
  }

  function limpar() {
    for (const pc of peers.values()) pc.close()
    peers.clear()
    iceFila.clear()
    streamLocal?.getTracks().forEach((t) => t.stop())
    streamLocal = null
    remotos = {}
    participantes = []
    salaId = null
    convite = null
    mudo = false
    cameraOff = false
    modo = null
  }

  onDestroy(() => limpar())
</script>

{#if modo === 'selecionar'}
  <div class="grp-overlay">
    <div class="grp-card">
      <h3>{t('Nova chamada de vídeo em grupo')}</h3>
      {#if onlineContatos.length === 0}
        <p class="grp-muted">{t('Nenhum computador online no momento.')}</p>
      {:else}
        <p class="grp-muted">{t('Escolha os computadores da rede local para convidar:')}</p>
        <div class="grp-list">
          {#each onlineContatos as c (c.nome)}
            <label class="grp-item">
              <input
                type="checkbox"
                checked={selecionados.includes(c.nome)}
                onchange={() => alternarSelecao(c.nome)}
              />
              <span>{c.nome}</span>
              <small>{c.host}</small>
            </label>
          {/each}
        </div>
      {/if}
      <div class="grp-actions">
        <button class="btn-ok" onclick={iniciarGrupo} disabled={selecionados.length === 0}>
          {t('Iniciar chamada (')}{selecionados.length})
        </button>
        <button class="btn-cancel" onclick={() => (modo = null)}>{t('Cancelar')}</button>
      </div>
    </div>
  </div>
{:else if modo === 'convite' && convite}
  <div class="grp-overlay">
    <div class="grp-card">
      <h3>{t('Chamada de vídeo em grupo')}</h3>
      <p><strong>{convite.de}</strong> {t('convidou você para uma chamada em grupo na LAN.')}</p>
      <p class="grp-muted">{t('Participantes:')} {(convite.participantes || []).join(', ')}</p>
      <div class="grp-actions">
        <button class="btn-ok" onclick={aceitarConvite}>{t('Entrar')}</button>
        <button class="btn-danger" onclick={recusarConvite}>{t('Recusar')}</button>
      </div>
    </div>
  </div>
{:else if modo === 'ativa'}
  <div class="grp-stage-inline">
    <div class="grp-header">
      <span>{t('🎥 Chamada em grupo (LAN) —')} {Object.keys(remotos).length + 1} {t('na sala')}</span>
      <button class="btn-danger" onclick={sair}>{t('Sair da chamada')}</button>
    </div>

    <div class="grp-grid">
      <div class="grp-tile">
        {#if streamLocal}
          <video bind:this={videoLocalEl} autoplay playsinline muted></video>
        {:else}
          <div class="grp-placeholder">{t('Sem câmera')}</div>
        {/if}
        <span class="grp-label">{meuNome || t('Você')} {t('(você)')}</span>
      </div>

      {#each Object.entries(remotos) as [nomePeer, stream] (nomePeer)}
        <div class="grp-tile">
          <video use:anexarVideo={stream} autoplay playsinline></video>
          <span class="grp-label">{nomePeer}</span>
        </div>
      {/each}
    </div>

    <div class="grp-actions center">
      <button class="btn-ctrl" onclick={alternarMudo} disabled={!streamLocal}>
        {mudo ? t('🔇 Ativar mic') : t('🎙️ Silenciar')}
      </button>
      <button class="btn-ctrl" onclick={alternarCamera} disabled={!streamLocal}>
        {cameraOff ? t('📷 Ligar câmera') : t('🚫 Desligar câmera')}
      </button>
      <button
        class="btn-ctrl"
        class:ativo={chatAberto}
        onclick={onAlternarChat}
        title="{t('Abrir/fechar chat lateral')}"
      >
        {t('💬 Chat')}
      </button>
      <button class="btn-danger" onclick={sair}>{t('📞 Encerrar')}</button>
    </div>
  </div>
{/if}

<style>
  .grp-overlay {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.58);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1005;
  }
  .grp-card {
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 14px;
    padding: 20px;
    width: 400px;
    max-width: 92vw;
    color: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .grp-muted {
    color: #64748b;
    font-size: 13px;
    margin: 0;
  }
  .grp-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 220px;
    overflow-y: auto;
  }
  .grp-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 8px;
    background: #f8fafc;
    border: 1px solid #e2e8f0;
    cursor: pointer;
  }
  .grp-item small {
    margin-left: auto;
    color: #64748b;
  }
  .grp-stage-inline {
    flex: 1;
    min-width: 0;
    min-height: 0;
    background: #0b1220;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    color: #f8fafc;
  }
  .grp-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-weight: 600;
  }
  .grp-grid {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: 12px;
    align-content: center;
    overflow-y: auto;
  }
  .grp-tile {
    position: relative;
    background: #0f172a;
    border-radius: 10px;
    overflow: hidden;
    aspect-ratio: 16 / 9;
  }
  .grp-tile video {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .grp-placeholder {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    color: #94a3b8;
    font-size: 13px;
  }
  .grp-label {
    position: absolute;
    left: 10px;
    bottom: 10px;
    background: rgba(15, 23, 42, 0.72);
    color: #ffffff;
    padding: 3px 8px;
    border-radius: 6px;
    font-size: 12px;
  }
  .grp-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .grp-actions.center {
    justify-content: center;
  }
  button {
    border: none;
    border-radius: 8px;
    padding: 8px 14px;
    font-weight: 600;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .btn-ok { background: var(--accent); color: #ffffff; }
  .btn-cancel { background: #e2e8f0; color: #0f172a; }
  .btn-ctrl { background: rgba(255, 255, 255, 0.14); color: #ffffff; }
  .btn-ctrl.ativo { background: var(--accent); color: #ffffff; }
  .btn-danger { background: #dc2626; color: #ffffff; }
</style>

