<script>
  import { t } from '../i18n.svelte.js'
  import Modal from './Modal.svelte'

  let {
    aberto = false,
    lembretes = [],
    onfechar = () => {},
    onAdicionarLembrete = () => {},
    onRemoverLembrete = () => {},
    toast = () => {}
  } = $props()

  let aba = $state('notas') // 'notas' | 'lembretes'
  let novaNota = $state('')
  let notas = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem('pontolan_notas') || '[]')
      } catch {
        return []
      }
    })()
  )

  let textoLembrete = $state('')
  let minutosLembrete = $state(15)

  function salvarNotas(lista) {
    notas = lista
    localStorage.setItem('pontolan_notas', JSON.stringify(lista))
  }

  function adicionarNota(e) {
    e?.preventDefault()
    const t = novaNota.trim()
    if (!t) return
    salvarNotas([{ id: Date.now(), texto: t, data: new Date().toLocaleTimeString().slice(0, 5) }, ...notas])
    novaNota = ''
  }

  function criarLembrete(e) {
    e?.preventDefault()
    const t = textoLembrete.trim()
    const mins = Math.max(1, Number(minutosLembrete) || 1)
    if (!t) return
    onAdicionarLembrete({
      id: Date.now(),
      texto: t,
      disparaEm: Date.now() + mins * 60 * 1000
    })
    textoLembrete = ''
    toast(t('Lembrete agendado para daqui {mins} min', { mins: mins }), 'ok')
  }

  function copiar(t) {
    navigator.clipboard?.writeText(t).then(() => toast(t('Copiado!'), 'ok')).catch(() => {})
  }
</script>

<Modal {aberto} titulo="Salvos & Lembretes" {onfechar}>
  <div class="tabs">
    <button type="button" class="tab" class:ativo={aba === 'notas'} onclick={() => (aba = 'notas')}>
      {t('📝 Notas salvas (')}{notas.length})
    </button>
    <button type="button" class="tab" class:ativo={aba === 'lembretes'} onclick={() => (aba = 'lembretes')}>
      {t('⏰ Lembretes (')}{lembretes.length})
    </button>
  </div>

  {#if aba === 'notas'}
    <form class="row-form" onsubmit={adicionarNota}>
      <input bind:value={novaNota} placeholder="{t('Escreva uma anotação rápida...')}" />
      <button type="submit" class="btn">{t('Salvar')}</button>
    </form>
    <div class="lista-itens">
      {#each notas as n (n.id)}
        <div class="nota-item">
          <div class="nota-txt">
            <span>{n.texto}</span>
            <small>{n.data}</small>
          </div>
          <div style="display:flex;gap:4px">
            <button type="button" class="btn-ghost" onclick={() => copiar(n.texto)}>{t('Copiar')}</button>
            <button
              type="button"
              class="btn-ghost"
              onclick={() => salvarNotas(notas.filter((x) => x.id !== n.id))}>✕</button
            >
          </div>
        </div>
      {:else}
        <p class="muted">{t('Nenhuma anotação salva ainda.')}</p>
      {/each}
    </div>
  {:else}
    <form class="row-form" onsubmit={criarLembrete}>
      <input bind:value={textoLembrete} placeholder="{t('Ex.: Conferir entrega da farmácia')}" />
      <input
        type="number"
        min="1"
        max="1440"
        bind:value={minutosLembrete}
        style="width:74px"
        title="{t('Minutos')}"
      />
      <button type="submit" class="btn">{t('Agendar')}</button>
    </form>
    <div class="presets">
      {#each [5, 15, 30, 60] as m}
        <button type="button" class="preset" onclick={() => (minutosLembrete = m)}>{m} {t('min')}</button>
      {/each}
    </div>
    <div class="lista-itens">
      {#each lembretes as l (l.id)}
        <div class="nota-item">
          <div class="nota-txt">
            <span>⏰ {l.texto}</span>
            <small>{t('às')} {new Date(l.disparaEm).toLocaleTimeString().slice(0, 5)}</small>
          </div>
          <button type="button" class="btn-ghost" onclick={() => onRemoverLembrete(l.id)}>✕</button>
        </div>
      {:else}
        <p class="muted">{t('Nenhum lembrete ativo.')}</p>
      {/each}
    </div>
  {/if}
</Modal>

<style>
  .tabs {
    display: flex;
    gap: 8px;
    margin-bottom: 12px;
  }
  .tab {
    flex: 1;
    padding: 8px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg-soft);
    cursor: pointer;
    font-weight: 600;
    color: var(--text);
  }
  .tab.ativo {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .row-form {
    display: flex;
    gap: 6px;
    margin-bottom: 10px;
  }
  .row-form input {
    flex: 1;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
  }
  .presets {
    display: flex;
    gap: 6px;
    margin-bottom: 10px;
  }
  .preset {
    padding: 4px 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--bg-soft);
    font-size: 12px;
    cursor: pointer;
    color: var(--text);
  }
  .lista-itens {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 260px;
    overflow-y: auto;
  }
  .nota-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--bg-soft);
    border: 1px solid var(--border);
  }
  .nota-txt {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 13px;
  }
  .nota-txt small {
    color: var(--muted);
    font-size: 11px;
  }
</style>
