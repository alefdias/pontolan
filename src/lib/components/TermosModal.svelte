<script>
  import { tick } from 'svelte'
  import { t, obterIdioma } from '../i18n.svelte.js'
  import { VERSAO_TERMOS, limparBom, rolouAteOFim } from '../termos.js'
  import textoPtBruto from '../../../legal/termos-e-privacidade.pt-BR.txt?raw'
  import textoEnBruto from '../../../legal/termos-e-privacidade.en.txt?raw'
  import textoEsBruto from '../../../legal/termos-e-privacidade.es.txt?raw'

  let {
    aberto = false,
    modo = 'obrigatorio',
    onaceito = () => {},
    onfechar = () => {}
  } = $props()

  const TEXTOS = {
    'pt-BR': limparBom(textoPtBruto),
    en: limparBom(textoEnBruto),
    es: limparBom(textoEsBruto)
  }

  const idioma = $derived(obterIdioma())
  const texto = $derived(TEXTOS[idioma] ?? TEXTOS['pt-BR'])
  const obrigatorio = $derived(modo === 'obrigatorio')

  let leuAteFim = $state(false)
  let marcouAceite = $state(false)
  let rolagemEl = $state(null)

  function verificarFim() {
    if (!rolagemEl) return
    if (
      rolouAteOFim({
        scrollTop: rolagemEl.scrollTop,
        scrollHeight: rolagemEl.scrollHeight,
        clientHeight: rolagemEl.clientHeight
      })
    ) {
      leuAteFim = true
    }
  }

  $effect(() => {
    if (!aberto) return
    // Resets the reading when the modal opens or the language/text changes.
    texto
    leuAteFim = false
    marcouAceite = false
    tick().then(() => {
      if (!rolagemEl) return
      rolagemEl.scrollTop = 0
      verificarFim()
      rolagemEl.focus()
    })
  })

  function aceitar() {
    if (!obrigatorio) {
      onfechar()
      return
    }
    if (!leuAteFim || !marcouAceite) return
    onaceito()
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (aberto && !obrigatorio && e.key === 'Escape') onfechar()
  }}
/>

{#if aberto}
  <div
    class="termos-overlay"
    class:obrigatorio
    role="presentation"
    onclick={(e) => {
      if (!obrigatorio && e.target === e.currentTarget) onfechar()
    }}
  >
    <div
      class="termos-modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="termos-titulo"
    >
      <header class="termos-head">
        <div>
          <h2 id="termos-titulo">{t('Termos de Uso e Política de Privacidade')}</h2>
          <p class="termos-sub">
            {t('Versão {versao} • leia até o final para continuar', { versao: VERSAO_TERMOS })}
          </p>
        </div>
        {#if !obrigatorio}
          <button type="button" class="icon" onclick={onfechar} aria-label="{t('Fechar')}">✕</button>
        {/if}
      </header>

      <!-- The scrollable region must be focusable so keyboard users can read it. -->
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div
        class="termos-texto"
        bind:this={rolagemEl}
        onscroll={verificarFim}
        tabindex="0"
        role="region"
        aria-label="{t('Texto dos Termos de Uso e Política de Privacidade')}"
      >
        {texto}
      </div>

      <footer class="termos-foot">
        {#if obrigatorio}
          <p class="termos-status" class:ok={leuAteFim} aria-live="polite">
            {#if leuAteFim}
              {t('✓ Você chegou ao final do documento.')}
            {:else}
              {t('Role o texto até o final para liberar o aceite.')}
            {/if}
          </p>
          <label class="termos-check" class:desabilitado={!leuAteFim}>
            <input
              type="checkbox"
              bind:checked={marcouAceite}
              disabled={!leuAteFim}
            />
            <span>{t('Li e aceito os Termos de Uso e a Política de Privacidade.')}</span>
          </label>
          <div class="termos-acoes">
            <button
              type="button"
              class="btn primario"
              onclick={aceitar}
              disabled={!leuAteFim || !marcouAceite}
            >
              {t('Aceitar e continuar')}
            </button>
          </div>
        {:else}
          <div class="termos-acoes">
            <button type="button" class="btn primario" onclick={onfechar}>{t('Fechar')}</button>
          </div>
        {/if}
      </footer>
    </div>
  </div>
{/if}

<style>
  .termos-overlay {
    position: fixed;
    inset: 0;
    z-index: 1400;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgba(4, 7, 10, 0.72);
    backdrop-filter: blur(4px);
  }
  .termos-modal {
    width: 100%;
    max-width: 760px;
    height: min(88vh, 760px);
    display: flex;
    flex-direction: column;
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    overflow: hidden;
  }
  .termos-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    padding: 16px 20px;
    border-bottom: 1px solid var(--border-soft);
  }
  .termos-head h2 {
    margin: 0 0 4px;
    font-size: 17px;
  }
  .termos-sub {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
  .termos-texto {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 18px 22px;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: 13px;
    line-height: 1.6;
    background: var(--bg-soft);
    color: var(--text);
    outline: none;
    user-select: text;
  }
  .termos-texto:focus-visible {
    box-shadow: inset 0 0 0 2px var(--accent);
  }
  .termos-foot {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 20px 16px;
    border-top: 1px solid var(--border-soft);
    background: var(--panel);
  }
  .termos-status {
    margin: 0;
    font-size: 12px;
    color: var(--warn);
    font-weight: 600;
  }
  .termos-status.ok {
    color: var(--accent);
  }
  .termos-check {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 13px;
    cursor: pointer;
  }
  .termos-check input {
    margin-top: 2px;
  }
  .termos-check.desabilitado {
    opacity: 0.55;
    cursor: not-allowed;
  }
  .termos-acoes {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .termos-acoes .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  @media (max-width: 640px) {
    .termos-overlay {
      padding: 10px;
    }
    .termos-modal {
      height: 94vh;
    }
  }
</style>
