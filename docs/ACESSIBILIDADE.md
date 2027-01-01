# Accessibility Audit — PontoLAN

> Read-only audit of `src/App.svelte`, `src/app.css` and `src/lib/components/`.

| Criterion | Status | Where it was checked | Note |
| --- | --- | --- | --- |
| Minimum 4.5:1 contrast on main text and buttons | **PASS** | `src/app.css` (dark theme `#0b0f14` / `#11161d` with text `#f3f6fa` and accent `#0dbd8b`) | Main text and primary buttons keep high contrast. |
| Visible focus on all controls | **PENDING** | `src/app.css` (`.novo input:focus` L201, `.composer textarea:focus` L732, `.campo input:focus` L853) | There is `:focus` for inputs, but a global `:focus-visible` rule for buttons and links is missing. |
| Logical tab order in the conversation and modals | **PASS** | `src/lib/components/Sidebar.svelte`, `Chat.svelte`, `Modal.svelte` | DOM flow follows the visual order from left to right and top to bottom. |
| `aria-label` on icon-only buttons | **PASS** | `Chat.svelte` (L146 phone, L155 camera, L231 attach, L249 send) and `Modal.svelte` (L35 close) | All main icon buttons have a descriptive `aria-label`. |
| Minimum 32×32 px touch target | **PENDING** | `src/app.css` and `src/lib/components/CallModal.svelte` (L286–305) | Main buttons meet it, but `.icon` buttons must ensure `min-width: 32px; min-height: 32px`. |
| Modals with `role="dialog"`, `aria-modal`, and closing via `Esc` | **PASS** / **PENDING** | `Modal.svelte` (L14 `Escape`, L29 `role="dialog"`, L30 `aria-modal="true"`) | `Modal.svelte` is complete; `CallModal.svelte` (L164–211) still lacks `role="dialog"` and closing via `Esc`. |
| Error messages announced (`aria-live` on toasts) | **PASS** | `src/App.svelte` (L406 `<div class="toasts" aria-live="polite">`) | Toasts are announced by screen readers. |
