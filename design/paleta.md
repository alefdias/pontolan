# Color Palette — PontoLAN

Dark theme inspired by modern messaging interfaces, with a green accent for online status, primary actions and visual identity.

## Surfaces and Backgrounds

| Token | Hex | Role |
| --- | --- | --- |
| `bg-primary` | `#0b0f14` | Main window background and icon starting gradient |
| `bg-secondary` | `#11161d` | Side panels, bars and icon ending gradient |
| `bg-elevated` | `#171e28` | Cards, modals, context menus and received bubbles |
| `bg-hover` | `#1e2733` | Hover state for list items and secondary buttons |
| `border-subtle` | `#242f3d` | Subtle dividers between panels, inputs and borders |

## Accent and Brand

| Token | Hex | Role |
| --- | --- | --- |
| `accent-primary` | `#0dbd8b` | Main brand color, icon, action buttons and sent messages |
| `accent-hover` | `#0aa67a` | Hover state on accent elements |
| `accent-muted` | `#0dbd8b26` | Translucent background for active selection and badges |

## Text

| Token | Hex | Role |
| --- | --- | --- |
| `text-primary` | `#f3f6fa` | Titles, machine names and main text |
| `text-secondary` | `#9aa8b8` | Subtitles, timestamps, IPs and secondary text |
| `text-muted` | `#637282` | Placeholders and discreet metadata |

## Semantic States

| Token | Hex | Role |
| --- | --- | --- |
| `status-online` | `#0dbd8b` | Machine reachable on the local network (port 47800/TCP) |
| `status-queued` | `#e5a93c` | Message in the outbox queue (machine offline) |
| `status-danger` | `#e5534b` | Connection error or fingerprint change alert (TOFU) |
