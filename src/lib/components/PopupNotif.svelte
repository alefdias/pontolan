<script>
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { getCurrentWindow } from '@tauri-apps/api/window'

  const params = new URLSearchParams(window.location.search)
  let remetente = $state(params.get('de') || 'PontoLAN')
  let texto = $state(params.get('msg') || 'Nova mensagem recebida')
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

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="popup-card" onclick={abrirConversa} title="Clique para abrir a conversa">
  <div class="popup-head">
    <div class="popup-brand">
      <span class="popup-dot"></span>
      <span class="popup-title">{remetente}</span>
    </div>
    <button type="button" class="popup-close" onclick={fechar} aria-label="Fechar">✕</button>
  </div>
  <div class="popup-body">{texto}</div>
  <div class="popup-foot">PontoLAN · clique para responder</div>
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
    background: #0f172a;
    font-family: 'Segoe UI', system-ui, -apple-system, sans-serif;
  }
  .popup-card {
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    background: linear-gradient(135deg, #0f172a 0%, #1e293b 100%);
    color: #f8fafc;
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
    background: #22c55e;
    flex-shrink: 0;
  }
  .popup-title {
    font-weight: 700;
    font-size: 14px;
    color: #ffffff;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .popup-close {
    border: none;
    background: rgba(255, 255, 255, 0.12);
    color: #cbd5e1;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
    line-height: 1;
    flex-shrink: 0;
  }
  .popup-close:hover {
    background: rgba(239, 68, 68, 0.85);
    color: #ffffff;
  }
  .popup-body {
    font-size: 13px;
    color: #e2e8f0;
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
    color: #93c5fd;
  }
</style>

