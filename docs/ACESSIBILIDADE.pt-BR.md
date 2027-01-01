# Auditoria de Acessibilidade — PontoLAN

> Revisão de `src/App.svelte`, `src/app.css` e `src/lib/components/`.

| Critério | Status | Onde foi verificado | Observação |
| --- | --- | --- | --- |
| Contraste mínimo 4.5:1 em textos e botões principais | **PASS** | `src/app.css` (temas claro e escuro) | Textos principais e botões primários mantêm alto contraste. `prefers-contrast: more` reforça bordas, texto e anéis de foco. |
| Foco visível em todos os controles | **PASS** | `src/app.css` (`:focus-visible`) | Anel de foco global para botões, links, `[role='button']` e qualquer `[tabindex]` focável. |
| Movimento reduzido | **PASS** | `src/app.css` (`@media (prefers-reduced-motion: reduce)`) | Animações e transições são suprimidas para quem pede menos movimento. |
| Ordem de tabulação lógica na conversa e nos modais | **PASS** | `src/lib/components/Sidebar.svelte`, `Chat.svelte`, `Modal.svelte` | Fluxo DOM segue a ordem visual da esquerda para a direita e de cima para baixo. |
| `aria-label` nos botões só de ícone | **PASS** | `Chat.svelte`, `Modal.svelte`, `Sidebar.svelte` | Todos os botões de ícone principais possuem `aria-label` descritivo. |
| Imagens e popups clicáveis | **PASS** | `Chat.svelte`, `PopupNotif.svelte` | Prévias de imagem e o popup de notificação são botões reais ou têm papel interativo com teclado; o lightbox fecha com clique ou `Esc`. |
| Área de toque mínima de 32×32 px | **PASS** | `src/app.css` | `.icon` e `.btn-icone` garantem `min-width` e `min-height` de 32 px. |
| Modais com `role="dialog"`, `aria-modal` e fechamento por `Esc` | **PASS** | `Modal.svelte`, `CallModal.svelte`, `TermosModal.svelte`, `Chat.svelte`, `Sidebar.svelte`, `RemoteModal.svelte` | Diálogos declaram papel e rótulo; `Esc` fecha conversa, chamada, termos, apagar mensagem e confirmação. A tela remota é uma superfície acessível `role="application"` com foco por teclado. |
| Mensagens de erro anunciadas (`aria-live` nos toasts) | **PASS** | `src/App.svelte` (`toasts` com `aria-live="polite"`) | Toasts são anunciados por leitores de tela. |
| Avisos de acessibilidade do Svelte | **PASS** | `npm run build` | O build de produção termina sem avisos de a11y do `vite-plugin-svelte`. |
