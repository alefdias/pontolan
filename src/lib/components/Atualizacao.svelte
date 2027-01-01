<script>
  import { t } from '../i18n.svelte.js'
  // Automatic update via GitHub Releases (`latest.json`).
  // Only works with the installed app and an internet connection; in development
  // `check()` fails and is silently ignored.
  import { check } from '@tauri-apps/plugin-updater'
  import { relaunch } from '@tauri-apps/plugin-process'

  let nova = $state(null)
  let baixando = $state(false)
  let progresso = $state(0)
  let erro = $state('')
  let dispensada = $state(false)

  async function verificar() {
    try {
      const achada = await check()
      if (achada?.available) nova = achada
    } catch {
      // offline, portable app, or endpoint without a release yet: stay quiet
    }
  }

  ;(async () => {
    // lets the app open first; then checks for updates hourly
    setTimeout(verificar, 8000)
    setInterval(verificar, 60 * 60 * 1000)
  })()

  async function instalar() {
    if (!nova || baixando) return
    baixando = true
    erro = ''
    progresso = 0
    try {
      let total = 0
      let baixado = 0
      await nova.downloadAndInstall((evento) => {
        if (evento.event === 'Started') {
          total = evento.data?.contentLength || 0
        } else if (evento.event === 'Progress') {
          baixado += evento.data?.chunkLength || 0
          progresso = total ? Math.min(99, Math.round((baixado / total) * 100)) : 50
        } else if (evento.event === 'Finished') {
          progresso = 100
        }
      })
      await relaunch()
    } catch (e) {
      erro = String(e?.message || e)
      baixando = false
    }
  }
</script>

{#if nova && !dispensada}
  <div class="banner" role="status">
    <div class="texto">
      <strong>{t('Nova versão')} {nova.version} {t('disponível')}</strong>
      <span>
        {#if baixando}
          {t('baixando…')} {progresso}{t('% — o PontoLAN reabre sozinho ao terminar')}
        {:else if erro}
          {erro}
        {:else}
          {t('atualize para receber as correções mais recentes')}
        {/if}
      </span>
    </div>
    <button class="btn primario" onclick={instalar} disabled={baixando}>
      {baixando ? t('Atualizando…') : t('Atualizar agora')}
    </button>
    <button class="btn" onclick={() => (dispensada = true)} disabled={baixando}>{t('Depois')}</button>
  </div>
{/if}

<style>
  .banner {
    position: fixed;
    left: 64px;
    right: 12px;
    bottom: 12px;
    z-index: 900;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--radius);
    border: 1px solid var(--accent);
    background: var(--panel);
    box-shadow: var(--shadow);
  }
  .texto {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
  }
  .texto strong {
    font-size: 12px;
  }
  .texto span {
    font-size: 11px;
    color: var(--muted);
  }
</style>
