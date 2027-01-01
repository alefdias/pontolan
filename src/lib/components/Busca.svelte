<script>
  import { t, obterIdioma } from '../i18n.svelte.js'
  import Modal from './Modal.svelte'
  import { api } from '../api.js'
  import { dia, hora } from '../format.js'
  import { rotuloEfeitoLocal } from '../locales/efeitos.js'

  let { aberto = false, contatos = [], onfechar = () => {}, onabrir = () => {} } = $props()

  let termo = $state('')
  let contatoFiltro = $state('')
  let resultados = $state([])
  let buscando = $state(false)
  let erro = $state('')
  let campo = $state(null)
  let ultimo = 0

  // Searches the whole database (all conversations), with a short delay to avoid
  // firing a SELECT on every keystroke. Results can be narrowed to one contact.
  async function buscar(texto) {
    const q = texto.trim()
    if (q.length < 2) {
      resultados = []
      erro = ''
      return
    }
    const marca = ++ultimo
    buscando = true
    try {
      const lista = await api.buscarMensagens(q, 100, contatoFiltro || null)
      if (marca === ultimo) {
        resultados = lista
        erro = ''
      }
    } catch (e) {
      if (marca === ultimo) {
        erro = String(e)
        resultados = []
      }
    } finally {
      if (marca === ultimo) buscando = false
    }
  }

  let timer = null
  function aoDigitar(e) {
    termo = e.target.value
    clearTimeout(timer)
    timer = setTimeout(() => buscar(termo), 250)
  }

  function aoFiltrarContato(e) {
    contatoFiltro = e.target.value
    clearTimeout(timer)
    buscar(termo)
  }

  function abrir(resultado) {
    onabrir(resultado.contato)
    onfechar()
  }

  function trecho(m) {
    if (m.tipo === 'arquivo') {
      return m.arquivo?.nome || m.texto || t('arquivo')
    }
    const fx = (m.texto || '').match(/^\[fx:([^\]]+)\]$/)
    if (fx) return rotuloEfeitoLocal(fx[1], obterIdioma())
    return m.texto || ''
  }

  export function focar() {
    setTimeout(() => campo?.focus(), 60)
  }
</script>

<Modal titulo="Buscar no histórico" {aberto} {onfechar} largura="640px">
  <div class="filtros">
    <input
      bind:this={campo}
      value={termo}
      oninput={aoDigitar}
      placeholder="{t('texto ou nome de arquivo…')}"
      aria-label="{t('Buscar no histórico de mensagens')}"
      autocomplete="off"
      spellcheck="false"
      class="campo"
    />
    <select
      value={contatoFiltro}
      onchange={aoFiltrarContato}
      aria-label="{t('Filtrar por conversa')}"
      class="campo contato-filtro"
    >
      <option value="">{t('Todas as conversas')}</option>
      {#each contatos as c (c.nome)}
        <option value={c.nome}>{c.nome}</option>
      {/each}
    </select>
  </div>

  <p class="dica">
    {t('Procura em todas as conversas, não só na que está aberta. Mínimo de 2 letras.')}
  </p>

  {#if erro}
    <p class="erro">{erro}</p>
  {:else if buscando}
    <p class="dica">{t('buscando…')}</p>
  {:else if termo.trim().length >= 2}
    <ul class="lista">
      {#each resultados as m (m.id)}
        <li>
          <button class="item" onclick={() => abrir(m)}>
            <span class="contato">{m.contato}</span>
            <span class="trecho">{trecho(m)}</span>
            <span class="quando">{dia(m.ts)} {hora(m.ts)}</span>
          </button>
        </li>
      {:else}
        <li class="vazio">{t('nada encontrado para “')}{termo.trim()}”</li>
      {/each}
    </ul>
  {/if}
</Modal>

<style>
  .filtros {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .campo {
    width: 100%;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--bg);
    color: var(--text);
    font-size: 14px;
  }
  .filtros .campo {
    flex: 1 1 220px;
    width: auto;
    min-width: 0;
  }
  .dica {
    margin: 8px 0 0;
    font-size: 11px;
    color: var(--muted);
  }
  .erro {
    margin: 10px 0 0;
    font-size: 12px;
    color: var(--danger);
  }
  .lista {
    list-style: none;
    margin: 12px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 50vh;
    overflow: auto;
  }
  .item {
    width: 100%;
    display: grid;
    grid-template-columns: 110px 1fr auto;
    gap: 10px;
    align-items: center;
    text-align: left;
    padding: 8px 10px;
    border: 1px solid var(--border-soft);
    border-radius: var(--radius-sm);
    background: var(--panel);
  }
  .item:hover {
    border-color: var(--accent);
  }
  .contato {
    font-weight: 700;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .trecho {
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .quando {
    font-size: 11px;
    color: var(--muted-2);
    white-space: nowrap;
  }
  .vazio {
    padding: 16px;
    text-align: center;
    color: var(--muted);
    font-size: 12px;
  }
</style>
