<script>
  import { untrack } from 'svelte'
  import { t } from '../i18n.svelte.js'
  import { hora, iniciais } from "../format.js";

  let {
    status = null,
    conversas = [],
    descobertos = [],
    atual = null,
    avatares = {},
    onabrir = () => {},
    onnova = () => {},
    onagenda = () => {},
    onconfig = () => {},
    onadicionar = () => {},
    onstatus = () => {},
    ondescobrir = () => {},
    onsalas = () => {},
    onbroadcast = () => {},
    onnotas = () => {},
    ongrupo = () => {},
    onbusca = () => {},
    onlimpar = () => {},
    onapagar = () => {},
  } = $props();

  let menuConv = $state(null); // { nome, x, y }
  let confirmarApagar = $state(null); // conversation name
  let menuMaisAberto = $state(false);

  function abrirMenuConv(e, nome) {
    e.preventDefault();
    e.stopPropagation();
    const x = Math.min(e.clientX || 180, window.innerWidth - 210);
    const y = Math.min(e.clientY || 180, window.innerHeight - 160);
    menuConv = { nome, x, y };
  }

  let alvo = $state("");
  let buscando = $state(false);
  let meuStatus = $state(
    localStorage.getItem("pontolan_status") || "disponivel",
  );
  let favoritos = $state(
    (() => {
      try {
        return JSON.parse(localStorage.getItem("pontolan_favoritos") || "[]");
      } catch {
        return [];
      }
    })(),
  );
  let meuAvatar = $state(localStorage.getItem("pontolan_avatar") || "");

  $effect(() => {
    const atualizar = () => {
      meuAvatar = localStorage.getItem("pontolan_avatar") || "";
    };
    window.addEventListener("pontolan-avatar", atualizar);
    return () => window.removeEventListener("pontolan-avatar", atualizar);
  });

  function alternarFavorito(e, nome) {
    e.stopPropagation();
    const novo = favoritos.includes(nome)
      ? favoritos.filter((n) => n !== nome)
      : [...favoritos, nome];
    favoritos = novo;
    localStorage.setItem("pontolan_favoritos", JSON.stringify(novo));
  }

  const coresStatus = {
    disponivel: "#0dbd8b",
    ocupado: "#dc2626",
    ausente: "#d97706",
  };

  // Keep the selector and dot in sync with backend-driven automatic presence.
  $effect(() => {
    const p = status?.presenca;
    if (!p) return;
    untrack(() => {
      if (p !== meuStatus) {
        meuStatus = p;
        localStorage.setItem("pontolan_status", p);
      }
    });
  });

  async function mudarStatus(e) {
    const novo = e.target.value;
    meuStatus = novo;
    localStorage.setItem("pontolan_status", novo);
    try {
      await onstatus(novo);
    } catch {
      // App callback surfaces errors as a toast.
    }
  }
  let filtro = $state("");
  let abaFiltro = $state("todos"); // 'todos' | 'online' | 'nao_lidas' | 'favoritos'

  const visiveis = $derived(
    conversas.filter((c) => {
      if (abaFiltro === "online" && !c.online) return false;
      if (abaFiltro === "nao_lidas" && !(c.nao_lidas > 0)) return false;
      if (abaFiltro === "favoritos" && !favoritos.includes(c.nome)) return false;
      if (filtro.trim() && !c.nome.toLowerCase().includes(filtro.trim().toLowerCase())) {
        return false;
      }
      return true;
    }),
  );

  const nomeSelf = $derived(status?.nome || t('esta máquina'));
  const fingerprint = $derived(status?.fingerprint || "");
  const fpCurto = $derived(
    fingerprint ? fingerprint.slice(0, 12) : t('sem identidade'),
  );

  async function abrirNova(e) {
    e?.preventDefault();
    const nome = alvo.trim();
    if (!nome || buscando) return;
    buscando = true;
    try {
      const ok = await onnova(nome);
      if (ok) alvo = "";
    } finally {
      buscando = false;
    }
  }

  function previa(c) {
    if (c.previa) return c.previa;
    return c.online ? t('online — pronto para conversar') : t('offline');
  }
</script>

