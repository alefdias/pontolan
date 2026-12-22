let ctx = null
let timerChamada = null

function obterCtx() {
  const AudioCtx = window.AudioContext || window.webkitAudioContext
  if (!AudioCtx) return null
  if (!ctx) ctx = new AudioCtx()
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

function dispararSom(c, tipo) {
  const agora = c.currentTime
  if (tipo === 'urgente') {
    [0, 0.18, 0.36].forEach((offset) => {
      const o = c.createOscillator()
      const g = c.createGain()
      o.type = 'triangle'
      o.frequency.setValueAtTime(920, agora + offset)
      g.gain.setValueAtTime(0.2, agora + offset)
      g.gain.exponentialRampToValueAtTime(0.001, agora + offset + 0.15)
      o.connect(g)
      g.connect(c.destination)
      o.start(agora + offset)
      o.stop(agora + offset + 0.15)
    })
    return
  }

  if (tipo === 'aviso') {
    [784, 988, 1175].forEach((freq, idx) => {
      const offset = idx * 0.11
      const o = c.createOscillator()
      const g = c.createGain()
      o.type = 'sine'
      o.frequency.setValueAtTime(freq, agora + offset)
      g.gain.setValueAtTime(0.16, agora + offset)
      g.gain.exponentialRampToValueAtTime(0.001, agora + offset + 0.18)
      o.connect(g)
      g.connect(c.destination)
      o.start(agora + offset)
      o.stop(agora + offset + 0.18)
    })
    return
  }

  if (tipo === 'chamada') {
    [0, 0.28].forEach((offset) => {
      [784, 988].forEach((freq, idx) => {
        const o = c.createOscillator()
        const g = c.createGain()
        o.type = idx === 0 ? 'triangle' : 'sine'
        o.frequency.setValueAtTime(freq, agora + offset)
        g.gain.setValueAtTime(0.55, agora + offset)
        g.gain.exponentialRampToValueAtTime(0.001, agora + offset + 0.24)
        o.connect(g)
        g.connect(c.destination)
        o.start(agora + offset)
        o.stop(agora + offset + 0.24)
      })
    })
    return
  }

  const osc = c.createOscillator()
  const gain = c.createGain()
  osc.type = 'sine'

  if (tipo === 'enviar') {
    osc.frequency.setValueAtTime(520, agora)
    osc.frequency.exponentialRampToValueAtTime(760, agora + 0.08)
    gain.gain.setValueAtTime(0.08, agora)
    gain.gain.exponentialRampToValueAtTime(0.001, agora + 0.1)
    osc.connect(gain)
    gain.connect(c.destination)
    osc.start(agora)
    osc.stop(agora + 0.1)
  } else {
    osc.frequency.setValueAtTime(660, agora)
    osc.frequency.setValueAtTime(880, agora + 0.08)
    gain.gain.setValueAtTime(0.14, agora)
    gain.gain.exponentialRampToValueAtTime(0.001, agora + 0.2)
    osc.connect(gain)
    gain.connect(c.destination)
    osc.start(agora)
    osc.stop(agora + 0.2)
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
