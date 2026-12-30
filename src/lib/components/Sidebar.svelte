<script>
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
  let confirmarApagar = $state(null); // nome da conversa
  let menuMaisAberto = $state(false);
  let menuFiltroAberto = $state(false);
  const opcoesFiltro = [
    { valor: "todos", rotulo: "Todas as conversas" },
    { valor: "online", rotulo: "Somente online" },
    { valor: "nao_lidas", rotulo: "Não lidas" },
    { valor: "favoritos", rotulo: "Favoritas" },
  ];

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

  function mudarStatus(e) {
    meuStatus = e.target.value;
    localStorage.setItem("pontolan_status", meuStatus);
  }
  let filtro = $state("");
  let abaFiltro = $state("todos"); // 'todos' | 'online' | 'nao_lidas' | 'favoritos'
  const rotuloFiltro = $derived(
    opcoesFiltro.find((o) => o.valor === abaFiltro)?.rotulo || "Todas as conversas",
  );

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

  const nomeSelf = $derived(status?.nome || "esta máquina");
  const fingerprint = $derived(status?.fingerprint || "");
  const fpCurto = $derived(
    fingerprint ? fingerprint.slice(0, 12) : "sem identidade",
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
    return c.online ? "online — pronto para conversar" : "offline";
  }
</script>

