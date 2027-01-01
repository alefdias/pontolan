# Accessibility Audit — PontoLAN

> Review of `src/App.svelte`, `src/app.css`, and `src/lib/components/`.

| Criterion | Status | Where it was checked | Note |
| --- | --- | --- | --- |
| Minimum 4.5:1 contrast on main text and buttons | **PASS** | `src/app.css` (light and dark themes) | Main text and primary buttons keep high contrast. `prefers-contrast: more` strengthens borders, text, and focus rings. |
| Visible focus on all controls | **PASS** | `src/app.css` (`:focus-visible`) | Global focus ring for buttons, links, `[role='button']`, and any focusable `[tabindex]`. |
| Reduced motion | **PASS** | `src/app.css` (`@media (prefers-reduced-motion: reduce)`) | Animations and transitions are suppressed for users who request less motion. |
| Logical tab order in the conversation and modals | **PASS** | `src/lib/components/Sidebar.svelte`, `Chat.svelte`, `Modal.svelte` | DOM flow follows the visual order from left to right and top to bottom. |
| `aria-label` on icon-only buttons | **PASS** | `Chat.svelte`, `Modal.svelte`, `Sidebar.svelte` | All main icon buttons have a descriptive `aria-label`. |
| Clickable images and popups | **PASS** | `Chat.svelte`, `PopupNotif.svelte` | Image previews and the notification popup are real buttons or have an interactive role with keyboard handlers; lightbox closes with click or `Esc`. |
| Minimum 32×32 px touch target | **PASS** | `src/app.css` | `.icon` and `.btn-icone` enforce `min-width` and `min-height` of 32 px. |
| Modals with `role="dialog"`, `aria-modal`, and closing via `Esc` | **PASS** | `Modal.svelte`, `CallModal.svelte`, `TermosModal.svelte`, `Chat.svelte`, `Sidebar.svelte`, `RemoteModal.svelte` | Dialogs declare their role and label; `Esc` closes the conversation, call, terms, delete-message, and confirm dialogs. The remote screen is an accessible `role="application"` surface with keyboard focus. |
| Error messages announced (`aria-live` on toasts) | **PASS** | `src/App.svelte` (`toasts` with `aria-live="polite"`) | Toasts are announced by screen readers. |
| Svelte accessibility warnings | **PASS** | `npm run build` | Production build completes without `vite-plugin-svelte` a11y warnings. |
