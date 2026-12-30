<script>
  import { t } from '../i18n.svelte.js'
  import { open } from '@tauri-apps/plugin-dialog'
  import { api } from '../api.js'

  let {
    aberto = false,
    nomeInicial = '',
    onConcluir = () => {},
    toast = () => {}
  } = $props()

  let etapa = $state('inicio') // 'inicio' | 'criar'
  let nome = $state('')
  let senhaRemota = $state('')
  let invisivel = $state(false)
  let ocupando = $state(false)
  let preencheuInicial = false

  $effect(() => {
    if (aberto && !preencheuInicial && nomeInicial) {
      nome = nomeInicial
      preencheuInicial = true
    } else if (!aberto) {
      preencheuInicial = false
    }
  })

  async function importarBackup() {
    if (ocupando) return
    ocupando = true
    try {
      const caminho = await open({
        multiple: false,
        title: t('Selecionar backup do PontoLAN'),
        filters: [{ name: t('Backup JSON'), extensions: ['json'] }]
      })
      if (!caminho || typeof caminho !== 'string') return
      await api.importarContatos(caminho)
      toast(t('Backup importado com sucesso!'), 'ok')
      etapa = 'criar'
    } catch (e) {
      toast(t('Falha ao importar backup: {erro}', { erro: e }), 'erro')
    } finally {
      ocupando = false
    }
  }

  async function finalizar(e) {
    e?.preventDefault()
    const n = nome.trim()
    if (!n || ocupando) return
    ocupando = true
    try {
      await api.configurar(n)
      await api.definirPrivacidade(invisivel)
      if (senhaRemota.trim()) {
        localStorage.setItem('pontolan_remote_pass', senhaRemota.trim())
      }
      localStorage.setItem('pontolan_nome_definido', '1')
      toast(t('Perfil "{nome}" configurado!', { nome: n }), 'ok')
      await onConcluir()
    } catch (err) {
      toast(err, 'erro')
    } finally {
      ocupando = false
    }
  }
</script>

{#if aberto}
  <div class="onb-overlay">
    <div class="onb-card">
      <div class="onb-head">
        <div class="onb-logo">
          <svg viewBox="0 0 64 64" width="32" height="32" fill="none" xmlns="http://www.w3.org/2000/svg">
            <path d="M14 12h36a8 8 0 0 1 8 8v20a8 8 0 0 1-8 8H26l-10 8v-8a8 8 0 0 1-8-8V20a8 8 0 0 1 8-8Z" fill="var(--accent)"/>
            <line x1="23" y1="30" x2="41" y2="30" stroke="#ffffff" stroke-width="3.5" stroke-linecap="round"/>
            <circle cx="23" cy="30" r="4.8" fill="#ffffff"/>
            <circle cx="41" cy="30" r="4.8" fill="#ffffff"/>
          </svg>
        </div>
        <h2>{t('Bem-vindo ao PontoLAN')}</h2>
        <p class="onb-sub">{t('Configure este computador para conversar e compartilhar arquivos na rede local.')}</p>
      </div>

      {#if etapa === 'inicio'}
        <div class="onb-choices">
          <button class="onb-choice primary" onclick={() => (etapa = 'criar')}>
            <strong>{t('Criar perfil neste computador')}</strong>
            <span>{t('Primeira vez aqui — definir o nome desta máquina')}</span>
          </button>
          <button class="onb-choice" onclick={importarBackup} disabled={ocupando}>
            <strong>{t('Já tenho backup / conta')}</strong>
            <span>{t('Importar arquivo de backup (.json) da agenda e contatos')}</span>
          </button>
        </div>
      {:else}
        <form class="onb-form" onsubmit={finalizar}>
          <label>
            <span>{t('Nome deste computador')}</span>
            <input
              bind:value={nome}
              placeholder="{t('ex.: farmacia, cozinha, manutencao')}"
              required
              autocomplete="off"
            />
          </label>

          <label>
            <span>{t('Senha de acesso remoto (opcional)')}</span>
            <input
              type="password"
              bind:value={senhaRemota}
              placeholder="{t('Deixe vazio para sempre pedir permissão')}"
            />
          </label>

          <label style="flex-direction:row;align-items:flex-start;gap:10px;padding:10px 12px;border-radius:10px;background:#f8fafc;border:1px solid #e2e8f0;cursor:pointer;font-weight:500">
            <input type="checkbox" bind:checked={invisivel} style="margin-top:2px" />
            <span style="display:flex;flex-direction:column;gap:2px;font-size:12.5px">
              <strong>{t('🕵️ Ficar fora da rede (Modo Invisível)')}</strong>
              <span style="color:#64748b;font-weight:400;font-size:11.5px">
                {t('Não aparece automaticamente para os outros PCs. Só conversa por IP se você aceitar.')}
              </span>
            </span>
          </label>

          <div class="onb-actions">
            <button type="button" class="btn-ghost" onclick={() => (etapa = 'inicio')}>{t('Voltar')}</button>
            <button type="submit" class="btn-ok" disabled={ocupando || !nome.trim()}>
              {ocupando ? t('Salvando...') : t('Começar a usar')}
            </button>
          </div>
        </form>
      {/if}
    </div>
  </div>
{/if}

<style>
  .onb-overlay {
    position: fixed;
    inset: 0;
    background: rgba(15, 23, 42, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 1100;
  }
  .onb-card {
    background: #ffffff;
    border: 1px solid #e2e8f0;
    border-radius: 16px;
    padding: 26px;
    width: 430px;
    max-width: 92vw;
    color: #0f172a;
    box-shadow: 0 20px 50px rgba(15, 23, 42, 0.16);
  }
  .onb-head {
    text-align: center;
    margin-bottom: 20px;
  }
  .onb-logo {
    width: 54px;
    height: 54px;
    margin: 0 auto 10px;
    border-radius: 14px;
    border: 1px solid #e2e8f0;
    display: grid;
    place-items: center;
    background: #f8fafc;
  }
  .onb-head h2 {
    margin: 0 0 6px;
    font-size: 20px;
  }
  .onb-sub {
    margin: 0;
    font-size: 13px;
    color: #64748b;
  }
  .onb-choices {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .onb-choice {
    text-align: left;
    padding: 14px 16px;
    border-radius: 12px;
    border: 1px solid #e2e8f0;
    background: #f8fafc;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: #0f172a;
  }
  .onb-choice:hover {
    border-color: var(--accent);
  }
  .onb-choice.primary {
    background: var(--accent-soft);
    border-color: var(--accent);
  }
  .onb-choice span {
    font-size: 12px;
    color: #64748b;
  }
  .onb-form {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .onb-form label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
    font-weight: 600;
  }
  .onb-form input {
    padding: 10px 12px;
    border-radius: 8px;
    border: 1px solid #cbd5e1;
    font-size: 14px;
    font-weight: 400;
  }
  .onb-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 6px;
  }
  .btn-ok {
    background: linear-gradient(135deg, var(--accent), var(--accent-strong));
    color: #ffffff;
    border: none;
    border-radius: 8px;
    padding: 9px 16px;
    font-weight: 600;
    cursor: pointer;
  }
  .btn-ok:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>