<aside class="sidebar">
  <div class="brand" style="padding:18px 16px 10px;position:relative;justify-content:space-between">
    <div class="brand-text">
      <h1 style="font-size:20px;font-weight:700;color:var(--text);letter-spacing:-0.01em">Conversas</h1>
    </div>
    <button
      type="button"
      class="btn-mais"
      onclick={() => (menuMaisAberto = !menuMaisAberto)}
      title="Mais ações"
      aria-label="Mais ações"
      aria-haspopup="menu"
      aria-expanded={menuMaisAberto}
    >
      +
    </button>
    {#if menuMaisAberto}
      <div class="menu-backdrop" onclick={() => (menuMaisAberto = false)}></div>
      <div class="menu-mais" role="menu" aria-label="Mais ações">
        <button
          type="button"
          class="menu-mais-item"
          role="menuitem"
          onclick={() => {
            menuMaisAberto = false;
            ondescobrir();
          }}
        >
          <span aria-hidden="true">🔍</span> Descobrir na rede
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
          <span aria-hidden="true">👥</span> Novo grupo (Salas)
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
          <span aria-hidden="true">📢</span> Enviar aviso para todos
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
          <span aria-hidden="true">📝</span> Notas e lembretes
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
          <span aria-hidden="true">📹</span> Chamada em grupo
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
          <span aria-hidden="true">🔎</span> Buscar no histórico (Ctrl+K)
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
      placeholder="Buscar contatos..."
      aria-label="Buscar contatos"
      autocomplete="off"
      spellcheck="false"
      style="border-radius:10px;padding:9px 12px 9px 36px;background:var(--panel);border:1px solid var(--border)"
    />
  </div>

  <div class="filtros-rapidos" style="position:relative">
    <button
      type="button"
      class="filtro-btn"
      onclick={() => (menuFiltroAberto = !menuFiltroAberto)}
      aria-haspopup="menu"
      aria-expanded={menuFiltroAberto}
      aria-label="Filtrar conversas"
    >
      <svg
        viewBox="0 0 24 24"
        width="14"
        height="14"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
      >
        <polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3" />
      </svg>
      <span>{rotuloFiltro}</span>
      <span class="filtro-seta" aria-hidden="true">▾</span>
    </button>
    {#if menuFiltroAberto}
      <div class="menu-backdrop" onclick={() => (menuFiltroAberto = false)}></div>
      <div class="filtro-menu" role="menu" aria-label="Filtrar conversas">
        {#each opcoesFiltro as opcao (opcao.valor)}
          <button
            type="button"
            class="filtro-opcao"
            class:ativo={abaFiltro === opcao.valor}
            role="menuitemradio"
            aria-checked={abaFiltro === opcao.valor}
            onclick={() => {
              abaFiltro = opcao.valor;
              menuFiltroAberto = false;
            }}
          >
            <span>{opcao.rotulo}</span>
            {#if abaFiltro === opcao.valor}
              <span aria-hidden="true">✓</span>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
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
            title={favoritos.includes(c.nome) ? 'Remover dos favoritos' : 'Favoritar no topo'}
            style="border:none;background:transparent;cursor:pointer;font-size:13px;padding:2px 4px;opacity:{favoritos.includes(c.nome) ? 1 : 0.35}"
          >
            {favoritos.includes(c.nome) ? '⭐' : '☆'}
          </button>
          <button
            type="button"
            onclick={(e) => abrirMenuConv(e, c.nome)}
            title="Opções da conversa"
            aria-label="Opções da conversa"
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
            {filtro.trim() || abaFiltro !== "todos" ? "nada encontrado" : "nenhuma conversa"}
          </strong>
          <span>
            {#if filtro.trim()}
              nenhum nome com “{filtro.trim()}”
            {:else if abaFiltro !== "todos"}
              nenhuma conversa com esse filtro
            {:else}
              clique no botão + acima para descobrir PCs na rede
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
      title="Clique para escolher ou tirar foto de perfil"
      aria-label="Alterar foto de perfil"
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
        aria-label="Status do setor"
        style="margin-top:2px;font-size:11px;padding:1px 4px;border-radius:5px;border:1px solid var(--border);background:var(--panel);color:var(--muted);width:fit-content"
      >
        <option value="disponivel">Disponível</option>
        <option value="ocupado">Ocupado</option>
        <option value="ausente">Ausente</option>
      </select>
    </div>
    <span
      class="dot"
      style={`background:${coresStatus[meuStatus] || "#0dbd8b"}`}
      title={`Status: ${meuStatus}`}
    ></span>
  </div>
</aside>

{#if menuConv}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="ctx-backdrop" onclick={() => (menuConv = null)}>
    <div
      class="ctx-menu"
      style={`left:${menuConv.x}px;top:${menuConv.y}px`}
      onclick={(e) => e.stopPropagation()}
    >
      <button
        type="button"
        class="ctx-item"
        onclick={(e) => {
          const n = menuConv.nome;
          menuConv = null;
          alternarFavorito(e, n);
        }}
      >
        {favoritos.includes(menuConv.nome) ? '☆ Remover favorito' : '⭐ Favoritar no topo'}
      </button>
      <button
        type="button"
        class="ctx-item"
        onclick={() => {
          const n = menuConv.nome;
          menuConv = null;
          onlimpar(n);
        }}
      >
        🧹 Limpar mensagens
      </button>
      <button
        type="button"
        class="ctx-item perigo"
        onclick={() => {
          confirmarApagar = menuConv.nome;
          menuConv = null;
        }}
      >
        🗑️ Apagar conversa
      </button>
    </div>
  </div>
{/if}

{#if confirmarApagar}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="ctx-confirm-overlay" onclick={() => (confirmarApagar = null)}>
    <div class="ctx-confirm-box" onclick={(e) => e.stopPropagation()}>
      <h4 style="margin:0 0 8px;font-size:15px">🗑️ Apagar conversa?</h4>
      <p style="margin:0 0 14px;font-size:13px;color:var(--muted)">
        A conversa com <strong>{confirmarApagar}</strong> será apagada e removida da lista. Se quiser conversar de novo depois, basta adicionar novamente em <strong>+ → Descobrir na rede</strong> ou na <strong>Agenda</strong>.
      </p>
      <div style="display:flex;justify-content:flex-end;gap:8px">
        <button type="button" class="btn-ghost" onclick={() => (confirmarApagar = null)}>
          Cancelar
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
          Apagar conversa
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .filtros-rapidos {
    display: flex;
    align-items: center;
    padding: 0 16px 10px;
  }
  .btn-mais {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--panel);
    color: var(--text);
    font-size: 20px;
    line-height: 1;
    cursor: pointer;
    display: grid;
    place-items: center;
    transition: border-color 0.15s, color 0.15s, background 0.15s;
  }
  .btn-mais:hover {
    border-color: var(--accent);
    color: var(--accent);
    background: var(--bg-soft);
  }
  .menu-backdrop {
    position: fixed;
    inset: 0;
    z-index: 1200;
    background: transparent;
  }
  .menu-mais {
    position: absolute;
    top: 48px;
    right: 16px;
    width: 238px;
    z-index: 1201;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 6px;
    box-shadow: 0 14px 34px rgba(15, 23, 42, 0.18);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .menu-mais-item {
    display: flex;
    align-items: center;
    gap: 8px;
    border: none;
    background: transparent;
    color: var(--text);
    padding: 9px 10px;
    border-radius: 8px;
    font-size: 13px;
    font-weight: 500;
    text-align: left;
    cursor: pointer;
  }
  .menu-mais-item:hover {
    background: var(--bg-soft);
  }
  .filtro-btn {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 11px;
    border-radius: 10px;
    font-size: 12px;
    font-weight: 600;
    color: var(--muted);
    background: var(--bg-soft);
    border: 1px solid var(--border);
    cursor: pointer;
    transition: background 0.15s, color 0.15s, border-color 0.15s;
  }
  .filtro-btn:hover {
    color: var(--text);
    border-color: var(--accent);
  }
  .filtro-seta {
    margin-left: auto;
    font-size: 11px;
    opacity: 0.7;
  }
  .filtro-menu {
    position: absolute;
    top: 36px;
    left: 0;
    right: 0;
    z-index: 1201;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 6px;
    box-shadow: 0 12px 30px rgba(15, 23, 42, 0.18);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .filtro-opcao {
    display: flex;
    align-items: center;
    justify-content: space-between;
    border: none;
    background: transparent;
    color: var(--text);
    text-align: left;
    padding: 8px 10px;
    border-radius: 7px;
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
  }
  .filtro-opcao:hover {
    background: var(--bg-soft);
  }
  .filtro-opcao.ativo {
    color: var(--accent);
    background: var(--accent-soft);
    font-weight: 700;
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
  }
  .ctx-menu {
    position: fixed;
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
    background: rgba(15, 23, 42, 0.55);
    display: grid;
    place-items: center;
    z-index: 1250;
  }
  .ctx-confirm-box {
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
