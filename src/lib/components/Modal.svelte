<script>
  import { t } from '../i18n.svelte.js'
  let {
    titulo = '',
    aberto = false,
    onfechar = () => {},
    largura = '560px',
    children,
    rodape
  } = $props()
</script>

<svelte:window
  onkeydown={(e) => {
    if (aberto && e.key === 'Escape') onfechar()
  }}
/>

{#if aberto}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => {
      if (e.target === e.currentTarget) onfechar()
    }}
  >
    <div
      class="modal"
      style={`max-width:${largura}`}
      role="dialog"
      aria-modal="true"
      aria-label={titulo}
    >
      <header class="modal-head">
        <h3>{titulo}</h3>
        <button class="icon" onclick={onfechar} aria-label="{t('Fechar')}">✕</button>
      </header>
      <div class="modal-body">
        {@render children?.()}
      </div>
      {#if rodape}
        <footer class="modal-foot">{@render rodape()}</footer>
      {/if}
    </div>
  </div>
{/if}
