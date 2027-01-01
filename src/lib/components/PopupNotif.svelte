<script>
  import { t } from '../i18n.svelte.js'
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'

  const params = new URLSearchParams(window.location.search)
  let remetente = $state(params.get('de') || 'PontoLAN')
  let texto = $state(params.get('msg') || t('Nova mensagem recebida'))
  let timer = null

  function agendarFechamento() {
    if (timer) clearTimeout(timer)
    timer = setTimeout(() => {
      fechar()
    }, 8500)
  }

  async function fechar(e) {
    e?.stopPropagation()
    try {
      await invoke('hide_toast_popup')
    } catch {
      try {
        await getCurrentWindow().hide()
      } catch {}
    }
  }

  async function abrirConversa() {
    try {
      await invoke('open_from_popup', { remetente })
    } catch {
      fechar()
    }
  }

  onMount(() => {
    agendarFechamento()
    let unlisten = null
    listen('popup-msg', (e) => {
      if (e.payload?.remetente) remetente = e.payload.remetente
      if (e.payload?.texto) texto = e.payload.texto
      agendarFechamento()
    }).then((fn) => (unlisten = fn))

    return () => {
      if (timer) clearTimeout(timer)
      if (unlisten) unlisten()
    }
  })
</script>

<div
  class="popup-card"
  role="button"
  tabindex="0"
  aria-label={`${remetente}: ${texto}`}
  onclick={abrirConversa}
  onkeydown={(e) => {
    if (e.target !== e.currentTarget) return
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault()
      abrirConversa()
    }
  }}
  title="{t('Clique para abrir a conversa')}"
>
  <div class="popup-head">
    <div class="popup-brand">
      <span class="popup-dot"></span>
      <span class="popup-title">{remetente}</span>
    </div>
    <button type="button" class="popup-close" onclick={fechar} aria-label="{t('Fechar')}">✕</button>
  </div>
  <div class="popup-body">{texto}</div>
  <div class="popup-foot">{t('PontoLAN · clique para responder')}</div>
</div>

<style>
  :global(html),
  :global(body),
  :global(#app) {
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: #ffffff;
    font-family: 'Segoe UI', system-ui, -apple-system, 'PontoLAN Emoji', sans-serif;
  }
  .popup-card {
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    background: #ffffff;
    color: #0f172a;
    border: 2px solid #2563eb;
    border-radius: 10px;
    padding: 10px 14px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    cursor: pointer;
    user-select: none;
  }
  .popup-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .popup-brand {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .popup-dot {
    width: 10px;
    height: 10px;
    border-radius: 999px;
    background: #16a34a;
    flex-shrink: 0;
  }
  .popup-title {
    font-weight: 700;
    font-size: 14px;
    color: #0f172a;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .popup-close {
    border: none;
    background: #f1f5f9;
    color: #475569;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
    line-height: 1;
    flex-shrink: 0;
  }
  .popup-close:hover {
    background: #fee2e2;
    color: #dc2626;
  }
  .popup-body {
    font-size: 13px;
    color: #334155;
    line-height: 1.35;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-word;
  }
  .popup-foot {
    font-size: 10.5px;
    font-weight: 600;
    color: #2563eb;
  }
</style>

