# Auditoria de Acessibilidade — PontoLAN

> Auditoria somente leitura em `src/App.svelte`, `src/app.css` e `src/lib/components/`.

| Critério | Status | Onde foi verificado | Observação |
| --- | --- | --- | --- |
| Contraste mínimo 4.5:1 em textos e botões principais | **PASS** | `src/app.css` (tema escuro `#0b0f14` / `#11161d` com texto `#f3f6fa` e acento `#0dbd8b`) | Textos principais e botões primários mantêm alto contraste. |
| Foco visível em todos os controles | **PENDENTE** | `src/app.css` (`.novo input:focus` L201, `.composer textarea:focus` L732, `.campo input:focus` L853) | Há `:focus` para inputs, mas falta regra global `:focus-visible` para botões e links. |
| Ordem de tabulação lógica na conversa e nos modais | **PASS** | `src/lib/components/Sidebar.svelte`, `Chat.svelte`, `Modal.svelte` | Fluxo DOM segue a ordem visual da esquerda para a direita e de cima para baixo. |
| `aria-label` nos botões só de ícone | **PASS** | `Chat.svelte` (L146 telefone, L155 câmera, L231 anexo, L249 enviar) e `Modal.svelte` (L35 fechar) | Todos os botões de ícone principais possuem `aria-label` descritivo. |
| Área de toque mínima de 32×32 px | **PENDENTE** | `src/app.css` e `src/lib/components/CallModal.svelte` (L286–305) | Botões principais atendem, mas botões `.icon` devem garantir `min-width: 32px; min-height: 32px`. |
| Modais com `role="dialog"`, `aria-modal` e fechamento por `Esc` | **PASS** / **PENDENTE** | `Modal.svelte` (L14 `Escape`, L29 `role="dialog"`, L30 `aria-modal="true"`) | `Modal.svelte` está completo; `CallModal.svelte` (L164–211) ainda não possui `role="dialog"` nem fechamento por `Esc`. |
| Mensagens de erro anunciadas (`aria-live` nos toasts) | **PASS** | `src/App.svelte` (L406 `<div class="toasts" aria-live="polite">`) | Toasts são anunciados por leitores de tela. |

