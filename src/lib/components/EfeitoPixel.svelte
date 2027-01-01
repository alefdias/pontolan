<script>
  import { t } from '../i18n.svelte.js'
  import { onMount } from 'svelte'
  import { carregarModulo } from '../pixelfx/catalogo.js'

  let { id, alturaMax = 180 } = $props()

  let canvas = $state(null)
  let tela = $state(null)
  let carregando = $state(true)
  let erro = $state('')
  let terminado = $state(false)
  let pausado = $state(false)
  let emLoop = $state(false)
  let larguraCss = $state(320)

  let destruido = false
  let raf = 0
  let visivel = true
  let coreRef = null
  let modRef = null
  let inst = null
  let frame = null
  let fundo = null
  let saida = null
  let imagem = null
  let ctx = null
  let meta = null
  let origemX = 0
  let origemY = 0
  let ultimo = 0

  function pararLoop() {
    if (raf) {
      cancelAnimationFrame(raf)
      raf = 0
    }
  }

  function desenharQuadro() {
    if (!inst || !frame || !ctx) return
    coreRef.clearFrame(frame)
    inst.draw(frame)
    coreRef.composite(frame, saida, fundo)
    ctx.putImageData(imagem, 0, 0)
  }

  function tick(agora) {
    raf = 0
    if (destruido || !inst || pausado || !visivel || terminado) return
    if (!ultimo) {
      ultimo = agora
      raf = requestAnimationFrame(tick)
      return
    }
    const dt = Math.min(0.05, Math.max(0, (agora - ultimo) / 1000))
    ultimo = agora
    inst.update(dt)
    desenharQuadro()
    if (!meta.loop && inst.done()) {
      terminado = true
      return
    }
    raf = requestAnimationFrame(tick)
  }

  function ativar() {
    if (raf || destruido || !inst || pausado || !visivel || terminado) return
    ultimo = 0
    raf = requestAnimationFrame(tick)
  }

  function repetir() {
    if (!coreRef || !modRef || destruido) return
    inst = coreRef.createFx(modRef, { x: origemX, y: origemY })
    terminado = false
    pausado = false
    desenharQuadro()
    ativar()
  }

  function alternarPausa() {
    pausado = !pausado
    if (pausado) pararLoop()
    else ativar()
  }

  onMount(() => {
    let observador = null
    if (typeof IntersectionObserver !== 'undefined' && tela) {
      observador = new IntersectionObserver(
        (entradas) => {
          const entrada = entradas[0]
          visivel = entrada?.isIntersecting ?? true
          if (visivel) ativar()
          else pararLoop()
        },
        { threshold: 0.05 },
      )
      observador.observe(tela)
    }

    ;(async () => {
      try {
        const [core, mod] = await Promise.all([
          import('../pixelfx/core/index.js'),
          carregarModulo(id),
        ])
        if (destruido || !canvas) return
        coreRef = core
        modRef = mod
        const m = mod.meta || {}
        meta = {
          duration: 1,
          loop: false,
          fps: 30,
          size: [160, 120],
          origin: [80, 120],
          bg: 'dark',
          ...m,
        }
        const [W, H] = meta.size
        const [OX, OY] = meta.origin
        if (!W || !H) throw new Error('tamanho inválido do efeito')
        origemX = OX
        origemY = OY
        emLoop = !!meta.loop

        canvas.width = W
        canvas.height = H
        ctx = canvas.getContext('2d')
        if (!ctx) throw new Error('canvas indisponível')
        frame = core.createFrame(W, H)
        fundo = meta.bg === 'none' ? null : core.backdrop(meta.bg, W, H, OY)
        saida = new Uint8ClampedArray(W * H * 4)
        imagem = new ImageData(saida, W, H)
        larguraCss = Math.max(48, Math.floor(Math.min(W * 3, (Number(alturaMax) * W) / H)))
        inst = core.createFx(mod, { x: OX, y: OY })
        desenharQuadro()
        carregando = false
        ativar()
      } catch (e) {
        if (!destruido) {
          erro = String(e?.message || e)
          carregando = false
        }
      }
    })()

    return () => {
      destruido = true
      pararLoop()
      observador?.disconnect()
      inst = null
      frame = null
      fundo = null
      saida = null
      imagem = null
      ctx = null
    }
  })
</script>

<div class="fx-raiz">
  <div class="fx-tela" bind:this={tela} style={`--fx-largura:${larguraCss}px`}>
    {#if carregando}
      <div class="fx-estado">{t('carregando efeito…')}</div>
    {:else if erro}
      <div class="fx-estado fx-erro">{t('Não foi possível carregar o efeito (')}{erro})</div>
    {/if}
    <div class="fx-canvas-wrap" role="img" aria-label={t('Efeito pixel {id}', { id: id })}>
      <canvas
        bind:this={canvas}
        class="fx-canvas"
        class:oculto={carregando || !!erro}
        aria-hidden="true"
      ></canvas>
    </div>
    {#if !carregando && !erro && terminado}
      <button type="button" class="fx-controle fx-replay" onclick={repetir} title="{t('Repetir efeito')}" aria-label="{t('Repetir efeito')}">
        {t('↻ Repetir')}
      </button>
    {/if}
    {#if !carregando && !erro && emLoop}
      <button
        type="button"
        class="fx-controle fx-pausa"
        onclick={alternarPausa}
        title={pausado ? 'Continuar efeito' : 'Pausar efeito'}
        aria-label={pausado ? 'Continuar efeito' : 'Pausar efeito'}
      >
        {pausado ? '▶' : '⏸'}
      </button>
    {/if}
  </div>
</div>

<style>
  .fx-raiz {
    display: flex;
    justify-content: center;
    width: 100%;
  }
  .fx-tela {
    position: relative;
    width: min(100%, var(--fx-largura, 320px));
    min-height: 72px;
    background: #0d0b14;
    border-radius: 10px;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .fx-canvas-wrap {
    width: 100%;
  }
  .fx-canvas {
    display: block;
    width: 100%;
    height: auto;
    image-rendering: pixelated;
    image-rendering: crisp-edges;
  }
  .fx-canvas.oculto {
    display: none;
  }
  .fx-estado {
    padding: 18px 12px;
    font-size: 12px;
    color: #c7c1dc;
    text-align: center;
  }
  .fx-erro {
    color: #fca5a5;
  }
  .fx-controle {
    position: absolute;
    border: 1px solid rgba(255, 255, 255, 0.18);
    background: rgba(13, 11, 20, 0.72);
    color: #f1f5f9;
    border-radius: 999px;
    cursor: pointer;
    font-size: 11px;
    font-weight: 600;
    line-height: 1;
    padding: 5px 8px;
    backdrop-filter: blur(4px);
  }
  .fx-controle:hover {
    background: rgba(37, 99, 235, 0.85);
  }
  .fx-replay {
    left: 50%;
    bottom: 8px;
    transform: translateX(-50%);
  }
  .fx-pausa {
    top: 6px;
    right: 6px;
    width: 26px;
    height: 26px;
    padding: 0;
  }
</style>
