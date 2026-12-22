let ctx = null
let saida = null
let timerChamada = null

function obterCtx() {
  const AudioCtx = window.AudioContext || window.webkitAudioContext
  if (!AudioCtx) return null
  if (!ctx) {
    ctx = new AudioCtx()
    // Compressor + master gain no máximo para deixar o som bem alto sem estourar
    const comp = ctx.createDynamicsCompressor()
    comp.threshold.setValueAtTime(-12, ctx.currentTime)
    comp.knee.setValueAtTime(10, ctx.currentTime)
    comp.ratio.setValueAtTime(8, ctx.currentTime)
    comp.attack.setValueAtTime(0.002, ctx.currentTime)
    comp.release.setValueAtTime(0.15, ctx.currentTime)

    const master = ctx.createGain()
    master.gain.setValueAtTime(1.0, ctx.currentTime)
    comp.connect(master)
    master.connect(ctx.destination)
    saida = comp
  }
  return ctx
}

// Desbloqueia o AudioContext no primeiro clique/tecla do usuário (necessário no WebView2).
if (typeof window !== 'undefined') {
  const desbloquear = () => {
    try {
      const c = obterCtx()
      if (c && c.state === 'suspended') {
        c.resume().catch(() => {})
      }
    } catch {}
  }
  window.addEventListener('pointerdown', desbloquear, { passive: true })
  window.addEventListener('keydown', desbloquear, { passive: true })
}

function tocarNota(c, destino, freq, inicio, duracao, ganho = 0.95, tipo = 'triangle') {
  const o = c.createOscillator()
  const g = c.createGain()
  o.type = tipo
  o.frequency.setValueAtTime(freq, inicio)
  g.gain.setValueAtTime(ganho, inicio)
  g.gain.exponentialRampToValueAtTime(0.001, inicio + duracao)
  o.connect(g)
  g.connect(destino)
  o.start(inicio)
  o.stop(inicio + duracao)
}

function dispararSom(c, tipo) {
  const agora = c.currentTime
  const dest = saida || c.destination

  if (tipo === 'urgente') {
    [0, 0.2, 0.4].forEach((offset) => {
      tocarNota(c, dest, 1180, agora + offset, 0.18, 1.0, 'square')
      tocarNota(c, dest, 1480, agora + offset, 0.18, 0.7, 'triangle')
    })
    return
  }

  if (tipo === 'aviso') {
    [880, 1175, 1480].forEach((freq, idx) => {
      const offset = idx * 0.13
      tocarNota(c, dest, freq, agora + offset, 0.24, 0.95, 'triangle')
      tocarNota(c, dest, freq * 1.5, agora + offset, 0.24, 0.45, 'square')
    })
    return
  }

  if (tipo === 'chamada') {
    [0, 0.3].forEach((offset) => {
      tocarNota(c, dest, 932, agora + offset, 0.26, 1.0, 'square')
      tocarNota(c, dest, 1244, agora + offset, 0.26, 0.9, 'triangle')
    })
    return
  }

  if (tipo === 'enviar') {
    const osc = c.createOscillator()
    const gain = c.createGain()
    osc.type = 'triangle'
    osc.frequency.setValueAtTime(560, agora)
    osc.frequency.exponentialRampToValueAtTime(840, agora + 0.09)
    gain.gain.setValueAtTime(0.32, agora)
    gain.gain.exponentialRampToValueAtTime(0.001, agora + 0.12)
    osc.connect(gain)
    gain.connect(dest)
    osc.start(agora)
    osc.stop(agora + 0.12)
  } else {
    // Recebimento de mensagem: toque duplo forte e bem audível
    tocarNota(c, dest, 988, agora, 0.18, 0.95, 'triangle')
    tocarNota(c, dest, 1480, agora, 0.18, 0.45, 'square')
    tocarNota(c, dest, 1318, agora + 0.11, 0.24, 0.95, 'triangle')
    tocarNota(c, dest, 1975, agora + 0.11, 0.24, 0.45, 'square')
  }
}

export function tocarSom(tipo = 'receber') {
  try {
    const c = obterCtx()
    if (!c) return
    if (c.state === 'suspended') {
      c.resume()
        .then(() => dispararSom(c, tipo))
        .catch(() => {})
      return
    }
    dispararSom(c, tipo)
  } catch {
    // ignora se áudio não estiver disponível
  }
}

export function iniciarToqueChamada() {
  pararToqueChamada()
  tocarSom('chamada')
  timerChamada = setInterval(() => {
    tocarSom('chamada')
  }, 1500)
}

export function pararToqueChamada() {
  if (timerChamada) {
    clearInterval(timerChamada)
    timerChamada = null
  }
}
