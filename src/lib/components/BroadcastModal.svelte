<script>
  import { t } from '../i18n.svelte.js'
  import Modal from './Modal.svelte'
  import { api } from '../api.js'

  let {
    aberto = false,
    contatos = [],
    onfechar = () => {},
    onenviado = () => {},
    toast = () => {}
  } = $props()

  let texto = $state('')
  let selecionados = $state([])
  let enviando = $state(false)
  let historico = $state(carregarHistorico())

  function carregarHistorico() {
    try {
      const lista = JSON.parse(localStorage.getItem('pontolan_broadcasts') || '[]')
      return Array.isArray(lista) ? lista : []
    } catch {
      return []
    }
  }

  $effect(() => {
    const atualizar = () => {
      historico = carregarHistorico()
    }
    window.addEventListener('pontolan-broadcast-lido', atualizar)
    return () => window.removeEventListener('pontolan-broadcast-lido', atualizar)
  })

  let inicializado = false

  $effect(() => {
    if (aberto && !inicializado) {
      historico = carregarHistorico()
      selecionados = contatos.filter((c) => c.online).map((c) => c.nome)
      if (selecionados.length === 0) {
        selecionados = contatos.map((c) => c.nome)
      }
      inicializado = true
    } else if (!aberto) {
      inicializado = false
    }
  })

  function alternar(nome) {
    if (selecionados.includes(nome)) {
      selecionados = selecionados.filter((n) => n !== nome)
    } else {
      selecionados = [...selecionados, nome]
    }
  }

  async function enviar(e) {
    e?.preventDefault()
    const msg = texto.trim()
    if (!msg || selecionados.length === 0 || enviando) return
    enviando = true
    const avisoId = `av-${Date.now().toString(36)}`
    let ok = 0
    const alvosEnviados = []
    const corpo = `📢 [AVISO:${avisoId}]\n${msg}`
    for (const alvo of selecionados) {
      try {
        await api.enviar(alvo, corpo)
        ok += 1
        alvosEnviados.push(alvo)
      } catch {}
    }
    if (alvosEnviados.length > 0) {
      const novo = [
        {
          id: avisoId,
          texto: msg,
          hora: new Date().toLocaleTimeString().slice(0, 5),
          alvos: alvosEnviados,
          confirmados: []
        },
        ...carregarHistorico()
      ].slice(0, 20)
      localStorage.setItem('pontolan_broadcasts', JSON.stringify(novo))
      historico = novo
    }
    enviando = false
    texto = ''
    toast(t('Aviso enviado para {n} computador(es)', { n: ok }), 'ok')
    onenviado()
  }
</script>

<Modal {aberto} titulo="Aviso Geral (Broadcast)" {onfechar}>
  <form class="bc-form" onsubmit={enviar}>
    <p class="muted" style="margin:0">
      {t('Envie um comunicado para vários computadores da rede local e acompanhe quem já confirmou a leitura.')}
    </p>

    <textarea
      bind:value={texto}
      rows="3"
      placeholder="{t('Digite o aviso para a equipe...')}"
      required
      style="width:100%;padding:10px;border-radius:8px;border:1px solid var(--border);background:var(--panel-2);color:var(--text);resize:vertical"
    ></textarea>

    <div style="display:flex;justify-content:space-between;align-items:center;gap:8px">
      <span style="font-size:12px;color:var(--muted)">
        {t('Destinatários (')}{selecionados.length}/{contatos.length})
      </span>
      <div style="display:flex;gap:6px">
        <button
          type="button"
          class="btn-ghost"
          style="font-size:11.5px;padding:3px 8px"
          onclick={() => (selecionados = contatos.map((c) => c.nome))}
        >
          {t('Marcar todos')}
        </button>
        <button
          type="button"
          class="btn-ghost"
          style="font-size:11.5px;padding:3px 8px"
          onclick={() => (selecionados = [])}
        >
          {t('Desmarcar todos')}
        </button>
      </div>
    </div>

    <div class="bc-list">
      {#each contatos as c (c.nome)}
        <label class="bc-item">
          <input
            type="checkbox"
            checked={selecionados.includes(c.nome)}
            onchange={() => alternar(c.nome)}
          />
          <span>{c.nome}</span>
          <small style="margin-left:auto;color:{c.online ? '#16a34a' : 'var(--muted-2)'}">
            {c.online ? t('online') : t('offline (fila)')}
          </small>
        </label>
      {/each}
    </div>

    <div style="display:flex;justify-content:flex-end;gap:8px">
      <button type="button" class="btn-ghost" onclick={onfechar}>{t('Fechar')}</button>
      <button
        type="submit"
        class="btn primario"
        disabled={enviando || !texto.trim() || selecionados.length === 0}
      >
        {enviando ? 'Enviando...' : t('Enviar para {n}', { n: selecionados.length })}
      </button>
    </div>
  </form>

  {#if historico.length > 0}
    <div class="bc-hist">
      <h4 style="margin:18px 0 8px;font-size:13px;color:var(--muted)">
        {t('📊 Avisos enviados e confirmação de leitura')}
      </h4>
      {#each historico as item (item.id)}
        <div class="bc-hist-card">
          <div style="display:flex;justify-content:space-between;gap:8px;margin-bottom:4px">
            <strong style="font-size:13px">{item.texto}</strong>
            <span style="font-size:11px;color:var(--muted-2);flex-shrink:0">{item.hora}</span>
          </div>
          <div style="font-size:11.5px;color:var(--muted);margin-bottom:6px">
            {t('Confirmados:')} <strong>{item.confirmados.length}/{item.alvos.length}</strong>
          </div>
          <div class="bc-chips">
            {#each item.alvos as alvo (alvo)}
              {@const leu = item.confirmados.includes(alvo)}
              <span class="bc-chip" class:leu>{leu ? '✓' : '⏳'} {alvo}</span>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  {/if}
</Modal>

<style>
  .bc-form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .bc-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-height: 180px;
    overflow-y: auto;
  }
  .bc-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 10px;
    border-radius: 8px;
    background: var(--bg-soft);
    border: 1px solid var(--border);
    cursor: pointer;
    font-size: 13px;
  }
  .bc-hist {
    display: flex;
    flex-direction: column;
    gap: 8px;
    border-top: 1px solid var(--border);
    margin-top: 14px;
  }
  .bc-hist-card {
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--bg-soft);
    border: 1px solid var(--border);
  }
  .bc-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .bc-chip {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--panel-2);
    color: var(--muted);
    border: 1px solid var(--border);
  }
  .bc-chip.leu {
    background: rgba(34, 197, 94, 0.14);
    color: #16a34a;
    border-color: rgba(34, 197, 94, 0.4);
    font-weight: 600;
  }
</style>

