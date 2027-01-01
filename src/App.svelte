<script>
  import { t, obterIdioma } from './lib/i18n.svelte.js'
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
  import { getCurrentWebview } from '@tauri-apps/api/webview'
  import { getCurrentWindow } from '@tauri-apps/api/window'
  import { Image as TauriImage } from '@tauri-apps/api/image'
  import { check } from '@tauri-apps/plugin-updater'
  import { relaunch } from '@tauri-apps/plugin-process'
  import {
    isPermissionGranted,
    requestPermission,
    sendNotification
  } from '@tauri-apps/plugin-notification'
  import Sidebar from './lib/components/Sidebar.svelte'
  import Chat from './lib/components/Chat.svelte'
  import Agenda from './lib/components/Agenda.svelte'
  import Settings from './lib/components/Settings.svelte'
  import CallModal from './lib/components/CallModal.svelte'
  import GroupCallModal from './lib/components/GroupCallModal.svelte'
  import OnboardingModal from './lib/components/OnboardingModal.svelte'
  import TermosModal from './lib/components/TermosModal.svelte'
  import BroadcastModal from './lib/components/BroadcastModal.svelte'
  import NotasModal from './lib/components/NotasModal.svelte'
  import GruposModal from './lib/components/GruposModal.svelte'
  import DescobrirModal from './lib/components/DescobrirModal.svelte'
  import RemoteModal from './lib/components/RemoteModal.svelte'
  import NavRail from './lib/components/NavRail.svelte'
  import Chamadas from './lib/components/Chamadas.svelte'
  import Busca from './lib/components/Busca.svelte'
  import { iniciarToqueChamada, pararToqueChamada, tocarSom } from './lib/sound.js'
  import { rotuloEfeitoLocal } from './lib/locales/efeitos.js'
  import { api } from './lib/api.js'
  import { VERSAO_TERMOS, registrarAceite, termosAceitos } from './lib/termos.js'

  let status = $state(null)
  let contatos = $state([])
  let conversas = $state([])
  let descobertos = $state([])
  let atual = $state(null)
  let mensagens = $state([])
  let digitando = $state(false)
  let ofertas = $state([])
  let progressos = $state({})
  let toasts = $state([])
  let agendaAberta = $state(false)
  let configAberta = $state(false)
  let onboardingAberto = $state(false)
  let termosAceitosOk = $state(termosAceitos())
  let termosLeituraAberto = $state(false)
  let chatNaChamada = $state(false)

  function aceitarTermos() {
    registrarAceite(VERSAO_TERMOS)
    termosAceitosOk = true
    termosLeituraAberto = false
    toast(t('Termos aceitos. Bem-vindo ao PontoLAN!'), 'ok')
  }
  let temaEscuro = $state(localStorage.getItem('pontolan_theme') === 'dark')

  function fecharTodasAbas() {
    agendaAberta = false
    configAberta = false
    broadcastAberto = false
    notasAberto = false
    salasAberto = false
    descobrirAberto = false
    chamadasAberto = false
    buscaAberto = false
  }

  // Contextual modals (Discover, Rooms, Broadcast, and Notes) no longer have
  // their own tabs: they open on top of the current conversation.
  function abrirModal(nome) {
    fecharTodasAbas()
    if (nome === 'descobrir') descobrirAberto = true
    else if (nome === 'salas') salasAberto = true
    else if (nome === 'broadcast') broadcastAberto = true
    else if (nome === 'notas') notasAberto = true
  }

  function abrirAba(alvo) {
    const jaAberta = abaAtiva === alvo
    fecharTodasAbas()
    if (jaAberta || alvo === 'chats') return
    if (alvo === 'chamadas') abrirChamadas()
    else if (alvo === 'agenda') agendaAberta = true
    else if (alvo === 'ajustes') configAberta = true
  }

  const abaAtiva = $derived(
    chamadasAberto
      ? 'chamadas'
      : buscaAberto
        ? 'busca'
        : agendaAberta
          ? 'agenda'
          : configAberta
            ? 'ajustes'
            : 'chats'
  )

  $effect(() => {
    document.documentElement.setAttribute('data-theme', temaEscuro ? 'dark' : 'light')
  })

  function alternarTema() {
    temaEscuro = !temaEscuro
    localStorage.setItem('pontolan_theme', temaEscuro ? 'dark' : 'light')
  }
  let broadcastAberto = $state(false)
  let notasAberto = $state(false)
  let salasAberto = $state(false)
  let descobrirAberto = $state(false)
  let mensagensGrupo = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem('pontolan_grupo_msgs') || '[]')
      } catch {
        return []
      }
    })()
  )

  function registrarMsgGrupo(item) {
    mensagensGrupo = [...mensagensGrupo.slice(-199), item]
    localStorage.setItem('pontolan_grupo_msgs', JSON.stringify(mensagensGrupo))
  }
  let alertaUrgente = $state(null) // { contato, texto }
  let pedidoConexao = $state(null) // { id, nome, host, porta, fingerprint }
  let encaminhando = $state(null) // message to forward
  let updateDisponivel = $state(null) // Tauri update object
  let atualizandoApp = $state(false)
  let verificandoUpdate = false
  let notifMensagem = $state(null) // { contato, texto }
  let notifTimer = null
  let avatares = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem('pontolan_avatares_peers') || '{}')
      } catch {
        return {}
      }
    })()
  )
  const ultimoAutoReply = new Map()

  function enviarMeuAvatarParaOnline() {
    const meu = localStorage.getItem('pontolan_avatar') || ''
    if (!meu) return
    for (const c of contatos) {
      if (c.online) {
        api.enviarSinalRemoto(c.nome, { tipo: 'avatar', dataUrl: meu }).catch(() => {})
      }
    }
  }

  function mostrarNotifMensagem(contato, texto) {
    notifMensagem = { contato, texto }
    if (notifTimer) clearTimeout(notifTimer)
    notifTimer = setTimeout(() => {
      notifMensagem = null
    }, 10000)
  }

  async function notificarAtualizacao(versao) {
    try {
      let permitido = await isPermissionGranted()
      if (!permitido) {
        const resposta = await requestPermission()
        permitido = resposta === 'granted'
      }
      if (permitido) {
        sendNotification({
          title: t('PontoLAN — Atualização disponível'),
          body: t('A versão {versao} está pronta para instalar. Abra o PontoLAN para atualizar.', { versao: versao })
        })
      }
    } catch {
      // No permission or unsupported environment: the on-screen banner still applies.
    }
  }

  async function verificarAtualizacao(notificarSeHouver = false) {
    if (verificandoUpdate) return
    verificandoUpdate = true
    try {
      const up = await check()
      if (!up || localStorage.getItem('pontolan_skip_update') === up.version) return
      updateDisponivel = up
      if (
        notificarSeHouver &&
        localStorage.getItem('pontolan_update_notified') !== up.version
      ) {
        localStorage.setItem('pontolan_update_notified', up.version)
        await notificarAtualizacao(up.version)
      }
    } catch {
      // offline, portable app, or endpoint without a release yet: stay quiet
    } finally {
      verificandoUpdate = false
    }
  }

  async function instalarUpdateBanner() {
    if (!updateDisponivel || atualizandoApp) return
    atualizandoApp = true
    try {
      toast(t('Baixando PontoLAN {versao}... O app será reiniciado ao concluir.', { versao: updateDisponivel.version }), 'ok')
      await updateDisponivel.downloadAndInstall()
      if (!navigator.userAgent.includes('Windows')) {
        await relaunch()
      }
    } catch (e) {
      toast(t('Erro ao atualizar: {erro}', { erro: e }), 'erro')
      atualizandoApp = false
    }
  }

  function dispensarUpdate(naoMostrarMais = false) {
    if (naoMostrarMais && updateDisponivel?.version) {
      localStorage.setItem('pontolan_skip_update', updateDisponivel.version)
    }
    updateDisponivel = null
  }

  // Ensures the Blue theme (#2563eb) as default in new and updated installations
  try {
    if (!localStorage.getItem('pontolan_accent_default_blue')) {
      localStorage.removeItem('pontolan_accent')
      localStorage.removeItem('pontolan_accent_strong')
      localStorage.removeItem('pontolan_accent_soft')
      localStorage.setItem('pontolan_accent_default_blue', '1')
    }
    const cor = localStorage.getItem('pontolan_accent') || '#2563eb'
    const corStrong = localStorage.getItem('pontolan_accent_strong') || '#4f46e5'
    const corSoft = localStorage.getItem('pontolan_accent_soft') || 'rgba(37, 99, 235, 0.12)'
    document.documentElement.style.setProperty('--accent', cor)
    document.documentElement.style.setProperty('--accent-strong', corStrong)
    document.documentElement.style.setProperty('--accent-soft', corSoft)
  } catch {}

  function onTeclaGlobal(e) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault()
      abrirBusca()
    }
  }

  async function apagarConversa(nomeAlvo) {
    if (!nomeAlvo) return
    try {
      await api.removerContato(nomeAlvo)
      if (atual === nomeAlvo) {
        atual = null
        mensagens = []
      }
      await carregarBase()
      toast(t('Conversa com {nome} apagada', { nome: nomeAlvo }), 'ok')
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function limparConversaAtual(nomeAlvo) {
    if (!nomeAlvo) return
    try {
      await api.limparConversa(nomeAlvo)
      if (atual === nomeAlvo) mensagens = []
      await carregarBase()
      toast(t('Histórico de {nome} limpo', { nome: nomeAlvo }), 'ok')
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function encaminharPara(alvo) {
    if (!encaminhando || !alvo) return
    const textoEnc = encaminhando.texto || encaminhando.arquivo?.nome || ''
    encaminhando = null
    try {
      await api.enviar(alvo, `↪ [Encaminhado]\n${textoEnc}`)
      toast(t('Mensagem encaminhada para {nome}', { nome: alvo }), 'ok')
      await carregarBase()
    } catch (e) {
      toast(e, 'erro')
    }
  }
  let lembretes = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem('pontolan_lembretes') || '[]')
      } catch {
        return []
      }
    })()
  )

  function salvarLembretes(lista) {
    lembretes = lista
    localStorage.setItem('pontolan_lembretes', JSON.stringify(lista))
  }

  function adicionarLembrete(item) {
    salvarLembretes([...lembretes, item])
  }

  function removerLembrete(id) {
    salvarLembretes(lembretes.filter((l) => l.id !== id))
  }

  async function responderPedidoConexao(aceitar) {
    if (!pedidoConexao) return
    const p = pedidoConexao
    pedidoConexao = null
    try {
      await api.responderConvite(p.id, aceitar)
      if (aceitar) {
        toast(t('{nome} aceito! Ele agora pode conversar com você.', { nome: p.nome }), 'ok')
        await carregarBase()
      }
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function confirmarUrgente() {
    if (!alertaUrgente) return
    const alvo = alertaUrgente.contato
    alertaUrgente = null
    if (alvo) {
      try {
        await api.enviar(alvo, t('✅ Ciente do alerta urgente!'))
        await carregarBase()
      } catch {}
    }
  }
  let chamadaAtiva = $state(false)
  let chamadaRecebida = $state(null)
  let chamadaGrupoAtiva = $state(false)
  let chamadaGrupoConvite = $state(false)
  let chamadaComVideo = $state(true)
  const emChamada = $derived(chamadaAtiva || chamadaGrupoAtiva)

  $effect(() => {
    const tocando = !!(chamadaRecebida || chamadaGrupoConvite)
    ;(async () => {
      try {
        const win = getCurrentWindow()
        if (tocando) {
          await win.unminimize()
          await win.show()
          await win.setAlwaysOnTop(true)
          await win.setFocus()
          await win.requestUserAttention(2)
        } else {
          await win.setAlwaysOnTop(false)
        }
      } catch {}
    })()
    if (!tocando) {
      pararToqueChamada()
    }
  })
  let callModal = $state(null)
  let groupCallModal = $state(null)
  let remoteModal = $state(null)
  let chamadasModal = $state(null)
  let buscaModal = $state(null)
  let chamadasAberto = $state(false)
  let buscaAberto = $state(false)
  let chamadas = $state([])
  // Record of the ongoing call, to save in history when it ends.
  let chamadaInfo = null
  let somAtivo = $state(localStorage.getItem('pontolan_som') !== '0')

  async function janelaFocada() {
    try {
      const win = getCurrentWindow()
      const focada = await win.isFocused()
      return focada && !document.hidden
    } catch {
      return !document.hidden && document.hasFocus()
    }
  }

  async function notificar(titulo, corpo, forcar = false) {
    try {
      const focada = await janelaFocada()
      if (!forcar && focada) return
      const alvoNome = titulo
        .replace(/^PontoLAN\s*[—-]\s*/, '')
        .replace(/^📢\s*(?:Aviso Geral|Broadcast|Aviso General)\s*[—-]\s*/, '')
      invoke('show_toast_popup', { remetente: alvoNome || titulo, texto: corpo }).catch(() => {})
    } catch {}
  }

  async function chamarAtencaoJanela(nivel = 1) {
    try {
      const win = getCurrentWindow()
      const focada = await win.isFocused()
      if (!focada) {
        await win.requestUserAttention(nivel)
      }
    } catch {}
  }

  function novoId() {
    return globalThis.crypto?.randomUUID?.() ?? String(Math.random()).slice(2)
  }

  function toast(texto, tipo = 'info') {
    const id = novoId()
    toasts = [...toasts, { id, texto: String(texto), tipo }]
    setTimeout(() => {
      toasts = toasts.filter((t) => t.id !== id)
    }, 4200)
  }

  async function abrirChamadas() {
    chamadasAberto = true
    try {
      chamadas = await api.chamadas()
      await api.marcarChamadasVistas()
      await carregarBase()
    } catch (e) {
      toast(e, 'erro')
    }
  }

  function abrirBusca() {
    fecharTodasAbas()
    buscaAberto = true
    setTimeout(() => buscaModal?.focar(), 30)
  }

  async function mudarPresenca(estado) {
    try {
      await api.definirPresenca(estado)
      await carregarBase()
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function carregarBase() {
    try {
      const [s, c, cv, d] = await Promise.all([
        api.status(),
        api.contatos(),
        api.conversas(),
        api.descobertos()
      ])
      status = s
      // Backend presence is authoritative (including automatic away/busy).
      if (s?.presenca) localStorage.setItem('pontolan_status', s.presenca)
      contatos = c
      conversas = cv
      descobertos = d
      if (!localStorage.getItem('pontolan_nome_definido')) {
        onboardingAberto = true
      }
    } catch {
      // the backend may not be ready yet during polling
    }
  }

  async function abrirConversa(nome) {
    fecharTodasAbas()
    atual = nome
    digitando = false
    try {
      mensagens = await api.mensagens(nome)
      await api.marcarLido(nome)
      conversas = conversas.map((c) => (c.nome === nome ? { ...c, nao_lidas: 0 } : c))
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function novaConversa(nome) {
    const alvo = String(nome ?? '').trim()
    if (!alvo) return false
    try {
      const r = await api.conectar(alvo)
      if (!r.ok) {
        toast(r.mensagem || t('não consegui conectar'), 'erro')
        return false
      }
      await carregarBase()
      await abrirConversa(r.nome || alvo)
      toast(t('conectado a {nome}', { nome: r.nome || alvo }), 'ok')
      return true
    } catch (e) {
      toast(e, 'erro')
      return false
    }
  }

  async function conectarContato(nome) {
    try {
      const r = await api.conectar(nome)
      if (!r.ok) toast(r.mensagem || t('sem conexão'), 'erro')
      else toast(t('conectado a {nome}', { nome: nome }), 'ok')
      await carregarBase()
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function adicionarDescoberto(item) {
    try {
      await api.adicionarContato(item.nome, item.host, item.porta)
      await carregarBase()
      await novaConversa(item.nome)
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function enviar(texto) {
    if (!atual) return false
    try {
      const m = await api.enviar(atual, texto)
      tocarSom('enviar')
      if (!mensagens.some((x) => x.id === m.id)) mensagens = [...mensagens, m]
      if (m.status === 'pendente') {
        toast(t('{nome} está offline — a mensagem sai sozinha quando ele conectar', { nome: atual }), 'info')
      }
      await carregarBase()
      return true
    } catch (e) {
      toast(e, 'erro')
      return false
    }
  }

  function avisarDigitando() {
    if (atual) api.digitar(atual).catch(() => {})
  }

  async function enviarArquivo(caminho) {
    if (!atual) {
      toast(t('abra uma conversa antes de enviar arquivos'), 'erro')
      return
    }
    try {
      // `send_path` zips the folder in the backend; files go directly.
      const m = await api.enviarCaminho(atual, caminho)
      if (m?.id && !mensagens.some((x) => x.id === m.id)) {
        mensagens = [...mensagens, m]
      } else {
        mensagens = await api.mensagens(atual)
      }
      await carregarBase()
      const nomeArq = String(m?.arquivo?.nome || caminho).split(/[\\/]/).pop() || ''
      const ehVoz = /^audio-\d{8}-\d{6}\.(wav|webm|ogg|mp3|m4a)$/i.test(nomeArq)
      toast(t('{tipo} colocado na fila de envio', { tipo: t(ehVoz ? 'áudio' : 'arquivo') }), 'ok')
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function aceitarArquivo(oferta) {
    try {
      await api.aceitarArquivo(oferta.contato, oferta.id)
      ofertas = ofertas.filter((o) => o.id !== oferta.id)
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function recusarArquivo(oferta) {
    try {
      await api.recusarArquivo(oferta.contato, oferta.id)
      ofertas = ofertas.filter((o) => o.id !== oferta.id)
    } catch (e) {
      toast(e, 'erro')
    }
  }

  async function abrirChamada(video) {
    if (!atual) {
      toast(t('abra uma conversa antes de ligar'), 'erro')
      return
    }
    if (!contatoAtual?.online) {
      toast(t('{nome} está offline — chamadas exigem a máquina conectada', { nome: atual }), 'erro')
      return
    }

    pararToqueChamada()
    chamadaRecebida = null
    chamadaComVideo = video
    chamadaAtiva = true
    chamadaInfo = {
      nome: atual,
      video,
      direcao: 'enviada',
      inicio: Date.now(),
      atendida: false,
      atendidaEm: null,
      motivo: null
    }

    try {
      await callModal?.iniciar(atual, video)
    } catch (e) {
      chamadaAtiva = false
      chamadaInfo = null
      toast(e?.message || t('não consegui acessar microfone/câmera'), 'erro')
    }
  }

  /// Saves the call in history and updates the missed-call counter.
  async function fecharChamada(motivo = null) {
    pararToqueChamada()
    chamadaAtiva = false
    pararToqueChamada()
    chamadaRecebida = null

    const info = chamadaInfo
    chamadaInfo = null
    if (!info) return

    // The reason may come from the button (decline) or the signal received from the other side.
    const razao = motivo || info.motivo
    const inicioContagem = info.atendidaEm || info.inicio
    const duracao = info.atendida
      ? Math.max(1, Math.round((Date.now() - inicioContagem) / 1000))
      : 0
    const status = info.atendida
      ? 'atendida'
      : info.direcao === 'recebida'
        ? razao === 'recusada'
          ? 'recusada'
          : 'perdida'
        : razao === 'recusada'
          ? 'recusada'
          : 'falhou'

    try {
      await api.registrarChamada({
        contato: info.nome,
        video: info.video,
        direcao: info.direcao,
        status,
        inicio: info.inicio,
        duracao
      })
      if (chamadasAberto) chamadas = await api.chamadas()
      await carregarBase()
    } catch {
      // history is secondary: it must never get in the way of ending the call
    }
  }

  function aceitarChamada(video) {
    pararToqueChamada()
    chamadaComVideo = video
    pararToqueChamada()
    chamadaRecebida = null
    chamadaAtiva = true
    if (chamadaInfo) {
      chamadaInfo.atendida = true
      chamadaInfo.atendidaEm = Date.now()
    }
  }

  onMount(() => {
    const cancelamentos = []
    let vivo = true

    // Lightweight activity heartbeat; the backend uses the native global idle
    // timer on Windows and this fallback on other platforms.
    let ultimoHeartbeat = 0
    const aoAtividade = () => {
      const agora = Date.now()
      if (agora - ultimoHeartbeat < 5000) return
      ultimoHeartbeat = agora
      api.registrarAtividade().catch(() => {})
    }
    const eventosAtividade = ['pointermove', 'pointerdown', 'keydown', 'wheel']
    for (const evento of eventosAtividade) {
      window.addEventListener(evento, aoAtividade, { passive: true })
    }

    ;(async () => {
      await carregarBase()
      aoAtividade()

      cancelamentos.push(
        await listen('mensagem', async (e) => {
          if (!vivo) return
          const msg = e.payload?.mensagem || e.payload || {}
          const nome = e.payload?.nome || msg?.contato || ''
          if (msg?.direcao === 'recebida') {
            const txt = msg?.texto || ''
            const matchAvisoOk = txt.match(/^\[aviso-ok:([^\]]+)\]$/)
            if (matchAvisoOk) {
              const avId = matchAvisoOk[1]
              const quem = msg?.contato || nome
              if (quem) {
                try {
                  const lista = JSON.parse(localStorage.getItem('pontolan_broadcasts') || '[]')
                  if (Array.isArray(lista)) {
                    const atualizada = lista.map((item) =>
                      item.id === avId && !item.confirmados.includes(quem)
                        ? { ...item, confirmados: [...item.confirmados, quem] }
                        : item
                    )
                    localStorage.setItem('pontolan_broadcasts', JSON.stringify(atualizada))
                    window.dispatchEvent(new Event('pontolan-broadcast-lido'))
                  }
                } catch {}
              }
            }
            const matchGrupo = txt.match(/^\[grupo:([^\]]+)\]\s*(.*)$/s)
            if (matchGrupo) {
              registrarMsgGrupo({
                id: msg?.id || `${Date.now()}`,
                grupo: matchGrupo[1],
                de: msg?.contato || nome || t('Colega'),
                texto: matchGrupo[2],
                hora: new Date().toLocaleTimeString().slice(0, 5),
                eu: false
              })
            }
            const ehAvisoGeral = /^📢\s*\[AVISO:/.test(txt)
            const focadaAgora = await janelaFocada()
            if (txt.includes('🚨 [URGENTE]')) {
              if (somAtivo) tocarSom('urgente')
              alertaUrgente = { contato: msg?.contato || nome || t('Setor'), texto: txt }
              await chamarAtencaoJanela(2)
              if (!focadaAgora) notificar(t('🚨 URGENTE — {nome}', { nome: msg?.contato || nome }), txt)
            } else if (ehAvisoGeral) {
              if (somAtivo) tocarSom('aviso')
              const quemEnviou = msg?.contato || nome || t('Aviso Geral')
              const corpoAviso = txt.replace(/^📢\s*\[AVISO:[^\]]+\]\s*/, '')
              if (focadaAgora) {
                if (quemEnviou !== atual) {
                  mostrarNotifMensagem(`📢 ${quemEnviou}`, corpoAviso || t('Novo aviso geral'))
                }
              } else {
                await chamarAtencaoJanela(2)
                notificar(t('📢 Aviso Geral — {nome}', { nome: quemEnviou }), corpoAviso || txt)
              }
            } else if (!/^\[(react|edit|del|vote|rsvp|aviso-ok):/.test(txt)) {
              if (somAtivo) tocarSom('receber')
              const nomeArq = msg?.arquivo?.nome || ''
              const ehVoz = /^audio-\d{8}-\d{6}\.(wav|webm|ogg|mp3|m4a)$/i.test(nomeArq)
              const mFx = txt.match(/^\[fx:([^\]]+)\]$/)
              const previa = mFx
                ? rotuloEfeitoLocal(mFx[1], obterIdioma())
                : txt || (ehVoz ? t('🎙️ Mensagem de voz') : nomeArq) || t('Novo arquivo recebido')
              const quemEnviou = msg?.contato || nome || t('Nova mensagem')
              if (focadaAgora) {
                if (quemEnviou !== atual) {
                  mostrarNotifMensagem(quemEnviou, previa)
                }
              } else {
                await chamarAtencaoJanela(1)
                notificar(`PontoLAN — ${quemEnviou}`, previa)
              }
            }
            // Auto-reply when Away or Busy (max once every 5 min per contact)
            const st = localStorage.getItem('pontolan_status') || 'disponivel'
            const autoMsg = (
              localStorage.getItem('pontolan_auto_reply') ??
              t('No momento estou ausente/ocupado, respondo em breve!')
            ).trim()
            const remetente = msg?.contato || nome
            if (
              remetente &&
              autoMsg &&
              (st === 'ausente' || st === 'ocupado') &&
              !txt.startsWith('🤖 [Auto]') &&
              !/^\[(react|edit|del|grupo|vote|rsvp|aviso-ok|fx):/.test(txt)
            ) {
              const agoraMs = Date.now()
              const prev = ultimoAutoReply.get(remetente) || 0
              if (agoraMs - prev > 5 * 60 * 1000) {
                ultimoAutoReply.set(remetente, agoraMs)
                api.enviar(remetente, `🤖 [Auto] ${autoMsg}`).catch(() => {})
              }
            }
          }
          if (nome === atual) {
            if (!mensagens.some((m) => m.id === msg.id)) {
              mensagens = [...mensagens, msg]
            }
            if (msg.direcao === 'recebida' && (await janelaFocada())) {
              api.marcarLido(nome).catch(() => {})
            }
          }
          await carregarBase()
        })
      )

      cancelamentos.push(
        await listen('status', (e) => {
          if (!vivo) return
          const { nome, id, status: novo } = e.payload
          if (nome === atual) {
            mensagens = mensagens.map((m) => (m.id === id ? { ...m, status: novo } : m))
          }
        })
      )

      cancelamentos.push(
        await listen('presenca', async () => {
          if (vivo) await carregarBase()
        })
      )

      cancelamentos.push(
        await listen('digitando', (e) => {
          if (!vivo) return
          if (e.payload.nome === atual) {
            digitando = !!e.payload.on
            if (digitando) setTimeout(() => (digitando = false), 4000)
          }
        })
      )

      cancelamentos.push(
        await listen('abrir-conversa', async (e) => {
          if (!vivo) return
          const n = e.payload?.nome
          if (n) await abrirConversa(n)
        })
      )

      cancelamentos.push(
        await listen('contatos', () => vivo && carregarBase())
      )

      cancelamentos.push(
        await listen('contato-renomeado', async (e) => {
          if (!vivo) return
          const { antigo, novo } = e.payload || {}
          if (antigo && novo) {
            if (avatares[antigo]) {
              const copia = { ...avatares, [novo]: avatares[antigo] }
              delete copia[antigo]
              avatares = copia
              localStorage.setItem('pontolan_avatares', JSON.stringify(copia))
            }
            if (atual === antigo) {
              atual = novo
            }
            await carregarBase()
          }
        })
      )

      cancelamentos.push(
        await listen('descobertos', (e) => {
          if (vivo && Array.isArray(e.payload?.peers)) descobertos = e.payload.peers
        })
      )

      cancelamentos.push(
        await listen('pedido-conexao', (e) => {
          if (!vivo || !e.payload) return
          if (somAtivo) tocarSom('receber')
          pedidoConexao = e.payload
          notificar(
            t('PontoLAN — Solicitação por IP'),
            t('{nome} ({host}) quer conectar com você', { nome: e.payload.nome, host: e.payload.host })
          )
        })
      )

      cancelamentos.push(
        await listen('convite-aceito', async (e) => {
          if (!vivo) return
          const { nome: n, host: h } = e.payload || {}
          toast(t('✅ {nome} aceitou sua solicitação e aparece nas conversas!', { nome: n || h }), 'ok')
          await carregarBase()
          if (n) await abrirConversa(n)
        })
      )

      cancelamentos.push(
        await listen('convite-recusado', (e) => {
          if (!vivo) return
          toast(t('❌ Solicitação recusada por {nome}', { nome: e.payload?.host || 'computador remoto' }), 'erro')
        })
      )

      cancelamentos.push(
        await listen('alerta', (e) => {
          if (vivo) toast(e.payload?.mensagem || t('alerta de segurança'), 'erro')
        })
      )

      cancelamentos.push(
        await listen('arquivo-oferta', async (e) => {
          if (!vivo) return
          const o = e.payload
          if (!o?.id) return
          const ehVoz = /^audio-\d{8}-\d{6}\.(wav|webm|ogg|mp3|m4a)$/i.test(o.nome || '')
          if (ehVoz) {
            // Voice messages are accepted automatically so the player appears right away and 'mensagem' is emitted
            api.aceitarArquivo(o.contato, o.id).catch(() => {
              if (!ofertas.some((x) => x.id === o.id)) ofertas = [...ofertas, o]
            })
            return
          }
          if (!ofertas.some((x) => x.id === o.id)) ofertas = [...ofertas, o]
          if (somAtivo) tocarSom('receber')
          const focadaAgora = await janelaFocada()
          const textoArq = t('📄 Arquivo: {nome}', { nome: o.nome })
          if (focadaAgora) {
            if (o.contato !== atual) {
              mostrarNotifMensagem(o.contato, textoArq)
            }
          } else {
            await chamarAtencaoJanela(1)
            notificar(`PontoLAN — ${o.contato}`, textoArq)
          }
        })
      )

      cancelamentos.push(
        await listen('arquivo-progresso', (e) => {
          if (!vivo) return
          const p = e.payload
          progressos = { ...progressos, [p.id]: p }
        })
      )

      cancelamentos.push(
        await listen('arquivo-concluido', async (e) => {
          if (!vivo) return
          if (e.payload?.contato === atual) {
            try {
              mensagens = await api.mensagens(atual)
            } catch {
              // ignore
            }
          }
          await carregarBase()
        })
      )

      cancelamentos.push(
        await listen('arquivo-erro', (e) => {
          if (vivo) toast(e.payload?.mensagem || t('falha no arquivo'), 'erro')
        })
      )

      cancelamentos.push(
        await listen('remoto-sinal', (e) => {
          if (!vivo) return
          const { nome: quem, sinal } = e.payload || {}
          if (quem && sinal) {
            if (sinal.tipo === 'avatar' && typeof sinal.dataUrl === 'string') {
              const novo = { ...avatares, [quem]: sinal.dataUrl }
              avatares = novo
              try {
                localStorage.setItem('pontolan_avatares_peers', JSON.stringify(novo))
              } catch {}
              return
            }
            if (sinal.tipo === 'request') {
              if (somAtivo) tocarSom('receber')
              notificar(t('PontoLAN — Acesso remoto'), t('{nome} solicitou acesso remoto', { nome: quem }))
            }
            remoteModal?.processarSinal(quem, sinal)
          }
        })
      )

      cancelamentos.push(
        await listen('chamada-sinal', (e) => {
          if (!vivo) return
          const { nome: quem, sinal } = e.payload || {}
          if (!quem || !sinal) return

          if (sinal.grupo) {
            if (sinal.tipo === 'group-invite') {
              if (somAtivo) iniciarToqueChamada()
              chamarAtencaoJanela(2)
              notificar(t('📹 Chamada em grupo — PontoLAN'), t('{nome} convidou para uma chamada de vídeo em grupo', { nome: quem }))
            }
            groupCallModal?.processarSinal(quem, sinal)
            return
          }

          if (sinal.tipo === 'offer') {
            if (chamadaAtiva) {
              api.enviarSinalChamada(quem, { tipo: 'reject' }).catch(() => {})
              return
            }
            if (somAtivo) iniciarToqueChamada()
            chamarAtencaoJanela(2)
            notificar(
              sinal.video ? t('📹 Chamada de vídeo — PontoLAN') : t('📞 Chamada de voz — PontoLAN'),
              t('{nome} está ligando para você', { nome: quem })
            )
            chamadaRecebida = { nome: quem, sdp: sinal.sdp, video: !!sinal.video }
            chamadaComVideo = !!sinal.video
            chamadaInfo = {
              nome: quem,
              video: !!sinal.video,
              direcao: 'recebida',
              inicio: Date.now(),
              atendida: false,
              atendidaEm: null,
              motivo: null
            }
            return
          }

          if (sinal.tipo === 'reject' || sinal.tipo === 'hangup') {
            pararToqueChamada()
          }

          // "reject"/"hangup" before answering: records the real reason.
          if (
            chamadaInfo &&
            !chamadaInfo.atendida &&
            (sinal.tipo === 'reject' || sinal.tipo === 'hangup')
          ) {
            chamadaInfo.motivo = sinal.tipo === 'reject' ? 'recusada' : null
          }

          // ICE, answer, hangup, and reject go to the modal: it queues the
          // candidates until the peer exists instead of dropping them.
          callModal?.processarSinal(sinal, quem)
        })
      )

      const webview = getCurrentWebview()
      cancelamentos.push(
        await webview.onDragDropEvent((event) => {
          if (event.payload?.type !== 'drop') return
          const paths = event.payload?.paths || []
          if (!paths.length) return
          const alvoRemoto = remoteModal?.parAtivo?.()
          if (alvoRemoto) {
            paths.forEach((p) => api.enviarCaminho(alvoRemoto, p).catch((e) => toast(e, 'erro')))
            toast(t('Enviando arquivo(s) para {nome} no acesso remoto', { nome: alvoRemoto }), 'ok')
            return
          }
          if (!atual) {
            toast(t('abra uma conversa antes de soltar arquivos ou pastas'), 'erro')
            return
          }
          paths.forEach((p) => enviarArquivo(p))
        })
      )
    })()

    function atalho(e) {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        abrirBusca()
      }
    }
    window.addEventListener('keydown', atalho)

    const timer = setInterval(() => {
      carregarBase()
      const agora = Date.now()
      const vencidos = lembretes.filter((l) => l.disparaEm <= agora)
      if (vencidos.length > 0) {
        salvarLembretes(lembretes.filter((l) => l.disparaEm > agora))
        for (const v of vencidos) {
          if (somAtivo) tocarSom('urgente')
          toast(t('⏰ Lembrete: {texto}', { texto: v.texto }), 'ok')
          notificar(t('⏰ Lembrete — PontoLAN'), v.texto)
        }
      }
    }, 5000)

    // Checks for updates on open and every hour, with a native notification.
    const abrirUpdate = setTimeout(() => {
      enviarMeuAvatarParaOnline()
      verificarAtualizacao(true)
    }, 4000)
    const timerUpdate = setInterval(() => verificarAtualizacao(true), 60 * 60 * 1000)

    window.addEventListener('pontolan-avatar', enviarMeuAvatarParaOnline)
    const aoFocar = () => {
      if (atual) {
        api.marcarLido(atual).then(() => carregarBase()).catch(() => {})
      }
    }
    window.addEventListener('focus', aoFocar)

    return () => {
      vivo = false
      pararToqueChamada()
      clearInterval(timer)
      clearTimeout(abrirUpdate)
      clearInterval(timerUpdate)
      window.removeEventListener('keydown', atalho)
      window.removeEventListener('focus', aoFocar)
      window.removeEventListener('pontolan-avatar', enviarMeuAvatarParaOnline)
      for (const evento of eventosAtividade) {
        window.removeEventListener(evento, aoAtividade)
      }
      for (const cancelar of cancelamentos) {
        try {
          cancelar()
        } catch {
          // ignore
        }
      }
    }
  })

  const totalNaoLidas = $derived(
    (conversas || []).reduce((acc, c) => acc + (c?.nao_lidas || 0), 0)
  )

  async function atualizarBadgeBarraTarefas(qtd) {
    try {
      const win = getCurrentWindow()
      await win.setTitle(qtd > 0 ? `(${qtd}) PontoLAN` : 'PontoLAN')
      if (qtd <= 0) {
        await win.setOverlayIcon(null)
        return
      }
      const size = 32
      const canvas = document.createElement('canvas')
      canvas.width = size
      canvas.height = size
      const ctx = canvas.getContext('2d')
      if (!ctx) return
      // Vibrant red circle with a white border (WhatsApp style on Windows)
      ctx.beginPath()
      ctx.arc(size / 2, size / 2, size / 2 - 1, 0, Math.PI * 2)
      ctx.fillStyle = '#dc2626'
      ctx.fill()
      ctx.lineWidth = 2.5
      ctx.strokeStyle = '#ffffff'
      ctx.stroke()
      const label = qtd > 9 ? '9+' : String(qtd)
      ctx.fillStyle = '#ffffff'
      ctx.font = `bold ${label.length > 1 ? 15 : 19}px Segoe UI, Arial, sans-serif`
      ctx.textAlign = 'center'
      ctx.textBaseline = 'middle'
      ctx.fillText(label, size / 2, size / 2 + 1)
      const imgData = ctx.getImageData(0, 0, size, size)
      const icon = await TauriImage.new(new Uint8Array(imgData.data), size, size)
      await win.setOverlayIcon(icon)
    } catch {
      // outside Windows/Tauri, keeps only the title if available
    }
  }

  $effect(() => {
    atualizarBadgeBarraTarefas(totalNaoLidas)
  })

  const contatoAtual = $derived(
    conversas.find((c) => c.nome === atual) || contatos.find((c) => c.nome === atual) || null
  )

  const contatoChamada = $derived(chamadaRecebida?.nome || atual)
</script>

<svelte:window onkeydown={onTeclaGlobal} />

<div class="app">
  <NavRail
    aba={abaAtiva}
    {somAtivo}
    {temaEscuro}
    onTema={alternarTema}
    naoLidas={totalNaoLidas}
    perdidas={status?.chamadas_perdidas || 0}
    onAba={() => fecharTodasAbas()}
    onChamadas={() => abrirAba('chamadas')}
    onAgenda={() => abrirAba('agenda')}
    onSom={() => {
      somAtivo = !somAtivo
      localStorage.setItem('pontolan_som', somAtivo ? '1' : '0')
      toast(somAtivo ? t('Som ativado') : t('Som silenciado'))
    }}
    onAjustes={() => abrirAba('ajustes')}
  />
  <Sidebar
    {status}
    {conversas}
    {descobertos}
    {atual}
    {avatares}
    onabrir={abrirConversa}
    onnova={novaConversa}
    onagenda={() => abrirAba('agenda')}
    onconfig={() => abrirAba('ajustes')}
    onadicionar={adicionarDescoberto}
    onstatus={mudarPresenca}
    ondescobrir={() => abrirModal('descobrir')}
    onsalas={() => abrirModal('salas')}
    onbroadcast={() => abrirModal('broadcast')}
    onnotas={() => abrirModal('notas')}
    ongrupo={() => {
      fecharTodasAbas()
      groupCallModal?.abrirSeletor()
    }}
    onbusca={abrirBusca}
    onlimpar={limparConversaAtual}
    onapagar={apagarConversa}
  />

  <div style="display:flex;flex-direction:column;flex:1;min-width:0;min-height:0">
    <div
      class="chat-call-shell"
      class:em-chamada={emChamada}
      style={abaAtiva !== 'chats' ? 'display:none' : ''}
    >
      <CallModal
        bind:this={callModal}
        contato={contatoChamada}
        {chamadaAtiva}
        {chamadaRecebida}
        comVideo={chamadaComVideo}
        chatAberto={chatNaChamada}
        onAlternarChat={() => (chatNaChamada = !chatNaChamada)}
        onEncerrar={() => {
          chatNaChamada = false
          fecharChamada()
        }}
        onAtendida={() => {
          fecharTodasAbas()
          aceitarChamada()
        }}
        onErro={(m) => toast(m, 'erro')}
        onAviso={(m) => toast(m, 'info')}
      />

      <GroupCallModal
        bind:this={groupCallModal}
        {contatos}
        meuNome={status?.nome || ''}
        chatAberto={chatNaChamada}
        onAlternarChat={() => (chatNaChamada = !chatNaChamada)}
        onEstado={({ ativa, convite }) => {
          if (ativa && !chamadaGrupoAtiva) {
            fecharTodasAbas()
          }
          if (!ativa && chamadaGrupoAtiva) {
            chatNaChamada = false
          }
          chamadaGrupoAtiva = ativa
          chamadaGrupoConvite = convite
        }}
        onAviso={(msg) => toast(msg)}
        onErro={(msg) => toast(msg, 'erro')}
      />

      {#if !emChamada || chatNaChamada}
        <div class:call-chat-drawer={emChamada} style={!emChamada ? 'display:flex;flex-direction:column;flex:1;min-width:0;min-height:0' : ''}>
          <Chat
            nome={atual}
            contato={contatoAtual}
            avatarRemoto={atual ? avatares[atual] || '' : ''}
            {mensagens}
            {digitando}
            ofertas={ofertas.filter((o) => o.contato === atual)}
            {progressos}
            onenviar={enviar}
            ondigitar={avisarDigitando}
            onaceitar={aceitarArquivo}
            onrecusar={recusarArquivo}
            onarquivo={enviarArquivo}
            onconectar={conectarContato}
            onvoz={() => abrirChamada(false)}
            onvideo={() => abrirChamada(true)}
            onremoto={() => remoteModal?.solicitar(atual)}
            onnotas={() => abrirModal('notas')}
            onencaminhar={(m) => (encaminhando = m)}
            onlimpar={limparConversaAtual}
          />
        </div>
      {/if}
    </div>

    {#if abaAtiva !== 'chats'}
      <div class="embedded-stage">
        <Chamadas
          bind:this={chamadasModal}
          aberto={chamadasAberto}
          {chamadas}
          onfechar={() => (chamadasAberto = false)}
          onabrir={(nome) => {
            chamadasAberto = false
            abrirConversa(nome)
          }}
          onligar={(nome, video) => {
            chamadasAberto = false
            abrirConversa(nome).then(() => abrirChamada(video))
          }}
        />

        <Busca
          bind:this={buscaModal}
          aberto={buscaAberto}
          {contatos}
          onfechar={() => (buscaAberto = false)}
          onabrir={(nome) => abrirConversa(nome)}
        />

        <Agenda
          aberto={agendaAberta}
          {contatos}
          onfechar={() => (agendaAberta = false)}
          onatualizar={carregarBase}
          ondescobrir={() => abrirModal('descobrir')}
          onnova={novaConversa}
          {toast}
        />

        <Settings
          aberto={configAberta}
          {status}
          {temaEscuro}
          onTema={alternarTema}
          ontermos={() => (termosLeituraAberto = true)}
          onfechar={() => {
            localStorage.setItem('pontolan_nome_definido', '1')
            configAberta = false
          }}
          onatualizar={() => {
            localStorage.setItem('pontolan_nome_definido', '1')
            carregarBase()
          }}
          {toast}
        />

      </div>
    {/if}

    <BroadcastModal
      aberto={broadcastAberto}
      {contatos}
      onfechar={() => (broadcastAberto = false)}
      onenviado={carregarBase}
      {toast}
    />

    <NotasModal
      aberto={notasAberto}
      {lembretes}
      onfechar={() => (notasAberto = false)}
      onAdicionarLembrete={adicionarLembrete}
      onRemoverLembrete={removerLembrete}
      {toast}
    />

    <GruposModal
      aberto={salasAberto}
      {contatos}
      meuNome={status?.nome || ''}
      {mensagensGrupo}
      onfechar={() => (salasAberto = false)}
      onEnviarGrupo={registrarMsgGrupo}
      {toast}
    />

    <DescobrirModal
      aberto={descobrirAberto}
      {descobertos}
      onfechar={() => (descobrirAberto = false)}
      onadicionar={adicionarDescoberto}
      onnova={novaConversa}
      onatualizar={carregarBase}
      {toast}
    />
  </div>

  <RemoteModal
    bind:this={remoteModal}
    contato={atual}
    {ofertas}
    {progressos}
    onAceitarArquivo={aceitarArquivo}
    onRecusarArquivo={recusarArquivo}
    onAviso={(msg) => toast(msg)}
    onErro={(msg) => toast(msg, 'erro')}
  />
</div>

<OnboardingModal
  aberto={onboardingAberto}
  nomeInicial={status?.nome || ''}
  onConcluir={() => {
    onboardingAberto = false
    carregarBase()
  }}
  {toast}
/>

<TermosModal
  aberto={!termosAceitosOk || termosLeituraAberto}
  modo={termosAceitosOk ? 'leitura' : 'obrigatorio'}
  onaceito={aceitarTermos}
  onfechar={() => (termosLeituraAberto = false)}
/>

{#if encaminhando}
  <div style="position:fixed;inset:0;background:rgba(15,23,42,0.55);display:grid;place-items:center;z-index:1250">
    <div style="background:#ffffff;border:1px solid #e2e8f0;border-radius:14px;padding:20px;width:360px;max-width:92vw;color:#0f172a">
      <h3 style="margin:0 0 8px;font-size:16px">{t('↪ Encaminhar mensagem')}</h3>
      <p style="margin:0 0 12px;font-size:12px;color:#64748b">
        "{(encaminhando.texto || encaminhando.arquivo?.nome || '').slice(0, 70)}"
      </p>
      <div style="display:flex;flex-direction:column;gap:6px;max-height:200px;overflow-y:auto;margin-bottom:12px">
        {#each contatos as c (c.nome)}
          <button
            type="button"
            onclick={() => encaminharPara(c.nome)}
            style="text-align:left;padding:8px 10px;border-radius:8px;border:1px solid #e2e8f0;background:#f8fafc;cursor:pointer;color:#0f172a;font-weight:600"
          >
            {c.nome} <small style="color:{c.online ? '#0dbd8b' : '#94a3b8'};font-weight:400">({c.online ? t('online') : t('fila')})</small>
          </button>
        {/each}
      </div>
      <div style="display:flex;justify-content:flex-end">
        <button type="button" class="btn-ghost" onclick={() => (encaminhando = null)}>{t('Cancelar')}</button>
      </div>
    </div>
  </div>
{/if}

{#if updateDisponivel}
  <div style="position:fixed;top:14px;right:16px;z-index:1280;background:#ffffff;border:2px solid var(--accent);border-radius:14px;padding:14px 16px;width:340px;max-width:92vw;box-shadow:0 16px 40px rgba(15,23,42,0.16);color:#0f172a">
    <div style="font-weight:700;font-size:14px;margin-bottom:4px">
      {t('🚀 Nova atualização disponível (v')}{updateDisponivel.version})
    </div>
    <p style="margin:0 0 12px;font-size:12px;color:#64748b">
      {t('Uma versão mais recente do PontoLAN está pronta para instalar.')}
    </p>
    <div style="display:flex;flex-wrap:wrap;gap:6px;justify-content:flex-end">
      <button
        type="button"
        class="btn"
        onclick={instalarUpdateBanner}
        disabled={atualizandoApp}
        style="font-size:12px;padding:6px 12px"
      >
        {atualizandoApp ? t('Atualizando...') : t('Atualizar agora')}
      </button>
      <button
        type="button"
        class="btn-ghost"
        onclick={() => dispensarUpdate(false)}
        style="font-size:12px;padding:6px 10px"
      >
        {t('Dispensar')}
      </button>
      <button
        type="button"
        class="btn-ghost"
        onclick={() => dispensarUpdate(true)}
        style="font-size:12px;padding:6px 10px;color:#64748b"
      >
        {t('Não mostrar mais')}
      </button>
    </div>
  </div>
{/if}

{#if notifMensagem}
  <div style="position:fixed;bottom:18px;right:18px;z-index:1270;background:#ffffff;border:1px solid var(--border);border-left:4px solid var(--accent);border-radius:12px;padding:12px 14px;width:320px;max-width:90vw;box-shadow:0 14px 36px rgba(15,23,42,0.16);display:flex;align-items:flex-start;gap:10px;color:#0f172a">
    <button
      type="button"
      onclick={() => {
        const alvo = notifMensagem.contato
        notifMensagem = null
        abrirConversa(alvo)
      }}
      style="flex:1;text-align:left;border:none;background:transparent;cursor:pointer;padding:0;color:inherit"
    >
      <div style="font-weight:700;font-size:13px;color:var(--accent);margin-bottom:2px">
        💬 {notifMensagem.contato}
      </div>
      <div style="font-size:13px;color:#334155;overflow:hidden;text-overflow:ellipsis;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical">
        {notifMensagem.texto}
      </div>
      <div style="font-size:11px;color:#94a3b8;margin-top:4px">{t('Clique para abrir a conversa')}</div>
    </button>
    <button
      type="button"
      onclick={() => (notifMensagem = null)}
      title="{t('Fechar notificação')}"
      style="border:none;background:transparent;cursor:pointer;color:#94a3b8;font-size:14px;padding:2px 4px"
    >
      ✕
    </button>
  </div>
{/if}

{#if pedidoConexao}
  <div style="position:fixed;inset:0;background:rgba(15,23,42,0.65);display:grid;place-items:center;z-index:1310">
    <div style="background:var(--panel);border:2px solid var(--accent);border-radius:16px;padding:24px;width:430px;max-width:92vw;color:var(--text);box-shadow:0 20px 50px rgba(15,23,42,0.28)">
      <div style="color:var(--accent);font-weight:800;font-size:16px;margin-bottom:8px">
        {t('🔒 Solicitação de conexão por IP')}
      </div>
      <p style="font-size:14px;margin:0 0 10px">
        {t('O computador')} <strong>{pedidoConexao.nome}</strong> ({pedidoConexao.host}{t(') está procurando este PC e pediu para adicionar você nas conversas.')}
      </p>
      {#if pedidoConexao.fingerprint}
        <div style="font-family:ui-monospace,monospace;font-size:11px;color:var(--muted);margin-bottom:16px;padding:8px 10px;border-radius:8px;background:var(--bg-soft);border:1px solid var(--border)">
          {t('Fingerprint:')} {pedidoConexao.fingerprint}
        </div>
      {/if}
      <div style="display:flex;justify-content:flex-end;gap:10px">
        <button
          type="button"
          class="btn-ghost"
          onclick={() => responderPedidoConexao(false)}
        >
          {t('Recusar')}
        </button>
        <button
          type="button"
          class="btn primario"
          onclick={() => responderPedidoConexao(true)}
        >
          {t('✅ Aceitar e aparecer')}
        </button>
      </div>
    </div>
  </div>
{/if}

{#if alertaUrgente}
  <div style="position:fixed;inset:0;background:rgba(15,23,42,0.65);display:grid;place-items:center;z-index:1300">
    <div style="background:#ffffff;border:3px solid #dc2626;border-radius:16px;padding:24px;width:420px;max-width:92vw;color:#0f172a;box-shadow:0 20px 50px rgba(220,38,38,0.25)">
      <div style="color:#dc2626;font-weight:800;font-size:16px;margin-bottom:8px">
        {t('🚨 ALERTA URGENTE —')} {alertaUrgente.contato}
      </div>
      <p style="font-size:15px;margin:0 0 18px;white-space:pre-wrap">{alertaUrgente.texto}</p>
      <div style="display:flex;justify-content:flex-end">
        <button
          onclick={confirmarUrgente}
          style="background:var(--accent);color:#ffffff;border:none;border-radius:8px;padding:10px 18px;font-weight:700;cursor:pointer"
        >
          {t('✅ Ciente')}
        </button>
      </div>
    </div>
  </div>
{/if}

<div class="toasts" aria-live="polite">
  {#each toasts as t (t.id)}
    <div class="toast {t.tipo}">{t.texto}</div>
  {/each}
</div>
