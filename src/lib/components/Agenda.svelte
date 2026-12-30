<script>
  import { t } from '../i18n.svelte.js'
  import { open } from '@tauri-apps/plugin-dialog'
  import Modal from './Modal.svelte'
  import { api } from '../api.js'

  let {
    aberto = false,
    contatos = [],
    onfechar = () => {},
    onatualizar = async () => {},
    ondescobrir = () => {},
    toast = () => {}
  } = $props()

  const PORTA_PADRAO = 47800

  let nome = $state('')
  let host = $state('')
  let porta = $state(String(PORTA_PADRAO))
  let mac = $state('')
  let editando = $state(null)
  let salvando = $state(false)
  let testando = $state(null)
  let acordando = $state(null)
  let diagnostico = $state({})

  function limpar() {
    nome = ''
    host = ''
    porta = String(PORTA_PADRAO)
    mac = ''
    editando = null
  }

  function editar(c) {
    editando = c.nome
    nome = c.nome
    host = c.host
    porta = String(c.porta ?? PORTA_PADRAO)
    mac = c.mac || ''
  }

  function valido() {
    return nome.trim() && host.trim() && Number(porta) > 0 && Number(porta) < 65536
  }

  async function salvar(e) {
    e?.preventDefault()
    if (!valido() || salvando) return
    salvando = true
    try {
      const n = nome.trim()
      const h = host.trim()
      const p = Number(porta)
      if (editando) await api.atualizarContato(n, h, p)
      else await api.adicionarContato(n, h, p)
      // O MAC fica em comando separado para não invalidar a agenda antiga.
      await api.definirMac(n, mac.trim())
      toast(editando ? t('contato {nome} atualizado', { nome: n }) : t('contato {nome} adicionado', { nome: n }), 'ok')
      limpar()
      await onatualizar()
    } catch (err) {
      toast(err, 'erro')
    } finally {
      salvando = false
    }
  }

  async function remover(c) {
    try {
      await api.removerContato(c.nome)
      if (editando === c.nome) limpar()
      toast(t('contato {nome} removido', { nome: c.nome }), 'ok')
      await onatualizar()
    } catch (err) {
      toast(err, 'erro')
    }
  }

  async function testar(c) {
    testando = c.nome
    try {
      const r = await api.diagnostico(c.nome)
      diagnostico = { ...diagnostico, [c.nome]: r }
      toast(r.ok ? t('{nome} respondeu', { nome: c.nome }) : t('{nome}: {mensagem}', { nome: c.nome, mensagem: r.mensagem }), r.ok ? 'ok' : 'erro')
    } catch (err) {
      toast(err, 'erro')
    } finally {
      testando = null
    }
  }

  async function ligar(c) {
    acordando = c.nome
    try {
      await api.ligarMaquina(c.nome)
      toast(t('pacote mágico enviado para {nome} — aguarde alguns segundos', { nome: c.nome }), 'ok')
    } catch (err) {
      toast(err, 'erro')
    } finally {
      acordando = null
    }
  }

  async function exportar() {
    try {
      const r = await api.exportarContatos()
      toast(t('agenda salva em {caminho}', { caminho: r.caminho }), 'ok')
    } catch (err) {
      toast(err, 'erro')
    }
  }

  async function importar() {
    try {
      const caminho = await open({
        multiple: false,
        title: t('Importar agenda'),
        filters: [{ name: t('Agenda JSON'), extensions: ['json'] }]
      })
      if (!caminho) return
      const r = await api.importarContatos(caminho)
      toast(t('{n} contato(s) importado(s)', { n: r.importados }), 'ok')
      await onatualizar()
    } catch (err) {
      toast(err, 'erro')
    }
  }
</script>

<Modal titulo="Agenda de computadores" {aberto} {onfechar} largura="640px">
  <div class="agenda-lista">
    {#each contatos as c (c.nome)}
      <div class="agenda-item">
        <span class="dot" class:online={!!c.online}></span>
        <div class="info">
          <strong>{c.nome}</strong>
          <span>{c.host}:{c.porta}{c.mac ? t(' · MAC {mac}', { mac: c.mac }) : ''}</span>
        </div>
        {#if diagnostico[c.nome]}
          <span class="tag" class:ok={diagnostico[c.nome].ok} class:erro={!diagnostico[c.nome].ok}>
            {diagnostico[c.nome].ok ? `${diagnostico[c.nome].latencia_ms} ms` : t('sem resposta')}
          </span>
        {/if}
        <button class="btn-ghost" onclick={() => testar(c)} disabled={testando === c.nome}>
          {testando === c.nome ? '…' : t('Testar')}
        </button>
        <button
          class="btn-ghost"
          onclick={() => ligar(c)}
          disabled={!c.mac || acordando === c.nome}
          title={c.mac ? t('Enviar Wake-on-LAN') : t('Cadastre o MAC para ligar remotamente')}
        >
          {acordando === c.nome ? '…' : t('Ligar')}
        </button>
        <button class="btn-ghost" onclick={() => editar(c)}>{t('Editar')}</button>
        <button class="btn-ghost perigo" onclick={() => remover(c)}>{t('Remover')}</button>
      </div>
    {:else}
      <p class="muted">{t('Nenhum computador cadastrado ainda.')}</p>
    {/each}
  </div>

  <form onsubmit={salvar}>
    <div class="campo">
      <label for="agenda-nome">{t('Nome do computador')}</label>
      <input
        id="agenda-nome"
        bind:value={nome}
        placeholder="{t('farmacia')}"
        autocomplete="off"
        spellcheck="false"
      />
    </div>
    <div class="linha">
      <div class="campo">
        <label for="agenda-host">{t('Endereço IP')}</label>
        <input
          id="agenda-host"
          bind:value={host}
          placeholder="192.168.1.66"
          autocomplete="off"
          spellcheck="false"
        />
      </div>
      <div class="campo">
        <label for="agenda-porta">{t('Porta')}</label>
        <input id="agenda-porta" bind:value={porta} inputmode="numeric" />
      </div>
    </div>
    <div class="campo">
      <label for="agenda-mac">{t('MAC da placa de rede (opcional, para ligar a máquina)')}</label>
      <input
        id="agenda-mac"
        bind:value={mac}
        placeholder="{t('AA:BB:CC:DD:EE:FF')}"
        autocomplete="off"
        spellcheck="false"
      />
    </div>
    <button class="btn primario" type="submit" disabled={!valido() || salvando}>
      {editando ? t('Salvar alterações') : t('Adicionar à agenda')}
    </button>
    {#if editando}
      <button class="btn" type="button" onclick={limpar}>{t('Cancelar edição')}</button>
    {/if}
  </form>

  <p class="muted" style="margin-top:14px">
    {t('Todos os computadores usam a mesma porta (padrão 47800). Só quem recebe precisa dela liberada no firewall. O MAC permite ligar a máquina pela rede (Wake-on-LAN), mas ele também precisa estar habilitado na BIOS e na placa de rede do outro computador.')}
  </p>

  {#snippet rodape()}
    <button class="btn" onclick={ondescobrir}>🔍 {t('Descobrir na rede')}</button>
    <button class="btn" onclick={importar}>{t('Importar JSON')}</button>
    <button class="btn" onclick={exportar}>{t('Exportar agenda')}</button>
    <button class="btn primario" onclick={onfechar}>{t('Fechar')}</button>
  {/snippet}
</Modal>
