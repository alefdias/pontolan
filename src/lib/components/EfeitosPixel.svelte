<script>
  import { EFEITOS, EFEITOS_POR_ID, CATEGORIAS_EFEITO } from '../pixelfx/catalogo.js'
  import EfeitoPixel from './EfeitoPixel.svelte'

  let { onenviar = () => {}, onfechar = () => {} } = $props()

  let termo = $state('')
  let categoria = $state('todos')
  let selecionado = $state(EFEITOS_POR_ID['ui/confetti'] ? 'ui/confetti' : EFEITOS[0]?.id || '')

  const icones = Object.fromEntries(CATEGORIAS_EFEITO.map((c) => [c.id, c.icone]))
  const nomesCategorias = Object.fromEntries(CATEGORIAS_EFEITO.map((c) => [c.id, c.nome]))

  function normalizar(texto) {
    return String(texto || '')
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase()
      .trim()
  }

  const filtrados = $derived.by(() => {
    const q = normalizar(termo)
    return EFEITOS.filter((e) => {
      if (categoria !== 'todos' && e.categoria !== categoria) return false
      if (!q) return true
      const alvo = normalizar(
        `${e.nome} ${e.id} ${e.categoria} ${nomesCategorias[e.categoria] || ''} ${e.desc} ${(e.tags || []).join(' ')}`,
      )
      return alvo.includes(q)
    })
  })

  const efeitoSel = $derived(EFEITOS_POR_ID[selecionado] || EFEITOS[0])

  function escolherCategoria(id) {
    categoria = id
  }

  function enviarAtual() {
    if (!selecionado) return
    onenviar(selecionado)
  }

  function aoTecla(e) {
    if (e.key === 'Escape') {
      e.preventDefault()
      onfechar()
    } else if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) {
      e.preventDefault()
      enviarAtual()
    }
  }
</script>

