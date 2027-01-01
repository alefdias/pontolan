<script>
  import { t } from '../i18n.svelte.js'
  import { tick } from 'svelte'
  import { open } from '@tauri-apps/plugin-dialog'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { desktopDir } from '@tauri-apps/api/path'
  import { api } from '../api.js'
  import { chaveDia, dia, hora, iniciais, porcento, rotuloStatus, tamanho } from '../format.js'
  import EmojiPicker from './EmojiPicker.svelte'
  import EfeitosPixel from './EfeitosPixel.svelte'
  import EfeitoPixel from './EfeitoPixel.svelte'
  import { EFEITOS_POR_ID } from '../pixelfx/catalogo.js'

  let {
    nome = null,
    contato = null,
    avatarRemoto = '',
    mensagens = [],
    digitando = false,
    ofertas = [],
    progressos = {},
    onenviar = async () => false,
    ondigitar = () => {},
    onaceitar = () => {},
    onrecusar = () => {},
    onarquivo = () => {},
    onconectar = () => {},
    onvoz = () => {},
    onvideo = () => {},
    onremoto = () => {},
    onnotas = () => {},
    onencaminhar = () => {},
    onlimpar = () => {}
  } = $props()

  let texto = $state('')
  let area = $state(null)
  let buscaAberta = $state(false)
  let termoBusca = $state('')
  let buscaEl = $state(null)
  let respondendo = $state(null)
  let editando = $state(null)
  let emojisAberto = $state(false)
  let efeitosAberto = $state(false)
  let galeriaAberta = $state(false)
  let menuMaisAberto = $state(false)
  let enqueteAberta = $state(false)
  let enquetePergunta = $state('')
  let enqueteOpcoes = $state(['', ''])
  let eventoAberto = $state(false)
  let eventoTitulo = $state('')
  let eventoDataHora = $state('')
  let eventoLocal = $state('')
  let urgente = $state(false)

  const votosPorEnquete = $derived.by(() => {
    // { [pollId]: { [remetente]: optionIndex } }
    const mapa = {}
    for (const m of mensagens) {
      const mv = (m.texto || '').match(/^\[vote:([^:]+):(\d+)\]$/)
      if (mv) {
        const [, pid, idxStr] = mv
        const quem = m.direcao === 'enviada' ? '__eu__' : (m.contato || 'colega')
        if (!mapa[pid]) mapa[pid] = {}
        mapa[pid][quem] = Number(idxStr)
      }
    }
    return mapa
  })

  const rsvpPorEvento = $derived.by(() => {
    // { [evId]: { [remetente]: 'sim' | 'nao' } }
    const mapa = {}
    for (const m of mensagens) {
      const mr = (m.texto || '').match(/^\[rsvp:([^:]+):(sim|nao)\]$/)
      if (mr) {
        const [, eid, resp] = mr
        const quem = m.direcao === 'enviada' ? '__eu__' : (m.contato || 'colega')
        if (!mapa[eid]) mapa[eid] = {}
        mapa[eid][quem] = resp
      }
    }
    return mapa
  })

  function parseEnquete(texto) {
    const linhas = (texto || '').split('\n')
    const head = linhas[0]?.match(/^📊 \[ENQUETE:([^\]]+)\]\s*(.+)$/)
    if (!head) return null
    const opcoes = linhas.slice(1).map((l) => l.replace(/^\d+\|/, '').trim()).filter(Boolean)
    return { id: head[1], pergunta: head[2], opcoes }
  }

  function parseEvento(texto) {
    const linhas = (texto || '').split('\n')
    const head = linhas[0]?.match(/^📅 \[EVENTO:([^\]]+)\]\s*(.+)$/)
    if (!head) return null
    return { id: head[1], titulo: head[2], detalhes: linhas.slice(1).filter(Boolean) }
  }

  function votarEnquete(pid, idx) {
    onenviar(`[vote:${pid}:${idx}]`)
  }

  function responderEvento(eid, resp) {
    onenviar(`[rsvp:${eid}:${resp}]`)
  }

  async function enviarEnquete(e) {
    e?.preventDefault()
    const perg = enquetePergunta.trim()
    const ops = enqueteOpcoes.map((o) => o.trim()).filter(Boolean)
    if (!perg || ops.length < 2) return
    const pid = `p${Date.now()}`
    const linhas = ops.map((o, i) => `${i}|${o}`).join('\n')
    enqueteAberta = false
    enquetePergunta = ''
    enqueteOpcoes = ['', '']
    await onenviar(`📊 [ENQUETE:${pid}] ${perg}\n${linhas}`)
  }

  async function enviarEvento(e) {
    e?.preventDefault()
    const tit = eventoTitulo.trim()
    if (!tit) return
    const eid = `e${Date.now()}`
    const partes = [`📅 [EVENTO:${eid}] ${tit}`]
    if (eventoDataHora.trim()) partes.push(t('🕒 Quando: {texto}', { texto: eventoDataHora.trim() }))
    if (eventoLocal.trim()) partes.push(t('📍 Local: {texto}', { texto: eventoLocal.trim() }))
    eventoAberto = false
    eventoTitulo = ''
    eventoDataHora = ''
    eventoLocal = ''
    await onenviar(partes.join('\n'))
  }

  function efeitoDaMensagem(texto) {
    const m = (texto || '').match(/^\[fx:([^\]]+)\]$/)
    return m ? m[1] : null
  }

  const edicoesPorMsg = $derived.by(() => {
    const mapa = {}
    for (const m of mensagens) {
      const mEdit = (m.texto || '').match(/^\[edit:([^:]+):([\s\S]+)\]$/)
      if (mEdit) mapa[mEdit[1]] = mEdit[2]
    }
    return mapa
  })

  const apagadasSet = $derived.by(() => {
    const s = new Set()
    for (const m of mensagens) {
      const mDel = (m.texto || '').match(/^\[del:([^\]]+)\]$/)
      if (mDel) s.add(mDel[1])
    }
    return s
  })

  const arquivosConversa = $derived(mensagens.filter((m) => m.tipo === 'arquivo' && m.arquivo))

  let apagarAlvo = $state(null)
  let apagadasParaMim = $state(
    (() => {
      try {
        const lista = JSON.parse(localStorage.getItem('pontolan_apagadas_mim') || '[]')
        return Array.isArray(lista) ? lista : []
      } catch {
        return []
      }
    })()
  )

  function apagarParaTodos(id) {
    apagarAlvo = null
    onenviar(`[del:${id}]`)
  }

  function apagarParaMim(id) {
    apagarAlvo = null
    if (apagadasParaMim.includes(id)) return
    const nova = [...apagadasParaMim, id]
    apagadasParaMim = nova
    try {
      localStorage.setItem('pontolan_apagadas_mim', JSON.stringify(nova))
    } catch {}
  }

  function iniciarEdicao(m) {
    editando = m
    texto = edicoesPorMsg[m.id] ?? m.texto ?? ''
    area?.focus()
  }

  function inserirEmoji(em) {
    texto = `${texto}${em}`
    emojisAberto = false
    area?.focus()
  }
  let imagemAmpliada = $state(null)
  let pins = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem('pontolan_pins') || '{}')
      } catch {
        return {}
      }
    })()
  )

  const pinAtual = $derived(nome ? pins[nome] || null : null)

  function fixarMensagem(m) {
    if (!nome) return
    const textoPin = (m.texto || m.arquivo?.nome || '').slice(0, 120)
    const novo = { ...pins, [nome]: textoPin }
    pins = novo
    localStorage.setItem('pontolan_pins', JSON.stringify(novo))
  }

  function desfixar() {
    if (!nome) return
    const novo = { ...pins }
    delete novo[nome]
    pins = novo
    localStorage.setItem('pontolan_pins', JSON.stringify(novo))
  }
  let rapidasAberto = $state(false)
  let novaRapida = $state('')
  let respostasRapidas = $state(
    (() => {
      try {
        const salvo = JSON.parse(localStorage.getItem('pontolan_rapidas') || 'null')
        if (Array.isArray(salvo) && salvo.length) return salvo
      } catch {}
      return [
        t('Recebido, já estou verificando 👍'),
        t('Pode enviar!'),
        t('Pedido pronto ✅'),
        t('Já estou indo')
      ]
    })()
  )

  function ehImagem(arq) {
    const n = (arq?.nome || arq?.caminho || '').toLowerCase()
    return /\.(png|jpe?g|gif|webp|bmp)$/.test(n) && !!arq?.caminho
  }

  function ehAudio(arq) {
    const n = (arq?.nome || arq?.caminho || '').toLowerCase()
    return /\.(webm|ogg|mp3|wav|m4a)$/.test(n) && !!arq?.caminho
  }

  function ehNotaDeVoz(arq) {
    const n = (arq?.nome || '').toLowerCase()
    return /^audio-\d{8}-\d{6}\.(wav|webm|ogg|mp3|m4a)$/.test(n)
  }

  function ehExecutavel(arq) {
    const n = (arq?.nome || arq?.caminho || '').toLowerCase()
    return /\.(exe|bat|cmd|ps1|vbs|vbe|msi|msp|scr|hta|lnk|js|jse|jar|reg|com|pif|cpl|inf)$/.test(n)
  }

  function abrirArquivoSeguro(arq) {
    if (!arq?.caminho) return
    if (ehExecutavel(arq)) {
      const ok = window.confirm(
        `⚠️ Atenção: "${arq.nome}" é um arquivo executável/script.\n\nSó abra se você tiver certeza de que o remetente enviou intencionalmente e confia neste arquivo.\n\nDeseja abrir mesmo assim?`
      )
      if (!ok) return
    }
    api.abrirArquivo(arq.caminho)
  }

  // --- Audio recording (voice message) ---
  let gravandoAudio = $state(false)
  let segundosAudio = $state(0)
  let mediaRecorder = null
  let audioStream = null
  let audioChunks = []
  let audioTimer = null
  let audioCancelado = false

  function fmtTempo(s) {
    const m = Math.floor(s / 60)
    const r = s % 60
    return `${m}:${String(r).padStart(2, '0')}`
  }

  async function converterParaWav(arrayBuffer) {
    const AudioCtx = window.AudioContext || window.webkitAudioContext
    if (!AudioCtx) return null
    const ctx = new AudioCtx()
    try {
      const decoded = await ctx.decodeAudioData(arrayBuffer.slice(0))
      const ch = decoded.getChannelData(0)
      const taxa = Math.min(decoded.sampleRate, 22050)
      const passo = decoded.sampleRate / taxa
      const amostras = Math.floor(ch.length / passo)
      const wavBuf = new ArrayBuffer(44 + amostras * 2)
      const view = new DataView(wavBuf)
      const str = (off, s) => {
        for (let i = 0; i < s.length; i++) view.setUint8(off + i, s.charCodeAt(i))
      }
      str(0, 'RIFF')
      view.setUint32(4, 36 + amostras * 2, true)
      str(8, 'WAVE')
      str(12, 'fmt ')
      view.setUint32(16, 16, true)
      view.setUint16(20, 1, true)
      view.setUint16(22, 1, true)
      view.setUint32(24, taxa, true)
      view.setUint32(28, taxa * 2, true)
      view.setUint16(32, 2, true)
      view.setUint16(34, 16, true)
      str(36, 'data')
      view.setUint32(40, amostras * 2, true)
      let offset = 44
      for (let i = 0; i < amostras; i++) {
        const s = Math.max(-1, Math.min(1, ch[Math.floor(i * passo)] || 0))
        view.setInt16(offset, s < 0 ? s * 0x8000 : s * 0x7fff, true)
        offset += 2
      }
      return new Uint8Array(wavBuf)
    } catch {
      return null
    } finally {
      ctx.close().catch(() => {})
    }
  }

  async function iniciarGravacao() {
    if (gravandoAudio || !nome) return
    try {
      audioStream = await navigator.mediaDevices.getUserMedia({ audio: true })
      audioChunks = []
      audioCancelado = false
      const mime = MediaRecorder.isTypeSupported('audio/webm') ? 'audio/webm' : ''
      mediaRecorder = mime ? new MediaRecorder(audioStream, { mimeType: mime }) : new MediaRecorder(audioStream)
      mediaRecorder.ondataavailable = (ev) => {
        if (ev.data && ev.data.size > 0) audioChunks.push(ev.data)
      }
      mediaRecorder.onstop = async () => {
        clearInterval(audioTimer)
        audioTimer = null
        audioStream?.getTracks().forEach((t) => t.stop())
        audioStream = null
        gravandoAudio = false
        segundosAudio = 0
        if (audioCancelado || audioChunks.length === 0) return
        try {
          const blob = new Blob(audioChunks, { type: mediaRecorder?.mimeType || 'audio/webm' })
          const buf = await blob.arrayBuffer()
          const wavBytes = await converterParaWav(buf)
          const caminho = wavBytes
            ? await api.salvarAudio(Array.from(wavBytes), 'wav')
            : await api.salvarAudio(Array.from(new Uint8Array(buf)), 'webm')
          await onarquivo(caminho)
        } catch {}
      }
      mediaRecorder.start()
      gravandoAudio = true
      segundosAudio = 0
      audioTimer = setInterval(() => {
        segundosAudio += 1
      }, 1000)
    } catch {
      alert(t('Não foi possível acessar o microfone neste computador.'))
    }
  }

  function cancelarGravacao() {
    audioCancelado = true
    if (mediaRecorder && mediaRecorder.state !== 'inactive') {
      mediaRecorder.stop()
    } else {
      gravandoAudio = false
      segundosAudio = 0
    }
  }

  function enviarGravacao() {
    audioCancelado = false
    if (mediaRecorder && mediaRecorder.state !== 'inactive') {
      mediaRecorder.stop()
    }
  }

  // --- Quick screenshot editor (Ctrl+V with doodle) ---
  let printEditorAberto = $state(false)
  let printCanvas = $state(null)
  let printCor = $state('#ef4444')
  let printImgOrig = null
  let desenhando = false
  let enviandoPrint = $state(false)

  function desenharBasePrint() {
    if (!printCanvas || !printImgOrig) return
    const ctx = printCanvas.getContext('2d')
    const maxW = 820
    const maxH = 520
    const scale = Math.min(1, maxW / printImgOrig.width, maxH / printImgOrig.height)
    printCanvas.width = Math.round(printImgOrig.width * scale)
    printCanvas.height = Math.round(printImgOrig.height * scale)
    ctx.clearRect(0, 0, printCanvas.width, printCanvas.height)
    ctx.drawImage(printImgOrig, 0, 0, printCanvas.width, printCanvas.height)
  }

  function posCanvas(e) {
    const r = printCanvas.getBoundingClientRect()
    return {
      x: ((e.clientX - r.left) * printCanvas.width) / r.width,
      y: ((e.clientY - r.top) * printCanvas.height) / r.height
    }
  }

  function iniciarRabisco(e) {
    if (!printCanvas) return
    desenhando = true
    const ctx = printCanvas.getContext('2d')
    const p = posCanvas(e)
    ctx.strokeStyle = printCor
    ctx.lineWidth = 4
    ctx.lineCap = 'round'
    ctx.lineJoin = 'round'
    ctx.beginPath()
    ctx.moveTo(p.x, p.y)
  }

  function moverRabisco(e) {
    if (!desenhando || !printCanvas) return
    const ctx = printCanvas.getContext('2d')
    const p = posCanvas(e)
    ctx.lineTo(p.x, p.y)
    ctx.stroke()
  }

  function pararRabisco() {
    desenhando = false
  }

  function fecharEditorPrint() {
    printEditorAberto = false
    printImgOrig = null
  }

  async function confirmarEnvioPrint() {
    if (!printCanvas || enviandoPrint) return
    enviandoPrint = true
    try {
      const blob = await new Promise((res) => printCanvas.toBlob(res, 'image/png'))
      if (blob) {
        const buf = await blob.arrayBuffer()
        const caminho = await api.salvarPrint(Array.from(new Uint8Array(buf)))
        await onarquivo(caminho)
      }
      fecharEditorPrint()
    } catch {
      // ignore
    } finally {
      enviandoPrint = false
    }
  }

  // --- Read receipt in General Announcements (Broadcast) ---
  function parseAviso(txt) {
    const linhas = (txt || '').split('\n')
    const m = linhas[0]?.match(/^📢 \[AVISO:([^\]]+)\]$/)
    if (!m) return null
    return { id: m[1], corpo: linhas.slice(1).join('\n').trim() }
  }

  const avisosConfirmados = $derived.by(() => {
    const s = new Set()
    for (const m of mensagens) {
      const mo = (m.texto || '').match(/^\[aviso-ok:([^\]]+)\]$/)
      if (mo) s.add(mo[1])
    }
    return s
  })

  function confirmarLeituraAviso(avisoId) {
    onenviar(`[aviso-ok:${avisoId}]`)
  }

  function urlImagem(caminho) {
    try {
      return convertFileSrc(caminho)
    } catch {
      return ''
    }
  }

  const reacoesPorMsg = $derived.by(() => {
    const mapa = {}
    for (const m of mensagens) {
      const match = (m.texto || '').match(/^\[react:([^:]+):(.+)\]$/)
      if (match) {
        const [, alvoId, emoji] = match
        if (!mapa[alvoId]) mapa[alvoId] = {}
        mapa[alvoId][emoji] = (mapa[alvoId][emoji] || 0) + 1
      }
    }
    return mapa
  })

  function reagir(msgId, emoji) {
    onenviar(`[react:${msgId}:${emoji}]`)
  }

  async function enviarEfeito(id) {
    efeitosAberto = false
    await onenviar(`[fx:${id}]`)
    area?.focus()
  }

  function salvarRapidas(lista) {
    respostasRapidas = lista
    localStorage.setItem('pontolan_rapidas', JSON.stringify(lista))
  }

  function adicionarRapida() {
    const v = novaRapida.trim()
    if (!v) return
    salvarRapidas([...respostasRapidas, v])
    novaRapida = ''
  }

  async function aoColar(e) {
    const items = e.clipboardData?.items
    if (!items) return
    for (const item of items) {
      if (item.type && item.type.startsWith('image/')) {
        e.preventDefault()
        const file = item.getAsFile()
        if (!file) return
        const url = URL.createObjectURL(file)
        const img = new Image()
        img.onload = async () => {
          URL.revokeObjectURL(url)
          printImgOrig = img
          printEditorAberto = true
          await tick()
          desenharBasePrint()
        }
        img.src = url
        return
      }
    }
  }

  function onTeclaJanela(e) {
    if (!nome) return
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
      e.preventDefault()
      buscaAberta = true
      setTimeout(() => buscaEl?.focus(), 0)
    } else if (e.key === 'Escape' && imagemAmpliada) {
      imagemAmpliada = null
    } else if (e.key === 'Escape' && apagarAlvo) {
      apagarAlvo = null
    } else if (e.key === 'Escape' && buscaAberta) {
      buscaAberta = false
      termoBusca = ''
    }
  }
  let lista = $state(null)
  let enviando = $state(false)

  const online = $derived(!!contato?.online)
  const rotulosPresenca = {
    ocupado: t('ocupado'),
    ausente: t('ausente'),
    nao_perturbe: t('não perturbe')
  }
  const statusTexto = $derived(
    digitando
      ? t('digitando…')
      : !online
        ? t('offline')
        : rotulosPresenca[contato?.presenca] || t('online')
  )
  const fingerprint = $derived(contato?.fingerprint || '')

  const itens = $derived.by(() => {
    const saida = []
    let ultimo = null
    for (const m of mensagens) {
      if (apagadasParaMim.includes(m.id)) continue
      const t = m.texto || ''
      if (
        /^\[aviso-ok:[^\]]+\]$/.test(t) ||
        /^\[vote:[^:]+:\d+\]$/.test(t) ||
        /^\[rsvp:[^:]+:(sim|nao)\]$/.test(t) ||
        /^\[edit:[^:]+:[\s\S]+\]$/.test(t) ||
        /^\[del:[^\]]+\]$/.test(t)
      ) {
        continue
      }
      const d = chaveDia(m.ts)
      if (d !== ultimo) {
        saida.push({ tipo: 'dia', chave: `dia:${d}`, titulo: dia(m.ts) })
        ultimo = d
      }
      saida.push({ tipo: 'msg', chave: m.id, m })
    }
    return saida
  })

  $effect(() => {
    // scrolls to the bottom when messages arrive, the conversation changes, or typing changes
    mensagens.length
    digitando
    nome
    const el = lista
    if (!el) return
    queueMicrotask(() => {
      if (lista) lista.scrollTop = lista.scrollHeight
    })
  })

  function crescer(el) {
    if (!el) return
    if (!el.value) {
      el.style.height = '40px'
      return
    }
    el.style.height = '40px'
    el.style.height = `${Math.max(40, Math.min(el.scrollHeight, 160))}px`
  }

  function aoDigitar(e) {
    texto = e.target.value
    crescer(e.target)
    if (texto.trim()) ondigitar()
  }

  async function enviar(e) {
    e?.preventDefault()
    const t = texto.trim()
    if (!t || enviando) return
    enviando = true
    if (editando) {
      const alvoId = editando.id
      editando = null
      texto = ''
      try {
        await onenviar(`[edit:${alvoId}:${t}]`)
      } finally {
        enviando = false
        await tick()
        crescer(area)
        area?.focus()
      }
      return
    }
    const base = urgente ? `🚨 [URGENTE] ${t}` : t
    const corpo = respondendo
      ? `> ${(respondendo.texto || respondendo.arquivo?.nome || '').slice(0, 80).replace(/\n/g, ' ')}\n${base}`
      : base
    texto = ''
    const anterior = respondendo
    const eraUrgente = urgente
    respondendo = null
    urgente = false
    try {
      const ok = await onenviar(corpo)
      if (!ok) {
        texto = t
        respondendo = anterior
        urgente = eraUrgente
      }
    } finally {
      enviando = false
      await tick()
      crescer(area)
      area?.focus()
    }
  }

  function tecla(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      enviar(e)
    }
  }

  async function anexar() {
    try {
      const defaultPath = await desktopDir().catch(() => undefined)
      const escolha = await open({
        multiple: true,
        title: t('Escolher qualquer arquivo'),
        defaultPath,
        filters: [{ name: t('Todos os arquivos (*.*)'), extensions: ['*'] }]
      })
      if (!escolha) return
      const caminhos = Array.isArray(escolha) ? escolha : [escolha]
      for (const caminho of caminhos) await onarquivo(caminho)
    } catch {
      // outside Tauri (browser dev) there is no native picker
    }
  }

  // The folder is zipped in the backend before sending (same file protocol).
  async function anexarPasta() {
    try {
      const defaultPath = await desktopDir().catch(() => undefined)
      const escolha = await open({
        directory: true,
        multiple: false,
        title: t('Escolher pasta'),
        defaultPath
      })
      if (!escolha) return
      await onarquivo(Array.isArray(escolha) ? escolha[0] : escolha)
    } catch {
      // same as above
    }
  }

  function pct(m) {
    const p = progressos[m.id]
    if (!p) return null
    return porcento(p.enviado, p.total)
  }
