<script>
  let {
    aba = 'chats',
    somAtivo = true,
    temaEscuro = false,
    naoLidas = 0,
    perdidas = 0,
    onAba = () => {},
    onDescobrir = () => {},
    onAgenda = () => {},
    onGrupo = () => {},
    onSalas = () => {},
    onBroadcast = () => {},
    onNotas = () => {},
    onChamadas = () => {},
    onBusca = () => {},
    onSom = () => {},
    onTema = () => {},
    onAjustes = () => {}
  } = $props()
</script>

<nav class="rail" aria-label="Menu principal">
  <div class="rail-top">
    <div class="rail-brand" title="PontoLAN">
      <div class="rail-logo">
        <svg viewBox="0 0 64 64" width="24" height="24" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M14 12h36a8 8 0 0 1 8 8v20a8 8 0 0 1-8 8H26l-10 8v-8a8 8 0 0 1-8-8V20a8 8 0 0 1 8-8Z" fill="#ffffff"/>
          <line x1="23" y1="30" x2="41" y2="30" stroke="var(--accent)" stroke-width="3.5" stroke-linecap="round"/>
          <circle cx="23" cy="30" r="4.8" fill="var(--accent)"/>
          <circle cx="41" cy="30" r="4.8" fill="var(--accent)"/>
        </svg>
      </div>
      <span class="rail-name">PontoLAN</span>
    </div>
    <button
      class="rail-btn"
      class:ativo={aba === 'chats'}
      onclick={() => onAba('chats')}
      title="Todas as conversas"
      aria-label="Todas as conversas"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>
      {#if naoLidas > 0}
        <span class="rail-badge">{naoLidas > 9 ? '9+' : naoLidas}</span>
      {/if}
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'descobrir'}
      onclick={onDescobrir}
      title="Descobrir computadores na rede (Adicionar amigos)"
      aria-label="Descobrir na rede"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M2 12h20"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'busca'}
      onclick={onBusca}
      title="Buscar no histórico (Ctrl+K)"
      aria-label="Buscar no histórico"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'salas'}
      onclick={onSalas}
      title="Grupos de chat (Salas)"
      aria-label="Grupos de chat"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><line x1="4" y1="9" x2="20" y2="9"/><line x1="4" y1="15" x2="20" y2="15"/><line x1="10" y1="3" x2="8" y2="21"/><line x1="16" y1="3" x2="14" y2="21"/></svg>
    </button>
    <button
      class="rail-btn"
      onclick={onGrupo}
      title="Chamada de vídeo em grupo"
      aria-label="Chamada de vídeo em grupo"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'broadcast'}
      onclick={onBroadcast}
      title="Aviso geral (Broadcast)"
      aria-label="Aviso geral"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m3 11 18-5v12L3 14v-3z"/><path d="M11.6 16.8a3 3 0 1 1-5.8-1.6"/></svg>
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'notas'}
      onclick={onNotas}
      title="Notas salvas e lembretes"
      aria-label="Notas salvas e lembretes"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="16" y1="13" x2="8" y2="13"/><line x1="16" y1="17" x2="8" y2="17"/></svg>
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'chamadas'}
      onclick={onChamadas}
      title="Histórico de chamadas"
      aria-label="Histórico de chamadas"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z"/></svg>
      {#if perdidas > 0}
        <span class="rail-badge">{perdidas > 9 ? '9+' : perdidas}</span>
      {/if}
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'agenda'}
      onclick={onAgenda}
      title="Agenda de IPs"
      aria-label="Agenda de IPs"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>
    </button>
  </div>

  <div class="rail-bottom">
    <button
      class="rail-btn"
      onclick={onSom}
      title={somAtivo ? 'Silenciar notificações' : 'Ativar som'}
      aria-label="Alternar som"
    >
      {#if somAtivo}
        <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>
      {:else}
        <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/></svg>
      {/if}
    </button>
    <button
      class="rail-btn"
      onclick={onTema}
      title={temaEscuro ? 'Mudar para modo claro' : 'Mudar para modo escuro'}
      aria-label="Alternar tema claro/escuro"
    >
      {#if temaEscuro}
        <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>
      {:else}
        <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>
      {/if}
    </button>
    <button
      class="rail-btn"
      class:ativo={aba === 'ajustes'}
      onclick={onAjustes}
      title="Ajustes do sistema"
      aria-label="Ajustes do sistema"
    >
      <svg viewBox="0 0 24 24" width="19" height="19" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
    </button>
  </div>
</nav>

<style>
  .rail {
    width: 68px;
    background: #f4f6fa;
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    align-items: center;
    padding: 14px 0;
    flex-shrink: 0;
  }
  .rail-brand {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    margin-bottom: 10px;
  }
  .rail-name {
    font-size: 10px;
    font-weight: 700;
    color: #475569;
    letter-spacing: -0.2px;
  }
  .rail-top,
  .rail-bottom {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }
  .rail-logo {
    width: 38px;
    height: 38px;
    border-radius: 11px;
    background: linear-gradient(135deg, var(--accent), var(--accent-strong));
    display: grid;
    place-items: center;
    box-shadow: 0 4px 12px rgba(37, 99, 235, 0.28);
  }
  .rail-btn {
    position: relative;
    width: 38px;
    height: 38px;
    border-radius: 10px;
    border: 1px solid transparent;
    background: transparent;
    color: #475569;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .rail-btn:hover {
    background: #e2e8f0;
    color: #0f172a;
  }
  .rail-btn.ativo {
    background: #ffffff;
    color: var(--accent);
    border-color: var(--accent);
    box-shadow: 0 2px 6px rgba(15, 23, 42, 0.06);
  }
  :global(:root[data-theme='dark']) .rail {
    background: #141416;
    border-right-color: #27272a;
  }
  :global(:root[data-theme='dark']) .rail-name {
    color: #e4e4e7;
  }
  :global(:root[data-theme='dark']) .rail-btn {
    color: #a1a1aa;
  }
  :global(:root[data-theme='dark']) .rail-btn:hover {
    background: #232329;
    color: #f4f4f5;
  }
  :global(:root[data-theme='dark']) .rail-btn.ativo {
    background: #27272a;
    color: #60a5fa;
    border-color: transparent;
    box-shadow: none;
  }
  .rail-badge {
    position: absolute;
    top: -3px;
    right: -3px;
    min-width: 16px;
    height: 16px;
    padding: 0 4px;
    border-radius: 999px;
    background: #dc2626;
    color: #ffffff;
    font-size: 10px;
    font-weight: 700;
    display: grid;
    place-items: center;
  }
</style>