<aside class="sidebar">
  <div class="brand" style="padding:18px 16px 10px;position:relative;justify-content:space-between">
    <div class="brand-text">
      <h1 style="font-size:20px;font-weight:700;color:var(--text);letter-spacing:-0.01em">{t('Conversas')}</h1>
    </div>
    <button
      type="button"
      class="btn-mais"
      onclick={() => (menuMaisAberto = !menuMaisAberto)}
      title="{t('Mais ações')}"
      aria-label="{t('Mais ações')}"
      aria-haspopup="menu"
      aria-expanded={menuMaisAberto}
    >
      +
    </button>
    {#if menuMaisAberto}
      <button
        type="button"
        class="menu-backdrop"
        tabindex="-1"
        aria-label="{t('Fechar')}"
        onclick={() => (menuMaisAberto = false)}
      ></button>
      <div class="menu-mais" role="menu" aria-label="{t('Mais ações')}">
        <button
          type="button"
          class="menu-mais-item"
          role="menuitem"
          onclick={() => {
            menuMaisAberto = false;
            ondescobrir();
          }}
        >
          <span aria-hidden="true">🔍</span> {t('Descobrir na rede')}
        </button>
        <button
          type="button"
          class="menu-mais-item"
          role="menuitem"
          onclick={() => {
            menuMaisAberto = false;
            onsalas();
          }}
        >
          <span aria-hidden="true">👥</span> {t('Novo grupo (Salas)')}
        </button>
        <button
          type="button"
          class="menu-mais-item"
          role="menuitem"
          onclick={() => {
            menuMaisAberto = false;
            onbroadcast();
          }}
        >
          <span aria-hidden="true">📢</span> {t('Enviar aviso para todos')}
        </button>
        <button
          type="button"
          class="menu-mais-item"
          role="menuitem"
          onclick={() => {
            menuMaisAberto = false;
            onnotas();
          }}
        >
          <span aria-hidden="true">📝</span> {t('Notas e lembretes')}
        </button>
        <button
          type="button"
          class="menu-mais-item"
          role="menuitem"
          onclick={() => {
            menuMaisAberto = false;
            ongrupo();
          }}
        >
          <span aria-hidden="true">📹</span> {t('Chamada em grupo')}
        </button>
        <button
          type="button"
          class="menu-mais-item"
          role="menuitem"
          onclick={() => {
            menuMaisAberto = false;
            onbusca();
          }}
        >
          <span aria-hidden="true">🔎</span> {t('Buscar no histórico (Ctrl+K)')}
        </button>
      </div>
    {/if}
  </div>

  <div class="novo" style="margin:0 16px 12px;position:relative">
    <svg
      viewBox="0 0 24 24"
      width="16"
      height="16"
      fill="none"
      stroke="var(--muted-2)"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      style="position:absolute;left:12px;top:50%;transform:translateY(-50%);pointer-events:none"
      aria-hidden="true"
    >
      <circle cx="11" cy="11" r="8" />
      <path d="m21 21-4.3-4.3" />
    </svg>
    <input
      bind:value={filtro}
      placeholder="{t('Buscar contatos...')}"
      aria-label="{t('Buscar contatos')}"
      autocomplete="off"
      spellcheck="false"
      style="border-radius:10px;padding:9px 12px 9px 36px;background:var(--panel);border:1px solid var(--border)"
    />
  </div>

  <div class="filtros-rapidos" role="tablist" aria-label="{t('Filtrar conversas')}">
    <button
      type="button"
      class="filtro-pill"
      class:ativo={abaFiltro === "todos"}
      onclick={() => (abaFiltro = "todos")}
    >
      {t('Todos')}
    </button>
    <button
      type="button"
      class="filtro-pill"
      class:ativo={abaFiltro === "online"}
      onclick={() => (abaFiltro = "online")}
    >
      {t('Online')}
    </button>
    <button
      type="button"
      class="filtro-pill"
      class:ativo={abaFiltro === "nao_lidas"}
      onclick={() => (abaFiltro = "nao_lidas")}
    >
      {t('Não lidas')}
    </button>
    <button
      type="button"
      class="filtro-pill"
      class:ativo={abaFiltro === "favoritos"}
      onclick={() => (abaFiltro = "favoritos")}
      title="{t('Favoritos')}"
    >
      ⭐
    </button>
  </div>

  <ul class="lista">
    {#each [...visiveis].sort((a, b) => Number(favoritos.includes(b.nome)) - Number(favoritos.includes(a.nome))) as c (c.nome)}
      <li
        style="position:relative"
        oncontextmenu={(e) => abrirMenuConv(e, c.nome)}
      >
        <button
          class="conv"
          class:active={c.nome === atual}
          onclick={() => onabrir(c.nome)}
          ondragover={(e) => {
            e.preventDefault()
            if (c.nome !== atual) onabrir(c.nome)
          }}
        >
          <div class="conv-avatar">
            <div class="avatar" style="overflow:hidden;padding:0">
              {#if avatares[c.nome]}
                <img
                  src={avatares[c.nome]}
                  alt={c.nome}
                  style="width:100%;height:100%;object-fit:cover;display:block"
                />
              {:else}
                {iniciais(c.nome)}
              {/if}
            </div>
            <span class="dot" class:online={!!c.online}></span>
          </div>
          <div class="conv-body">
            <div class="conv-top">
              <span class="conv-nome">{c.nome}</span>
              <span class="conv-hora">{c.ts ? hora(c.ts) : ""}</span>
            </div>
            <span class="conv-prev">{previa(c)}</span>
          </div>
          {#if c.nao_lidas > 0}
            <span class="unread">{c.nao_lidas > 99 ? "99+" : c.nao_lidas}</span>
          {/if}
        </button>
        <div class="conv-actions-float">
          <button
            type="button"
            onclick={(e) => alternarFavorito(e, c.nome)}
            title={favoritos.includes(c.nome) ? t('Remover dos favoritos') : t('Favoritar no topo')}
            style="border:none;background:transparent;cursor:pointer;font-size:13px;padding:2px 4px;opacity:{favoritos.includes(c.nome) ? 1 : 0.35}"
          >
            {favoritos.includes(c.nome) ? '⭐' : '☆'}
          </button>
          <button
            type="button"
            onclick={(e) => abrirMenuConv(e, c.nome)}
            title="{t('Opções da conversa')}"
            aria-label="{t('Opções da conversa')}"
            class="btn-conv-more"
          >
            ⋮
          </button>
        </div>
      </li>
    {:else}
      <li class="desc-item" style="padding:12px 16px">
        <div class="info">
          <strong>
            {filtro.trim() || abaFiltro !== "todos" ? t('nada encontrado') : t('nenhuma conversa')}
          </strong>
          <span>
            {#if filtro.trim()}
              {t('nenhum nome com “')}{filtro.trim()}”
            {:else if abaFiltro !== "todos"}
              {t('nenhuma conversa com esse filtro')}
            {:else}
              {t('clique no botão + acima para descobrir PCs na rede')}
            {/if}
          </span>
        </div>
      </li>
    {/each}
  </ul>

  <div class="self self-footer">
    <button
      type="button"
      class="avatar"
      onclick={onconfig}
      title="{t('Clique para escolher ou tirar foto de perfil')}"
      aria-label="{t('Alterar foto de perfil')}"
      style="overflow:hidden;padding:0;border:none;cursor:pointer;position:relative;width:34px;height:34px;flex:0 0 34px;font-size:12px"
    >
      {#if meuAvatar}
        <img
          src={meuAvatar}
          alt={nomeSelf}
          style="width:100%;height:100%;object-fit:cover;display:block"
        />
      {:else}
        {iniciais(nomeSelf)}
      {/if}
    </button>
    <div class="self-info">
      <span class="self-nome" style="font-size:13px">{nomeSelf}</span>
      <select
        value={meuStatus}
        onchange={mudarStatus}
        aria-label="{t('Status do setor')}"
        style="margin-top:2px;font-size:11px;padding:1px 4px;border-radius:5px;border:1px solid var(--border);background:var(--panel);color:var(--muted);width:fit-content"
      >
        <option value="disponivel">{t('Disponível')}</option>
        <option value="ocupado">{t('Ocupado')}</option>
        <option value="ausente">{t('Ausente')}</option>
      </select>
    </div>
    <span
      class="dot"
      style={`background:${coresStatus[meuStatus] || "#0dbd8b"}`}
      title={t('Status: {status}', { status: t(meuStatus) })}
    ></span>
  </div>
</aside>

{#if menuConv}
  <button
    type="button"
    class="ctx-backdrop"
    tabindex="-1"
    aria-label="{t('Fechar')}"
    onclick={() => (menuConv = null)}
  ></button>
  <div
    class="ctx-menu"
    role="menu"
    aria-label="{t('Mais ações')}"
    style={`left:${menuConv.x}px;top:${menuConv.y}px`}
  >
    <button
      type="button"
      class="ctx-item"
      role="menuitem"
      onclick={(e) => {
        const n = menuConv.nome;
        menuConv = null;
        alternarFavorito(e, n);
      }}
    >
      {favoritos.includes(menuConv.nome) ? t('☆ Remover favorito') : t('⭐ Favoritar no topo')}
    </button>
    <button
      type="button"
      class="ctx-item"
      role="menuitem"
      onclick={() => {
        const n = menuConv.nome;
        menuConv = null;
        onlimpar(n);
      }}
    >
      {t('🧹 Limpar mensagens')}
    </button>
    <button
      type="button"
      class="ctx-item perigo"
      role="menuitem"
      onclick={() => {
        confirmarApagar = menuConv.nome;
        menuConv = null;
      }}
    >
      {t('🗑️ Apagar conversa')}
    </button>
  </div>
{/if}

{#if confirmarApagar}
  <div class="ctx-confirm-overlay">
    <button
      type="button"
      class="ctx-confirm-backdrop"
      tabindex="-1"
      aria-label="{t('Fechar')}"
      onclick={() => (confirmarApagar = null)}
    ></button>
    <div
      class="ctx-confirm-box"
      role="dialog"
      aria-modal="true"
      aria-labelledby="apagar-conversa-titulo"
    >
      <h4 id="apagar-conversa-titulo" style="margin:0 0 8px;font-size:15px">{t('🗑️ Apagar conversa?')}</h4>
      <p style="margin:0 0 14px;font-size:13px;color:var(--muted)">
        {t('A conversa com')} <strong>{confirmarApagar}</strong> {t('será apagada e removida da lista. Se quiser conversar de novo depois, basta adicionar novamente em')} <strong>{t('+ → Descobrir na rede')}</strong> {t('ou na')} <strong>{t('Agenda')}</strong>.
      </p>
      <div style="display:flex;justify-content:flex-end;gap:8px">
        <button type="button" class="btn-ghost" onclick={() => (confirmarApagar = null)}>
          {t('Cancelar')}
        </button>
        <button
          type="button"
          class="btn perigo"
          onclick={() => {
            const n = confirmarApagar;
            confirmarApagar = null;
            onapagar(n);
          }}
        >
          {t('Apagar conversa')}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .btn-mais {
    width: 30px;
    height: 30px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--panel);
    color: var(--text);
    font-size: 19px;
    line-height: 1;
    cursor: pointer;
    transition: background 0.15s, border-color 0.15s, color 0.15s;
  }
  .btn-mais:hover,
  .btn-mais[aria-expanded='true'] {
    color: var(--accent);
    border-color: var(--accent);
    background: var(--bg-soft);
  }
  .menu-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1290;
    padding: 0;
    border: 0;
    background: transparent;
    cursor: default;
  }
  .menu-mais {
    position: absolute;
    top: calc(100% - 2px);
    right: 12px;
    z-index: 1300;
    min-width: 232px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    box-shadow: 0 16px 40px rgba(15, 23, 42, 0.22);
  }
  .menu-mais-item {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-size: 13px;
    font-weight: 500;
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
  }
  .menu-mais-item:hover {
    background: var(--bg-soft);
  }
  .filtros-rapidos {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 16px 10px;
  }
  .filtro-pill {
    padding: 4px 10px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted);
    background: var(--bg-soft);
    border: 1px solid var(--border);
    cursor: pointer;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .filtro-pill:hover {
    color: var(--text);
    border-color: var(--accent);
  }
  .filtro-pill.ativo {
    background: var(--accent-soft);
    color: var(--accent);
    border-color: var(--accent);
  }
  .conv-actions-float {
    position: absolute;
    right: 6px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .btn-conv-more {
    border: none;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    font-size: 15px;
    line-height: 1;
    padding: 2px 5px;
    border-radius: 6px;
    opacity: 0.55;
  }
  .btn-conv-more:hover {
    opacity: 1;
    background: var(--bg-soft);
  }
  .ctx-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1200;
    padding: 0;
    border: 0;
    background: transparent;
    cursor: default;
  }
  .ctx-menu {
    position: fixed;
    z-index: 1201;
    min-width: 190px;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 6px;
    box-shadow: 0 12px 30px rgba(15, 23, 42, 0.18);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .ctx-item {
    border: none;
    background: transparent;
    color: var(--text);
    text-align: left;
    padding: 8px 10px;
    border-radius: 7px;
    font-size: 13px;
    cursor: pointer;
    font-weight: 500;
  }
  .ctx-item:hover {
    background: var(--bg-soft);
  }
  .ctx-item.perigo {
    color: #dc2626;
  }
  .ctx-confirm-overlay {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    z-index: 1250;
  }
  .ctx-confirm-backdrop {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    background: rgba(15, 23, 42, 0.55);
    cursor: default;
  }
  .ctx-confirm-box {
    position: relative;
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 18px 20px;
    width: 380px;
    max-width: 92vw;
    box-shadow: 0 20px 50px rgba(15, 23, 42, 0.25);
  }
</style>
