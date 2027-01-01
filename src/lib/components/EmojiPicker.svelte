<script>
  import { t } from '../i18n.svelte.js'
  import { EMOJIS_RAPIDOS, CATEGORIAS_EMOJI, buscarEmojis, emojisDaCategoria } from '../emojis.js'

  let { onselecionar = () => {}, onfechar = () => {} } = $props()

  let termo = $state('')
  let categoria = $state('todos')
  let campo = $state(null)

  const resultados = $derived(termo.trim() ? buscarEmojis(termo, categoria) : emojisDaCategoria(categoria))
  const totalRapidos = $derived(EMOJIS_RAPIDOS)

  $effect(() => {
    campo?.focus()
  })

  function escolher(emoji) {
    onselecionar(emoji)
  }

  function teclaBusca(e) {
    if (e.key === 'Escape') {
      e.preventDefault()
      onfechar()
    }
  }
</script>

<div class="emoji-painel" role="dialog" aria-label="{t('Seletor de emojis')}">
  <div class="emoji-topo">
    <input
      bind:this={campo}
      bind:value={termo}
      onkeydown={teclaBusca}
      class="emoji-busca"
      placeholder="{t('Buscar emoji (ex.: feliz, coração, comida)…')}"
      aria-label="{t('Buscar emoji')}"
      autocomplete="off"
      spellcheck="false"
    />
    <button type="button" class="emoji-fechar" onclick={onfechar} aria-label="{t('Fechar seletor de emojis')}" title="{t('Fechar')}">✕</button>
  </div>

  <div class="emoji-cats" role="tablist" aria-label="{t('Categorias de emojis')}">
    {#each CATEGORIAS_EMOJI as cat (cat.id)}
      <button
        type="button"
        class="emoji-cat"
        class:ativo={categoria === cat.id && !termo.trim()}
        role="tab"
        aria-selected={categoria === cat.id && !termo.trim()}
        onclick={() => {
          categoria = cat.id
          termo = ''
        }}
        title={cat.nome}
      >
        <span aria-hidden="true">{cat.icone}</span>
        <span>{cat.nome}</span>
      </button>
    {/each}
  </div>

  {#if !termo.trim() && categoria === 'todos'}
    <div class="emoji-rapidos">
      <span class="emoji-rotulo">{t('Usados com frequência')}</span>
      <div class="emoji-fileira">
        {#each totalRapidos as em (em)}
          <button type="button" class="emoji-btn" onclick={() => escolher(em)} title={em}>{em}</button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="emoji-grid" role="listbox" aria-label="{t('Emojis disponíveis')}">
    {#each resultados as item (item.categoria + item.e)}
      <button
        type="button"
        class="emoji-btn"
        role="option"
        aria-selected="false"
        aria-label={item.nome}
        title={`${item.nome} — ${item.e}`}
        onclick={() => escolher(item.e)}
      >
        {item.e}
      </button>
    {:else}
      <p class="emoji-vazio">{t('Nenhum emoji encontrado para “')}{termo.trim()}”.</p>
    {/each}
  </div>

  <div class="emoji-rodape">
    <span>{resultados.length} {t('de')} {buscarEmojis('', 'todos').length} {t('emojis · catálogo local (funciona offline)')}</span>
  </div>
</div>

<style>
  .emoji-painel {
    background: var(--panel, #f8fafc);
    border-top: 1px solid var(--border, #e2e8f0);
    padding: 10px 14px 8px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .emoji-topo {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .emoji-busca {
    flex: 1;
    padding: 7px 10px;
    border: 1px solid var(--border, #e2e8f0);
    border-radius: 8px;
    background: var(--bg, #ffffff);
    color: var(--text, #0f172a);
    font-size: 13px;
  }
  .emoji-fechar {
    border: 1px solid var(--border, #e2e8f0);
    background: var(--bg, #ffffff);
    color: var(--muted, #64748b);
    border-radius: 8px;
    padding: 5px 9px;
    cursor: pointer;
    font-size: 12px;
  }
  .emoji-fechar:hover {
    color: var(--text, #0f172a);
    border-color: var(--accent, #2563eb);
  }
  .emoji-cats {
    display: flex;
    gap: 6px;
    overflow-x: auto;
    padding-bottom: 2px;
  }
  .emoji-cat {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
    padding: 4px 9px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted, #64748b);
    background: var(--bg-soft, #f1f5f9);
    border: 1px solid var(--border, #e2e8f0);
    cursor: pointer;
  }
  .emoji-cat:hover {
    color: var(--text, #0f172a);
    border-color: var(--accent, #2563eb);
  }
  .emoji-cat.ativo {
    background: var(--accent-soft, #dbeafe);
    color: var(--accent, #2563eb);
    border-color: var(--accent, #2563eb);
  }
  .emoji-rapidos {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .emoji-rotulo {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.02em;
    text-transform: uppercase;
    color: var(--muted, #64748b);
  }
  .emoji-fileira {
    display: flex;
    flex-wrap: wrap;
    gap: 2px;
  }
  .emoji-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(34px, 1fr));
    gap: 3px;
    max-height: 190px;
    overflow-y: auto;
    padding-right: 2px;
  }
  .emoji-btn {
    border: none;
    background: transparent;
    font-size: 20px;
    line-height: 1.25;
    padding: 4px 2px;
    border-radius: 7px;
    cursor: pointer;
  }
  .emoji-btn:hover {
    background: var(--accent-soft, #e2e8f0);
  }
  .emoji-btn:focus-visible {
    outline: 2px solid var(--accent, #2563eb);
    outline-offset: 1px;
  }
  .emoji-vazio {
    grid-column: 1 / -1;
    margin: 6px 0;
    font-size: 12px;
    color: var(--muted, #64748b);
    text-align: center;
  }
  .emoji-rodape {
    font-size: 10.5px;
    color: var(--muted-2, #94a3b8);
    text-align: right;
  }
</style>