</script>

<svelte:window onkeydown={onTeclaJanela} />

<section class="chat">
  {#if !nome}
    <div class="vazio">
      <div class="brand-logo" aria-hidden="true" style="width:64px;height:64px;border-radius:18px">
        <svg viewBox="0 0 64 64" width="42" height="42" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M14 12h36a8 8 0 0 1 8 8v20a8 8 0 0 1-8 8H26l-10 8v-8a8 8 0 0 1-8-8V20a8 8 0 0 1 8-8Z" fill="var(--accent)"/>
          <line x1="23" y1="30" x2="41" y2="30" stroke="#ffffff" stroke-width="3.5" stroke-linecap="round"/>
          <circle cx="23" cy="30" r="4.8" fill="#ffffff"/>
          <circle cx="41" cy="30" r="4.8" fill="#ffffff"/>
        </svg>
      </div>
      <h2 style="color:var(--accent)">{t('PontoLAN')}</h2>
      <p>
        {t('Conversa direta entre computadores da mesma rede. Sem conta, sem servidor, sem internet.')}
      </p>
      <p class="dica">
        {t('Digite o nome de uma máquina na barra da esquerda para abrir uma conversa.')}
      </p>
    </div>
  {:else}
    <header class="chat-head">
      <div class="avatar" style="overflow:hidden;padding:0">
        {#if avatarRemoto}
          <img
            src={avatarRemoto}
            alt={nome}
            style="width:100%;height:100%;object-fit:cover;display:block"
          />
        {:else}
          {iniciais(nome)}
        {/if}
      </div>
      <div class="chat-head-info">
        <h2 class="chat-nome">{nome}</h2>
        <div class="chat-status">
          <span class="dot" class:online></span>
          <span>{statusTexto}</span>
          {#if fingerprint}
            <span class="fp" title="{t('fingerprint da identidade do contato')}"
              >{fingerprint.slice(0, 12)}</span
            >
          {/if}
        </div>
      </div>
      <div class="chat-actions">
        <button
          class="btn-icone"
          onclick={() => onvoz()}
          disabled={!online}
          title="{t('Chamada de voz')}"
          aria-label="{t('Chamada de voz')}"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => onvideo()}
          disabled={!online}
          title="{t('Chamada de vídeo')}"
          aria-label="{t('Chamada de vídeo')}"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="23 7 16 12 23 17 23 7"/><rect x="1" y="5" width="15" height="14" rx="2" ry="2"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => onremoto()}
          disabled={!online}
          title="{t('Acesso remoto')}"
          aria-label="{t('Acesso remoto')}"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2" ry="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => onnotas()}
          title="{t('Notas e lembretes')}"
          aria-label="{t('Notas e lembretes')}"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => (galeriaAberta = !galeriaAberta)}
          title="{t('Galeria de arquivos e fotos')}"
          aria-label="{t('Galeria de arquivos')}"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2" ry="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => {
            buscaAberta = !buscaAberta
            if (!buscaAberta) termoBusca = ''
            else setTimeout(() => buscaEl?.focus(), 0)
          }}
          title="{t('Buscar na conversa (Ctrl+F)')}"
          aria-label="{t('Buscar na conversa')}"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
        </button>
        <button
          class="btn-icone"
          onclick={() => {
            if (confirm(t('Limpar todo o histórico local da conversa com {nome}?', { nome: nome }))) {
              onlimpar(nome)
            }
          }}
          title="{t('Limpar histórico da conversa')}"
          aria-label="{t('Limpar conversa')}"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>
        </button>
        {#if !online}
          <button class="btn" onclick={() => onconectar(nome)}>{t('Reconectar')}</button>
        {/if}
      </div>
    </header>

    {#if pinAtual}
      <div class="pin-banner">
        <span>📌 <strong>{t('Fixado:')}</strong> {pinAtual}</span>
        <button type="button" class="btn-ghost" onclick={desfixar} title="{t('Desfixar')}">✕</button>
      </div>
    {/if}

    {#if galeriaAberta}
      <div class="galeria-box">
        <div class="galeria-head">
          <strong>{t('Arquivos e fotos desta conversa (')}{arquivosConversa.length})</strong>
          <button type="button" class="btn-ghost" onclick={() => (galeriaAberta = false)}>{t('Fechar')}</button>
        </div>
        {#if arquivosConversa.length === 0}
          <p class="muted" style="margin:6px 0">{t('Nenhum arquivo trocado ainda.')}</p>
        {:else}
          <div class="galeria-grid">
            {#each arquivosConversa as m (m.id)}
              <div class="galeria-item">
                {#if ehImagem(m.arquivo)}
                  <button
                    type="button"
                    class="galeria-img-btn"
                    aria-label={`${t('Ampliar imagem')}: ${m.arquivo.nome}`}
                    title="{t('Ampliar imagem')}"
                    onclick={() => (imagemAmpliada = urlImagem(m.arquivo.caminho))}
                  >
                    <img src={urlImagem(m.arquivo.caminho)} alt={m.arquivo.nome} />
                  </button>
                {:else}
                  <div class="galeria-doc">📄</div>
                {/if}
                <span title={m.arquivo.nome}>{m.arquivo.nome}</span>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}

    {#if buscaAberta}
      <div style="display:flex;gap:8px;padding:8px 16px;border-bottom:1px solid var(--border);background:var(--bg-soft)">
        <input
          bind:this={buscaEl}
          bind:value={termoBusca}
          placeholder="{t('Buscar mensagem ou arquivo nesta conversa...')}"
          aria-label="{t('Buscar na conversa')}"
          style="flex:1;padding:6px 10px;border:1px solid var(--border);border-radius:8px;background:var(--panel);color:var(--text)"
        />
        <button
          class="btn-ghost"
          onclick={() => {
            buscaAberta = false
            termoBusca = ''
          }}>{t('Fechar')}</button
        >
      </div>
    {/if}

    <div class="mensagens" bind:this={lista}>
      {#each itens.filter((it) => {
        if (
          it.tipo !== 'dia' &&
          /^\[(react|edit|del|vote|rsvp):/.test(it.m.texto || '')
        )
          return false
        const q = termoBusca.trim().toLowerCase()
        if (!q) return true
        if (it.tipo === 'dia') return false
        const m = it.m
        return (
          (m.texto || '').toLowerCase().includes(q) ||
          (m.arquivo?.nome || '').toLowerCase().includes(q)
        )
      }) as it (it.chave)}
        {#if it.tipo === 'dia'}
          <div class="dia">{it.titulo}</div>
        {:else}
          {@const m = it.m}
          {@const reacoes = reacoesPorMsg[m.id] || {}}
          <div class="msg-row" class:out={m.direcao === 'enviada'}>
            <div class="bubble" class:out={m.direcao === 'enviada'} class:in={m.direcao === 'recebida'}>
              <div class="msg-hover-bar">
                <button type="button" onclick={() => reagir(m.id, '👍')} title="{t('Curtir')}">👍</button>
                <button type="button" onclick={() => reagir(m.id, '✅')} title="{t('Confirmado')}">✅</button>
                <button type="button" onclick={() => reagir(m.id, '👀')} title="{t('Visto')}">👀</button>
                <button type="button" onclick={() => { respondendo = m; area?.focus() }} title="{t('Responder')}">↩</button>
                <button type="button" onclick={() => onencaminhar(m)} title="{t('Encaminhar')}">↪</button>
                <button type="button" onclick={() => fixarMensagem(m)} title="{t('Fixar no topo')}">📌</button>
                {#if m.direcao === 'enviada' && m.tipo !== 'arquivo' && !apagadasSet.has(m.id)}
                  <button type="button" onclick={() => iniciarEdicao(m)} title="{t('Editar')}">✏️</button>
                {/if}
                {#if !apagadasSet.has(m.id)}
                  <button type="button" onclick={() => (apagarAlvo = m)} title="{t('Apagar')}">🗑️</button>
                {/if}
              </div>
              {#if m.tipo === 'arquivo' && m.arquivo}
                {#if ehImagem(m.arquivo)}
                  <button
                    type="button"
                    class="msg-img-btn"
                    aria-label={`${t('Ampliar imagem')}: ${m.arquivo.nome}`}
                    title="{t('Ampliar imagem')}"
                    onclick={() => (imagemAmpliada = urlImagem(m.arquivo.caminho))}
                  >
                    <img
                      src={urlImagem(m.arquivo.caminho)}
                      alt={m.arquivo.nome}
                      class="msg-img-preview"
                    />
                  </button>
                {:else if ehAudio(m.arquivo)}
                  <div class="msg-audio-wrap">
                    <span style="font-size:12px;font-weight:600">{t('🎙️ Mensagem de voz')}</span>
                    <audio controls src={urlImagem(m.arquivo.caminho)} class="msg-audio"></audio>
                    {#if pct(m) !== null && pct(m) < 100}
                      <div class="arquivo-barra" style="margin-top:4px">
                        <div class="arquivo-preenchida" style={`width:${pct(m)}%`}></div>
                      </div>
                    {/if}
                  </div>
                {/if}
                {#if !(ehAudio(m.arquivo) && ehNotaDeVoz(m.arquivo))}
                  <div class="arquivo-card">
                  <div class="arquivo-icone">📄</div>
                  <div class="arquivo-info">
                    <span class="arquivo-nome" title={m.arquivo.nome}>{m.arquivo.nome}</span>
                    <span class="arquivo-tamanho">
                      {tamanho(m.arquivo.tamanho)}
                      {#if m.arquivo.status === 'recebido'}{t('· recebido')}{/if}
                      {#if m.arquivo.sha256}· {m.arquivo.sha256.slice(0, 8)}{/if}
                    </span>
                    {#if pct(m) !== null && pct(m) < 100}
                      <div class="arquivo-barra">
                        <div class="arquivo-preenchida" style={`width:${pct(m)}%`}></div>
                      </div>
                    {/if}
                    {#if ehExecutavel(m.arquivo)}
                      <div style="font-size:11px;color:#d97706;font-weight:600;margin-top:4px">
                        {t('⚠️ Arquivo executável — verifique antes de abrir')}
                      </div>
                    {/if}
                    {#if m.arquivo.caminho}
                      <div style="display:flex;gap:6px;margin-top:6px">
                        <button
                          type="button"
                          class="btn-ghost"
                          style="font-size:11px;padding:3px 8px"
                          onclick={() => abrirArquivoSeguro(m.arquivo)}
                        >
                          {t('📂 Abrir')}
                        </button>
                        <button
                          type="button"
                          class="btn-ghost"
                          style="font-size:11px;padding:3px 8px"
                          onclick={() => api.abrirPasta(m.arquivo.caminho)}
                        >
                          {t('📁 Pasta')}
                        </button>
                      </div>
                    {/if}
                  </div>
                </div>
                {/if}
              {:else if apagadasSet.has(m.id)}
                <div class="msg-texto" style="font-style:italic;opacity:0.65">{t('🚫 Mensagem apagada')}</div>
              {:else if !edicoesPorMsg[m.id] && efeitoDaMensagem(m.texto)}
                {@const fxId = efeitoDaMensagem(m.texto)}
                {@const fxInfo = EFEITOS_POR_ID[fxId]}
                <div class="fx-msg">
                  <div class="fx-msg-head">
                    <span>✨ {fxInfo ? fxInfo.nome : fxId}</span>
                    {#if fxInfo}
                      <span class="fx-msg-meta">{fxInfo.loop ? t('em loop') : `${Number(fxInfo.duracao).toFixed(1)}s`}</span>
                    {/if}
                  </div>
                  {#if fxInfo}
                    <EfeitoPixel id={fxId} alturaMax={170} />
                  {:else}
                    <div class="msg-texto">{t('Efeito pixel indisponível.')}</div>
                  {/if}
                </div>
              {:else if parseEnquete(m.texto)}
                {@const enq = parseEnquete(m.texto)}
                {@const votosMap = votosPorEnquete[enq.id] || {}}
                {@const listaVotos = Object.values(votosMap)}
                {@const totalVotos = listaVotos.length}
                {@const meuVoto = votosMap.__eu__}
                <div class="poll-card">
                  <div class="poll-title">📊 {enq.pergunta}</div>
                  {#each enq.opcoes as op, idx (idx)}
                    {@const qtd = listaVotos.filter((v) => v === idx).length}
                    {@const p = totalVotos ? Math.round((qtd / totalVotos) * 100) : 0}
                    <button
                      type="button"
                      class="poll-opt"
                      class:escolhida={meuVoto === idx}
                      onclick={() => votarEnquete(enq.id, idx)}
                    >
                      <div class="poll-bar" style={`width:${p}%`}></div>
                      <span class="poll-lbl">{op}</span>
                      <span class="poll-stat">{qtd} ({p}%)</span>
                    </button>
                  {/each}
                  <div class="poll-foot">{totalVotos} {t('voto(s) · clique para votar')}</div>
                </div>
              {:else if parseEvento(m.texto)}
                {@const ev = parseEvento(m.texto)}
                {@const rsvpMap = rsvpPorEvento[ev.id] || {}}
                {@const sims = Object.values(rsvpMap).filter((v) => v === 'sim').length}
                {@const naos = Object.values(rsvpMap).filter((v) => v === 'nao').length}
                {@const minhaResp = rsvpMap.__eu__}
                <div class="poll-card">
                  <div class="poll-title">📅 {ev.titulo}</div>
                  {#each ev.detalhes as d}
                    <div style="font-size:12px;color:#475569">{d}</div>
                  {/each}
                  <div style="display:flex;gap:6px;margin-top:6px">
                    <button
                      type="button"
                      class="poll-opt"
                      class:escolhida={minhaResp === 'sim'}
                      onclick={() => responderEvento(ev.id, 'sim')}
                    >
                      {t('✅ Vou (')}{sims})
                    </button>
                    <button
                      type="button"
                      class="poll-opt"
                      class:escolhida={minhaResp === 'nao'}
                      onclick={() => responderEvento(ev.id, 'nao')}
                    >
                      {t('❌ Não (')}{naos})
                    </button>
                  </div>
                </div>
              {:else if parseAviso(m.texto)}
                {@const av = parseAviso(m.texto)}
                {@const confirmado = avisosConfirmados.has(av.id)}
                <div class="aviso-card">
                  <div class="aviso-head">{t('📢 Aviso Geral')}</div>
                  <div class="msg-texto">{av.corpo}</div>
                  {#if m.direcao === 'recebida'}
                    <div style="margin-top:8px">
                      {#if confirmado}
                        <span class="aviso-ok-badge">{t('✓ Leitura confirmada')}</span>
                      {:else}
                        <button
                          type="button"
                          class="btn primario"
                          style="padding:5px 10px;font-size:12px"
                          onclick={() => confirmarLeituraAviso(av.id)}
                        >
                          {t('✅ Confirmar leitura')}
                        </button>
                      {/if}
                    </div>
                  {:else if confirmado}
                    <div style="margin-top:6px">
                      <span class="aviso-ok-badge">{t('✓ Confirmado por')} {nome}</span>
                    </div>
                  {/if}
                </div>
              {:else if ((edicoesPorMsg[m.id] ?? m.texto) || '').startsWith('> ')}
                {@const linhas = ((edicoesPorMsg[m.id] ?? m.texto) || '').split('\n')}
                <div class="msg-quote">{linhas[0].slice(2)}</div>
                <div class="msg-texto">
                  {linhas.slice(1).join('\n')}
                  {#if edicoesPorMsg[m.id]}<small style="opacity:0.65"> {t('(editado)')}</small>{/if}
                </div>
              {:else}
                <div class="msg-texto">
                  {edicoesPorMsg[m.id] ?? m.texto}
                  {#if edicoesPorMsg[m.id]}<small style="opacity:0.65"> {t('(editado)')}</small>{/if}
                </div>
              {/if}
              {#if Object.keys(reacoes).length > 0}
                <div class="msg-reacoes">
                  {#each Object.entries(reacoes) as [em, qtd] (em)}
                    <button type="button" class="reacao-pill" onclick={() => reagir(m.id, em)}>
                      {em} {qtd}
                    </button>
                  {/each}
                </div>
              {/if}
              <div class="msg-meta">
                <span>{hora(m.ts)}</span>
                {#if m.direcao === 'enviada' && m.status}
                  <span class="msg-status {m.status}">{rotuloStatus(m.status)}</span>
                {/if}
              </div>
            </div>
          </div>
        {/if}
      {:else}
        <div class="dia">{t('sem mensagens ainda')}</div>
      {/each}
    </div>

    {#if ofertas.length > 0}
      {#each ofertas as o (o.id)}
        <div class="oferta">
          <div class="arquivo-icone">📎</div>
          <div class="oferta-info">
            <strong>{o.nome}</strong>
            <span>{tamanho(o.tamanho)} {t('· aguardando sua decisão')}</span>
          </div>
          <div class="oferta-acoes">
            <button class="btn primario" onclick={() => onaceitar(o)}>{t('Aceitar')}</button>
            <button class="btn perigo" onclick={() => onrecusar(o)}>{t('Recusar')}</button>
          </div>
        </div>
      {/each}
    {/if}

    <div class="digitando">{digitando ? t('{nome} está digitando…', { nome: nome }) : ''}</div>

    {#if editando}
      <div class="reply-banner">
        <span>{t('✏️ Editando mensagem')}</span>
        <button type="button" class="btn-ghost" onclick={() => { editando = null; texto = '' }}>{t('Cancelar')}</button>
      </div>
    {/if}

    {#if emojisAberto}
      <EmojiPicker onselecionar={inserirEmoji} onfechar={() => (emojisAberto = false)} />
    {/if}

    {#if efeitosAberto}
      <EfeitosPixel onenviar={enviarEfeito} onfechar={() => (efeitosAberto = false)} />
    {/if}

    {#if respondendo}
      <div class="reply-banner">
        <span>{t('↩ Respondendo:')} <strong>{(respondendo.texto || respondendo.arquivo?.nome || '').slice(0, 60)}</strong></span>
        <button type="button" class="btn-ghost" onclick={() => (respondendo = null)}>✕</button>
      </div>
    {/if}

    {#if rapidasAberto}
      <div class="rapidas-box">
        <div class="rapidas-list">
          {#each respostasRapidas as frase, idx (idx)}
            <div class="rapida-item">
              <button
                type="button"
                class="rapida-send"
                onclick={() => {
                  rapidasAberto = false
                  onenviar(frase)
                }}>{frase}</button
              >
              <button
                type="button"
                class="rapida-del"
                onclick={() => salvarRapidas(respostasRapidas.filter((_, i) => i !== idx))}
                title="{t('Remover')}">✕</button
              >
            </div>
          {/each}
        </div>
        <div class="rapidas-add">
          <input bind:value={novaRapida} placeholder="{t('Nova frase rápida...')}" onkeydown={(e) => e.key === 'Enter' && (e.preventDefault(), adicionarRapida())} />
          <button type="button" class="btn" onclick={adicionarRapida}>{t('Adicionar')}</button>
        </div>
      </div>
    {/if}

    {#if menuMaisAberto}
      <div class="mais-menu">
        <button type="button" onclick={() => { menuMaisAberto = false; anexar() }}>
          {t('📄 Enviar arquivo')}
        </button>
        <button type="button" onclick={() => { menuMaisAberto = false; anexarPasta() }}>
          {t('📁 Enviar pasta (.zip)')}
        </button>
        <button type="button" onclick={() => { menuMaisAberto = false; enqueteAberta = true; eventoAberto = false }}>
          {t('📊 Criar enquete')}
        </button>
        <button type="button" onclick={() => { menuMaisAberto = false; eventoAberto = true; enqueteAberta = false }}>
          {t('📅 Criar evento')}
        </button>
      </div>
    {/if}

    {#if enqueteAberta}
      <form class="rapidas-box" onsubmit={enviarEnquete}>
        <strong style="font-size:13px">{t('📊 Nova enquete')}</strong>
        <input bind:value={enquetePergunta} placeholder="{t('Pergunta da enquete...')}" required />
        {#each enqueteOpcoes as _, idx}
          <input bind:value={enqueteOpcoes[idx]} placeholder={t('Opção {n}', { n: idx + 1 })} required={idx < 2} />
        {/each}
        <div style="display:flex;gap:6px;justify-content:space-between">
          <button
            type="button"
            class="btn-ghost"
            onclick={() => (enqueteOpcoes = [...enqueteOpcoes, ''])}
          >
            {t('+ Opção')}
          </button>
          <div style="display:flex;gap:6px">
            <button type="button" class="btn-ghost" onclick={() => (enqueteAberta = false)}>{t('Cancelar')}</button>
            <button type="submit" class="btn">{t('Enviar enquete')}</button>
          </div>
        </div>
      </form>
    {/if}

    {#if eventoAberto}
      <form class="rapidas-box" onsubmit={enviarEvento}>
        <strong style="font-size:13px">{t('📅 Novo evento')}</strong>
        <input bind:value={eventoTitulo} placeholder="{t('Título (ex.: Reunião da equipe)')}" required />
        <input bind:value={eventoDataHora} placeholder="{t('Data e horário (ex.: Hoje às 15:00)')}" />
        <input bind:value={eventoLocal} placeholder="{t('Local ou setor (ex.: Sala 2 / Farmácia)')}" />
        <div style="display:flex;gap:6px;justify-content:flex-end">
          <button type="button" class="btn-ghost" onclick={() => (eventoAberto = false)}>{t('Cancelar')}</button>
          <button type="submit" class="btn">{t('Enviar evento')}</button>
        </div>
      </form>
    {/if}

    <form class="composer" onsubmit={enviar}>
      <button
        type="button"
        class="btn-anexo"
        onclick={() => (menuMaisAberto = !menuMaisAberto)}
        title="{t('Anexar arquivo, pasta, enquete ou evento')}"
        aria-label="{t('Mais opções')}"
      >
        +
      </button>
      <button
        type="button"
        class="btn-anexo"
        onclick={() => {
          emojisAberto = !emojisAberto
          if (emojisAberto) efeitosAberto = false
        }}
        title="{t('Emojis')}"
        aria-label="{t('Inserir emoji')}"
      >
        😊
      </button>
      <button
        type="button"
        class="btn-anexo"
        onclick={() => {
          efeitosAberto = !efeitosAberto
          if (efeitosAberto) emojisAberto = false
        }}
        title="{t('Efeitos pixel')}"
        aria-label="{t('Efeitos pixel')}"
      >
        ✨
      </button>
      <button
        type="button"
        class="btn-anexo"
        onclick={() => (rapidasAberto = !rapidasAberto)}
        title="{t('Respostas rápidas')}"
        aria-label="{t('Respostas rápidas')}"
      >
        ⚡
      </button>
      <button
        type="button"
        class="btn-anexo"
        style={urgente ? 'background:#dc2626;color:#ffffff' : ''}
        onclick={() => (urgente = !urgente)}
        title={urgente ? 'Modo URGENTE ativo (clique para desativar)' : 'Enviar como ALERTA URGENTE'}
        aria-label="{t('Alerta urgente')}"
      >
        🚨
      </button>
      {#if gravandoAudio}
        <div class="rec-bar">
          <span class="rec-dot"></span>
          <span>{t('Gravando áudio ·')} <strong>{fmtTempo(segundosAudio)}</strong></span>
          <button type="button" class="btn-ghost" onclick={cancelarGravacao} style="padding:4px 10px;font-size:12px">
            {t('Cancelar')}
          </button>
          <button type="button" class="btn primario" onclick={enviarGravacao} style="padding:4px 12px;font-size:12px">
            {t('Enviar áudio')}
          </button>
        </div>
      {:else}
        <textarea
          bind:this={area}
          value={texto}
          oninput={aoDigitar}
          onkeydown={tecla}
          onpaste={aoColar}
          placeholder={t('Mensagem para {nome}...', { nome: nome })}
          rows="1"
          aria-label="{t('Mensagem')}"
        ></textarea>
        {#if !texto.trim()}
          <button
            type="button"
            class="btn-anexo"
            onclick={iniciarGravacao}
            title="{t('Gravar mensagem de voz')}"
            aria-label="{t('Gravar áudio')}"
          >
            🎙️
          </button>
        {/if}
        <button
          type="submit"
          class="btn-enviar"
          disabled={!texto.trim() || enviando}
          title="{t('Enviar')}"
          aria-label="{t('Enviar mensagem')}"
        >
          ➤
        </button>
      {/if}
    </form>
  {/if}
</section>

{#if apagarAlvo}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) apagarAlvo = null
    }}
  >
    <div
      class="modal"
      style="max-width:360px"
      role="dialog"
      aria-modal="true"
      aria-labelledby="apagar-mensagem-titulo"
    >
      <header class="modal-head">
        <h3 id="apagar-mensagem-titulo">{t('🗑️ Apagar mensagem')}</h3>
        <button class="icon" onclick={() => (apagarAlvo = null)} aria-label="{t('Fechar')}">✕</button>
      </header>
      <div class="modal-body" style="display:flex;flex-direction:column;gap:10px">
        <p class="muted" style="margin:0;font-size:13px">
          {t('Escolha como deseja apagar esta mensagem:')}
        </p>
        {#if apagarAlvo.direcao === 'enviada'}
          <button type="button" class="btn perigo" onclick={() => apagarParaTodos(apagarAlvo.id)}>
            {t('Apagar para todos')}
          </button>
        {/if}
        <button
          type="button"
          class={apagarAlvo.direcao === 'enviada' ? 'btn' : 'btn perigo'}
          onclick={() => apagarParaMim(apagarAlvo.id)}
        >
          {t('Apagar apenas para mim')}
        </button>
        <button type="button" class="btn-ghost" onclick={() => (apagarAlvo = null)}>
          {t('Cancelar')}
        </button>
      </div>
    </div>
  </div>
{/if}

{#if imagemAmpliada}
  <button
    type="button"
    class="img-lightbox"
    aria-label="{t('Fechar')}"
    title="{t('Fechar')}"
    onclick={() => (imagemAmpliada = null)}
  >
    <img src={imagemAmpliada} alt="{t('Visualização ampliada')}" />
  </button>
{/if}

{#if printEditorAberto}
  <div class="overlay" role="presentation">
    <div class="modal" style="max-width:880px">
      <header class="modal-head">
        <h3>{t('✏️ Editar print antes de enviar')}</h3>
        <button class="icon" onclick={fecharEditorPrint} aria-label="{t('Fechar')}">✕</button>
      </header>
      <div class="modal-body" style="display:flex;flex-direction:column;gap:12px;align-items:center">
        <div style="display:flex;align-items:center;gap:8px;width:100%;flex-wrap:wrap">
          <span style="font-size:12px;color:var(--muted)">{t('Rabiscar com:')}</span>
          {#each ['#ef4444', '#facc15', '#3b82f6', '#22c55e'] as cor (cor)}
            <button
              type="button"
              onclick={() => (printCor = cor)}
              aria-label={`Cor ${cor}`}
              style="width:24px;height:24px;border-radius:999px;background:{cor};border:{printCor === cor ? '3px solid var(--text)' : '2px solid var(--border)'};cursor:pointer"
            ></button>
          {/each}
          <button type="button" class="btn-ghost" onclick={desenharBasePrint} style="margin-left:auto;padding:5px 10px;font-size:12px">
            {t('↺ Limpar rabiscos')}
          </button>
        </div>
        <canvas
          bind:this={printCanvas}
          onpointerdown={iniciarRabisco}
          onpointermove={moverRabisco}
          onpointerup={pararRabisco}
          onpointerleave={pararRabisco}
          style="max-width:100%;border-radius:10px;border:1px solid var(--border);cursor:crosshair;touch-action:none"
        ></canvas>
      </div>
      <footer class="modal-foot">
        <button type="button" class="btn-ghost" onclick={fecharEditorPrint}>{t('Cancelar')}</button>
        <button type="button" class="btn primario" onclick={confirmarEnvioPrint} disabled={enviandoPrint}>
          {enviandoPrint ? 'Enviando...' : t('➤ Enviar print')}
        </button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .bubble {
    position: relative;
  }
  .msg-audio-wrap {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 6px;
  }
  .msg-audio {
    width: 240px;
    max-width: 100%;
    height: 36px;
  }
  .rec-bar {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 12px;
    border-radius: 10px;
    background: var(--panel-2);
    border: 1px solid var(--danger);
    font-size: 13px;
  }
  .rec-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--danger);
    flex-shrink: 0;
  }
  .aviso-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .aviso-head {
    font-size: 11px;
    font-weight: 800;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    opacity: 0.85;
  }
  .aviso-ok-badge {
    display: inline-block;
    font-size: 11px;
    font-weight: 700;
    padding: 2px 8px;
    border-radius: 999px;
    background: rgba(34, 197, 94, 0.16);
    color: #16a34a;
  }
  .msg-hover-bar {
    position: absolute;
    top: -18px;
    right: 0;
    left: auto;
    display: none;
    align-items: center;
    white-space: nowrap;
    gap: 2px;
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 999px;
    padding: 2px 6px;
    box-shadow: 0 4px 12px rgba(15, 23, 42, 0.14);
    z-index: 30;
  }
  .bubble.in .msg-hover-bar {
    left: 0;
    right: auto;
  }
  .bubble.out .msg-hover-bar {
    right: 0;
    left: auto;
  }
  .bubble:hover .msg-hover-bar {
    display: flex;
  }
  .msg-hover-bar button {
    border: none;
    background: transparent;
    cursor: pointer;
    font-size: 13px;
    padding: 2px 4px;
    border-radius: 6px;
  }
  .msg-hover-bar button:hover {
    background: #f1f5f9;
  }
  .msg-quote {
    border-left: 3px solid var(--accent);
    background: rgba(15, 23, 42, 0.05);
    padding: 4px 8px;
    border-radius: 4px;
    font-size: 12px;
    color: #475569;
    margin-bottom: 6px;
  }
  .msg-reacoes {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 6px;
  }
  .reacao-pill {
    border: 1px solid #e2e8f0;
    background: #ffffff;
    color: #0f172a;
    border-radius: 999px;
    padding: 1px 7px;
    font-size: 11px;
    cursor: pointer;
  }
  .msg-img-btn {
    display: block;
    padding: 0;
    border: 0;
    background: transparent;
    cursor: zoom-in;
    border-radius: 8px;
  }
  .msg-img-preview {
    max-width: 260px;
    max-height: 200px;
    border-radius: 8px;
    margin-bottom: 6px;
    cursor: zoom-in;
    display: block;
    object-fit: cover;
  }
  .img-lightbox {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
    padding: 0;
    border: 0;
    background: rgba(15, 23, 42, 0.85);
    display: grid;
    place-items: center;
    z-index: 1200;
    cursor: zoom-out;
  }
  .img-lightbox img {
    max-width: 90vw;
    max-height: 90vh;
    border-radius: 10px;
  }
  .reply-banner,
  .pin-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 14px;
    background: #f8fafc;
    border-bottom: 1px solid #e2e8f0;
    font-size: 12px;
    color: #0f172a;
  }
  .rapidas-box {
    padding: 10px 14px;
    background: #f8fafc;
    border-top: 1px solid #e2e8f0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .rapidas-list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .rapida-item {
    display: inline-flex;
    align-items: center;
    background: #ffffff;
    border: 1px solid #cbd5e1;
    border-radius: 999px;
    overflow: hidden;
  }
  .rapida-send {
    border: none;
    background: transparent;
    padding: 5px 10px;
    font-size: 12px;
    cursor: pointer;
    color: #0f172a;
  }
  .rapida-send:hover {
    background: #eef2f6;
  }
  .rapida-del {
    border: none;
    background: transparent;
    padding: 5px 7px;
    font-size: 11px;
    cursor: pointer;
    color: #94a3b8;
  }
  .rapidas-add {
    display: flex;
    gap: 6px;
  }
  .rapidas-add input,
  .rapidas-box input {
    flex: 1;
    padding: 6px 10px;
    border: 1px solid #cbd5e1;
    border-radius: 8px;
    font-size: 12px;
  }
  .mais-menu {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 8px 14px;
    background: #f8fafc;
    border-top: 1px solid #e2e8f0;
  }
  .mais-menu button {
    border: 1px solid #cbd5e1;
    background: #ffffff;
    color: #0f172a;
    border-radius: 999px;
    padding: 6px 12px;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }
  .mais-menu button:hover {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .poll-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 230px;
  }
  .poll-title {
    font-weight: 700;
    font-size: 14px;
    color: #0f172a;
  }
  .poll-opt {
    position: relative;
    overflow: hidden;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border-radius: 8px;
    border: 1px solid #cbd5e1;
    background: #ffffff;
    color: #0f172a;
    font-size: 13px;
    cursor: pointer;
    text-align: left;
  }
  .poll-opt.escolhida {
    border-color: var(--accent);
    font-weight: 700;
  }
  .poll-bar {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: var(--accent-soft);
    pointer-events: none;
    transition: width 0.25s ease;
  }
  .poll-lbl,
  .poll-stat {
    position: relative;
    z-index: 1;
  }
  .poll-stat {
    font-size: 11px;
    color: #64748b;
  }
  .poll-foot {
    font-size: 11px;
    color: #64748b;
  }
  .fx-msg {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 180px;
    max-width: 360px;
    margin-top: 2px;
  }
  .fx-msg-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    font-size: 11.5px;
    font-weight: 700;
    color: var(--text, #0f172a);
  }
  .fx-msg-meta {
    font-size: 10px;
    font-weight: 500;
    color: var(--muted, #64748b);
    white-space: nowrap;
  }
  .galeria-box {
    padding: 10px 16px;
    background: #f8fafc;
    border-bottom: 1px solid #e2e8f0;
    max-height: 220px;
    overflow-y: auto;
  }
  .galeria-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 8px;
    font-size: 13px;
  }
  .galeria-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(92px, 1fr));
    gap: 8px;
  }
  .galeria-item {
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 8px;
    padding: 6px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    font-size: 11px;
  }
  .galeria-img-btn {
    display: block;
    width: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    border-radius: 6px;
    cursor: zoom-in;
  }
  .galeria-item img {
    width: 100%;
    height: 60px;
    object-fit: cover;
    border-radius: 6px;
    cursor: zoom-in;
    display: block;
  }
  .galeria-doc {
    height: 60px;
    display: grid;
    place-items: center;
    font-size: 24px;
  }
  .galeria-item span {
    width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: center;
  }
</style>
