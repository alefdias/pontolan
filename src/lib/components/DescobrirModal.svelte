<script>
  import { t } from '../i18n.svelte.js'
  import Modal from './Modal.svelte'
  import { api } from '../api.js'

  let {
    aberto = false,
    descobertos = [],
    onfechar = () => {},
    onadicionar = async () => {},
    onnova = async () => {},
    onatualizar = async () => {},
    toast = () => {}
  } = $props()

  let alvoIp = $state('')
  let solicitando = $state(false)
  let statusPedido = $state('')

  async function solicitarPorIp(e) {
    e?.preventDefault()
    const ip = alvoIp.trim()
    if (!ip || solicitando) return
    solicitando = true
    statusPedido = ''
    try {
      const r = await api.solicitarPorIp(ip)
      if (r?.status === 'pendente') {
        statusPedido = t('⏳ Solicitação enviada para {ip}. Aguardando o outro computador aceitar para aparecer nas conversas...', { ip: ip })
        toast(t('Pedido enviado para {ip}', { ip: ip }), 'ok')
        alvoIp = ''
      } else if (r?.status === 'aceito') {
        statusPedido = t('✅ Conectado a {nome}!', { nome: r.nome || ip })
        alvoIp = ''
        await onatualizar()
      }
    } catch (err) {
      const msg = String(err || t('não foi possível conectar'))
      statusPedido = `⚠️ ${msg}`
      toast(msg, 'erro')
    } finally {
      solicitando = false
    }
  }
</script>

<Modal {aberto} titulo="🌐 Descobrir na Rede & Buscar por IP" {onfechar}>
  <div class="desc-wrap">
    <form class="desc-ip-box" onsubmit={solicitarPorIp}>
      <strong style="font-size:13.5px;display:block;margin-bottom:4px">
        {t('🔎 Procurar computador escondido ou fora da rede (por IP)')}
      </strong>
      <span class="muted" style="font-size:12px;display:block;margin-bottom:8px">
        {t('Digite o IP da máquina destino. O outro computador receberá seu pedido na tela e só aparecerá nas conversas se aceitar.')}
      </span>
      <div style="display:flex;gap:8px">
        <input
          bind:value={alvoIp}
          placeholder="{t('ex.: 192.168.1.70 ou 192.168.1.70:47800')}"
          autocomplete="off"
          spellcheck="false"
        />
        <button type="submit" class="btn primario" disabled={solicitando || !alvoIp.trim()}>
          {solicitando ? 'Enviando...' : t('Solicitar por IP')}
        </button>
      </div>
      {#if statusPedido}
        <div class="desc-status">{statusPedido}</div>
      {/if}
    </form>

    <hr style="border:none;border-top:1px solid var(--border);margin:4px 0" />

    <div class="desc-head">
      <span class="muted">{t('Computadores visíveis automaticamente na rede local:')}</span>
      <button
        type="button"
        class="btn-ghost"
        onclick={async () => {
          await api.procurarRede().catch(() => {})
          setTimeout(onatualizar, 500)
        }}
      >
        {t('🔄 Atualizar')}
      </button>
    </div>

    {#if descobertos.length > 0}
      <div class="desc-list">
        {#each descobertos as d (d.nome)}
          <div class="desc-item">
            <div>
              <strong>{d.nome}</strong>
              <small>{d.host}:{d.porta}</small>
            </div>
            <button
              type="button"
              class="btn"
              onclick={async () => {
                await onadicionar(d)
                onfechar()
              }}
            >
              {t('Abrir conversa')}
            </button>
          </div>
        {/each}
      </div>
    {:else}
      <div class="desc-empty">
        {t('Nenhum outro computador visível detectado agora. PCs em Modo Invisível só aparecem ao solicitar pelo IP acima.')}
      </div>
    {/if}
  </div>
</Modal>

<style>
  .desc-wrap {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .desc-ip-box {
    padding: 12px 14px;
    border-radius: 12px;
    background: var(--accent-soft);
    border: 1px solid var(--accent);
  }
  .desc-ip-box input {
    flex: 1;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--panel);
    color: var(--text);
  }
  .desc-status {
    margin-top: 8px;
    font-size: 12px;
    padding: 7px 10px;
    border-radius: 8px;
    background: var(--panel);
    border: 1px solid var(--border);
    color: var(--text);
  }
  .desc-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 13px;
  }
  .desc-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 240px;
    overflow-y: auto;
  }
  .desc-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--bg-soft);
    border: 1px solid var(--border);
  }
  .desc-item strong {
    display: block;
    font-size: 14px;
  }
  .desc-item small {
    color: var(--muted);
    font-size: 12px;
  }
  .desc-empty {
    padding: 16px;
    text-align: center;
    border-radius: 10px;
    background: var(--bg-soft);
    border: 1px dashed var(--border);
    color: var(--muted);
    font-size: 13px;
  }
</style>
