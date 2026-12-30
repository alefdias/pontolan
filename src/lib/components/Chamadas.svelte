<script>
  import { t } from '../i18n.svelte.js'
  import Modal from './Modal.svelte'
  import { dia, hora } from '../format.js'

  let {
    aberto = false,
    chamadas = [],
    onfechar = () => {},
    onligar = () => {},
    onabrir = () => {}
  } = $props()

  let somentePerdidas = $state(false)

  const visiveis = $derived(
    somentePerdidas ? chamadas.filter((c) => c.status === 'perdida') : chamadas
  )

  function icone(c) {
    return c.video ? '📹' : '📞'
  }

  function direcao(c) {
    return c.direcao === 'enviada' ? t('saída') : t('entrada')
  }

  function rotulo(c) {
    switch (c.status) {
      case 'atendida':
        return c.duracao > 0 ? duracao(c.duracao) : t('atendida')
      case 'perdida':
        return t('não atendida')
      case 'recusada':
        return t('recusada')
      default:
        return t('não completou')
    }
  }

  function duracao(segundos) {
    const s = Math.max(0, Number(segundos) || 0)
    const m = Math.floor(s / 60)
    const r = s % 60
    return m ? `${m} min ${String(r).padStart(2, '0')} s` : `${r} s`
  }
</script>

<Modal titulo="Histórico de chamadas" {aberto} {onfechar} largura="620px">
  <div class="filtro">
    <label>
      <input type="checkbox" bind:checked={somentePerdidas} />
      {t('só as não atendidas')}
    </label>
    <span class="total">{visiveis.length} {t('chamada(s)')}</span>
  </div>

  <ul class="lista">
    {#each visiveis as c (c.id)}
      <li class="item" class:perdida={c.status === 'perdida'}>
        <span class="icone" aria-hidden="true">{icone(c)}</span>
        <div class="info">
          <strong>{c.contato}</strong>
          <span class="meta">
            {direcao(c)} · {rotulo(c)} · {dia(c.inicio)} {hora(c.inicio)}
          </span>
        </div>
        <button class="btn" onclick={() => onligar(c.contato, false)} title="{t('Ligar de volta')}">
          {t('Ligar')}
        </button>
        <button class="btn" onclick={() => onabrir(c.contato)}>{t('Abrir')}</button>
      </li>
    {:else}
      <li class="vazio">
        {somentePerdidas
          ? t('nenhuma chamada não atendida')
          : t('nenhuma chamada registrada ainda')}
      </li>
    {/each}
  </ul>
</Modal>

<style>
  .filtro {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 10px;
    font-size: 12px;
    color: var(--muted);
  }
  .filtro label {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
  }
  .lista {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 52vh;
    overflow: auto;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border: 1px solid var(--border-soft);
    border-radius: var(--radius-sm);
    background: var(--panel);
  }
  .item.perdida {
    border-color: rgba(220, 38, 38, 0.35);
    background: rgba(220, 38, 38, 0.05);
  }
  .icone {
    font-size: 16px;
  }
  .info {
    display: flex;
    flex-direction: column;
    min-width: 0;
    flex: 1;
  }
  .info strong {
    font-size: 13px;
  }
  .meta {
    font-size: 11px;
    color: var(--muted);
  }
  .item.perdida .meta {
    color: var(--danger);
    font-weight: 600;
  }
  .vazio {
    padding: 18px;
    text-align: center;
    color: var(--muted);
    font-size: 12px;
  }
</style>