<div class="fx-picker" role="dialog" aria-label="Efeitos pixel" onkeydown={aoTecla}>
  <div class="fx-cabecalho">
    <div class="fx-titulo">
      <strong>✨ Efeitos pixel</strong>
      <span class="fx-sub">{EFEITOS.length} efeitos · pixelfx (MIT) · funciona offline</span>
    </div>
    <button type="button" class="fx-fechar" onclick={onfechar} aria-label="Fechar efeitos pixel" title="Fechar">✕</button>
  </div>

  <div class="fx-corpo">
    <div class="fx-preview">
      <div class="fx-preview-info">
        <strong>{efeitoSel?.nome || 'Efeito'}</strong>
        <span>
          {icones[efeitoSel?.categoria] || '✨'} {nomesCategorias[efeitoSel?.categoria] || ''}
          · {efeitoSel?.loop ? 'em loop' : `${Number(efeitoSel?.duracao || 1).toFixed(1)}s`}
        </span>
      </div>
      {#key selecionado}
        <EfeitoPixel id={selecionado} alturaMax={170} />
      {/key}
      {#if efeitoSel?.desc}
        <p class="fx-desc" title={efeitoSel.desc}>{efeitoSel.desc}</p>
      {/if}
      <button type="button" class="fx-enviar" onclick={enviarAtual} title="Enviar efeito (Ctrl+Enter)">
        Enviar para conversa
      </button>
    </div>

    <div class="fx-lista-wrap">
      <div class="fx-busca-linha">
        <input
          bind:value={termo}
          class="fx-busca"
          placeholder="Buscar efeito (ex.: fogo, confete, portal, chuva)…"
          aria-label="Buscar efeito pixel"
          autocomplete="off"
          spellcheck="false"
        />
      </div>
      <div class="fx-cats" role="tablist" aria-label="Categorias de efeitos">
        <button
          type="button"
          class="fx-cat"
          class:ativo={categoria === 'todos'}
          role="tab"
          aria-selected={categoria === 'todos'}
          onclick={() => escolherCategoria('todos')}
        >
          ✨ Todos
        </button>
        {#each CATEGORIAS_EFEITO as cat (cat.id)}
          <button
            type="button"
            class="fx-cat"
            class:ativo={categoria === cat.id}
            role="tab"
            aria-selected={categoria === cat.id}
            onclick={() => escolherCategoria(cat.id)}
            title={cat.nome}
          >
            {cat.icone} {cat.nome}
          </button>
        {/each}
      </div>

      <div class="fx-lista" role="listbox" aria-label="Efeitos disponíveis">
        {#each filtrados as e (e.id)}
          <button
            type="button"
            class="fx-item"
            class:ativo={e.id === selecionado}
            role="option"
            aria-selected={e.id === selecionado}
            onclick={() => (selecionado = e.id)}
            ondblclick={() => onenviar(e.id)}
            title={`${e.nome} — ${e.desc}`}
          >
            <span class="fx-item-icone" aria-hidden="true">{icones[e.categoria] || '✨'}</span>
            <span class="fx-item-nome">{e.nome}</span>
            <span class="fx-item-meta">{e.loop ? 'loop' : `${Number(e.duracao || 1).toFixed(1)}s`}</span>
          </button>
        {:else}
          <p class="fx-vazio">Nenhum efeito encontrado para “{termo.trim()}”.</p>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .fx-picker {
    background: var(--panel, #f8fafc);
    border-top: 1px solid var(--border, #e2e8f0);
    padding: 10px 14px 12px;
    display: flex;
    flex-direction: column;
    gap: 9px;
  }
  .fx-cabecalho {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .fx-titulo {
    display: flex;
    align-items: baseline;
    gap: 8px;
    flex-wrap: wrap;
    font-size: 13px;
    color: var(--text, #0f172a);
  }
  .fx-sub {
    font-size: 11px;
    font-weight: 500;
    color: var(--muted, #64748b);
  }
  .fx-fechar {
    border: 1px solid var(--border, #e2e8f0);
    background: var(--bg, #ffffff);
    color: var(--muted, #64748b);
    border-radius: 8px;
    padding: 4px 9px;
    cursor: pointer;
    font-size: 12px;
  }
  .fx-fechar:hover {
    color: var(--text, #0f172a);
    border-color: var(--accent, #2563eb);
  }
  .fx-corpo {
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr);
    gap: 12px;
    align-items: start;
  }
  .fx-preview {
    display: flex;
    flex-direction: column;
    gap: 7px;
    align-items: stretch;
  }
  .fx-preview-info {
    display: flex;
    flex-direction: column;
    gap: 1px;
    font-size: 12px;
    color: var(--text, #0f172a);
  }
  .fx-preview-info span {
    font-size: 10.5px;
    color: var(--muted, #64748b);
  }
  .fx-desc {
    margin: 0;
    font-size: 10.5px;
    line-height: 1.35;
    color: var(--muted, #64748b);
    display: -webkit-box;
    -webkit-line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .fx-enviar {
    margin-top: auto;
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px solid var(--accent, #2563eb);
    background: var(--accent, #2563eb);
    color: #ffffff;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }
  .fx-enviar:hover {
    filter: brightness(1.08);
  }
  .fx-lista-wrap {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }
  .fx-busca {
    width: 100%;
    padding: 7px 10px;
    border: 1px solid var(--border, #e2e8f0);
    border-radius: 8px;
    background: var(--bg, #ffffff);
    color: var(--text, #0f172a);
    font-size: 12.5px;
  }
  .fx-cats {
    display: flex;
    gap: 5px;
    overflow-x: auto;
    padding-bottom: 2px;
  }
  .fx-cat {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    white-space: nowrap;
    padding: 3px 8px;
    border-radius: 999px;
    font-size: 11px;
    font-weight: 600;
    color: var(--muted, #64748b);
    background: var(--bg-soft, #f1f5f9);
    border: 1px solid var(--border, #e2e8f0);
    cursor: pointer;
  }
  .fx-cat:hover {
    color: var(--text, #0f172a);
    border-color: var(--accent, #2563eb);
  }
  .fx-cat.ativo {
    background: var(--accent-soft, #dbeafe);
    color: var(--accent, #2563eb);
    border-color: var(--accent, #2563eb);
  }
  .fx-lista {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 4px;
    max-height: 205px;
    overflow-y: auto;
    padding-right: 2px;
  }
  .fx-item {
    display: flex;
    align-items: center;
    gap: 6px;
    text-align: left;
    padding: 5px 7px;
    border-radius: 8px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text, #0f172a);
    cursor: pointer;
    min-width: 0;
  }
  .fx-item:hover {
    background: var(--bg-soft, #f1f5f9);
    border-color: var(--border, #e2e8f0);
  }
  .fx-item.ativo {
    background: var(--accent-soft, #dbeafe);
    border-color: var(--accent, #2563eb);
    color: var(--accent, #2563eb);
  }
  .fx-item-icone {
    flex: 0 0 auto;
    font-size: 14px;
  }
  .fx-item-nome {
    flex: 1;
    min-width: 0;
    font-size: 11.5px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .fx-item-meta {
    flex: 0 0 auto;
    font-size: 9.5px;
    color: var(--muted-2, #94a3b8);
  }
  .fx-vazio {
    grid-column: 1 / -1;
    margin: 10px 0;
    text-align: center;
    font-size: 12px;
    color: var(--muted, #64748b);
  }
  @media (max-width: 620px) {
    .fx-corpo {
      grid-template-columns: 1fr;
    }
    .fx-lista {
      max-height: 150px;
    }
  }
</style>
