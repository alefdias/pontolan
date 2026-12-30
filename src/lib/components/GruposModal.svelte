<script>
  import { t } from '../i18n.svelte.js'
  import Modal from './Modal.svelte'
  import { api } from '../api.js'

  let {
    aberto = false,
    contatos = [],
    meuNome = '',
    mensagensGrupo = [],
    onfechar = () => {},
    onEnviarGrupo = () => {},
    toast = () => {}
  } = $props()

  let grupos = $state(
    (() => {
      try {
        const salvo = JSON.parse(localStorage.getItem('pontolan_grupos') || 'null')
        if (Array.isArray(salvo) && salvo.length) return salvo
      } catch {}
      return [{ id: 'geral', nome: 'Geral', membros: [] }]
    })()
  )

  let grupoAtivo = $state('Geral')
  let criando = $state(false)
  let novoNome = $state('')
  let novosMembros = $state([])
  let texto = $state('')

  const salaAtual = $derived(grupos.find((g) => g.nome === grupoAtivo) || grupos[0])
  const feedAtual = $derived(mensagensGrupo.filter((m) => m.grupo === salaAtual?.nome))

  function salvarGrupos(lista) {
    grupos = lista
    localStorage.setItem('pontolan_grupos', JSON.stringify(lista))
  }

  function criarGrupo(e) {
    e?.preventDefault()
    const n = novoNome.trim().replace(/[\[\]]/g, '')
    if (!n) return
    if (!grupos.some((g) => g.nome.toLowerCase() === n.toLowerCase())) {
      salvarGrupos([...grupos, { id: String(Date.now()), nome: n, membros: [...novosMembros] }])
    }
    grupoAtivo = n
    novoNome = ''
    novosMembros = []
    criando = false
    toast(t('Grupo #{n} criado', { n: n }), 'ok')
  }

  function alternarMembro(nome) {
    if (novosMembros.includes(nome)) {
      novosMembros = novosMembros.filter((m) => m !== nome)
    } else {
      novosMembros = [...novosMembros, nome]
    }
  }

  async function enviar(e) {
    e?.preventDefault()
    const msg = texto.trim()
    if (!msg || !salaAtual) return
    const alvos =
      salaAtual.membros.length > 0
        ? salaAtual.membros
        : contatos.map((c) => c.nome)
    texto = ''
    onEnviarGrupo({
      id: `${Date.now()}`,
      grupo: salaAtual.nome,
      de: meuNome || t('Você'),
      texto: msg,
      hora: new Date().toLocaleTimeString().slice(0, 5),
      eu: true
    })
    for (const alvo of alvos) {
      api.enviar(alvo, `[grupo:${salaAtual.nome}] ${msg}`).catch(() => {})
    }
  }
</script>

<Modal {aberto} titulo="Grupos de Chat (LAN)" {onfechar}>
  <div class="grp-wrap">
    <div class="grp-tabs">
      {#each grupos as g (g.id)}
        <button
          type="button"
          class="grp-tab"
          class:ativo={salaAtual?.nome === g.nome}
          onclick={() => {
            grupoAtivo = g.nome
            criando = false
          }}>#{g.nome}</button
        >
      {/each}
      <button
        type="button"
        class="grp-tab novo"
        onclick={() => {
          criando = !criando
          novosMembros = contatos.map((c) => c.nome)
        }}>{t('+ Novo')}</button
      >
    </div>

    {#if criando}
      <form class="grp-form" onsubmit={criarGrupo}>
        <input bind:value={novoNome} placeholder="{t('Nome do grupo (ex.: Plantão, Equipe)')}" required />
        <div class="grp-membros">
          {#each contatos as c (c.nome)}
            <label>
              <input
                type="checkbox"
                checked={novosMembros.includes(c.nome)}
                onchange={() => alternarMembro(c.nome)}
              />
              {c.nome}
            </label>
          {/each}
        </div>
        <button type="submit" class="btn">{t('Criar grupo')}</button>
      </form>
    {:else if salaAtual}
      <div class="grp-feed">
        {#each feedAtual as m (m.id)}
          <div class="grp-msg" class:eu={m.eu}>
            <div class="grp-meta"><strong>{m.de}</strong> · {m.hora}</div>
            <div>{m.texto}</div>
          </div>
        {:else}
          <p class="muted" style="text-align:center">{t('Nenhuma mensagem em #')}{salaAtual.nome} {t('ainda.')}</p>
        {/each}
      </div>
      <form class="grp-send" onsubmit={enviar}>
        <input bind:value={texto} placeholder={t('Mensagem para #{nome}...', { nome: salaAtual.nome })} />
        <button type="submit" class="btn">{t('Enviar')}</button>
      </form>
    {/if}
  </div>
</Modal>

<style>
  .grp-wrap {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .grp-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .grp-tab {
    padding: 5px 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--bg-soft);
    cursor: pointer;
    font-size: 12px;
    font-weight: 600;
    color: var(--text);
  }
  .grp-tab.ativo {
    background: var(--accent);
    color: #ffffff;
    border-color: var(--accent);
  }
  .grp-tab.novo {
    border-style: dashed;
  }
  .grp-feed {
    height: 250px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 10px;
    background: var(--bg-soft);
    border: 1px solid var(--border);
  }
  .grp-msg {
    background: #ffffff;
    border: 1px solid var(--border);
    padding: 8px 10px;
    border-radius: 10px;
    max-width: 85%;
    font-size: 13px;
  }
  .grp-msg.eu {
    align-self: flex-end;
    background: rgba(13, 189, 139, 0.12);
    border-color: rgba(13, 189, 139, 0.35);
  }
  .grp-meta {
    font-size: 11px;
    color: var(--muted);
    margin-bottom: 2px;
  }
  .grp-send,
  .grp-form {
    display: flex;
    gap: 6px;
  }
  .grp-form {
    flex-direction: column;
  }
  .grp-send input,
  .grp-form input[type='text'],
  .grp-form input:not([type]) {
    flex: 1;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
  }
  .grp-membros {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    font-size: 13px;
  }
</style>
