# Style Guide — PontoLAN

Visual reference to check the real interface against the screens in `design/telas/`.

## Palette
Use exactly the tokens from [paleta.md](paleta.md), highlighting the green `#0dbd8b` on a dark background (`#0b0f14` / `#11161d`).

## Spacing Scale
- `4px` — micro-spacing (between icon and badge, thin inner padding)
- `8px` — compact spacing (between list items, buttons in a bar)
- `12px` — default inner spacing for cards, inputs and bubbles
- `16px` — panel and header padding
- `24px` — spacing for modals and main sections

## Typography
- Family: `Inter, "Segoe UI", system-ui, -apple-system, sans-serif`
- Modal / conversation titles: `18px` (`font-weight: 600`)
- Main text (messages, contacts): `14px` (`line-height: 1.45`)
- Metadata (time, IP, status): `12px` (`#9aa8b8` or `#637282`)

## Border Radii
- `6px` — inputs and secondary buttons
- `8px` — file cards, active sidebar items
- `12px` — message bubbles and modals
- `9999px` — status indicators (online/offline) and badges

## States and Accessibility
- **Minimum button height:** `32px` (comfortable click targets).
- **Hover:** `#1e2733` background on neutral items; `#0aa67a` on primary buttons (`#0dbd8b`).
- **Visible focus:** `2px solid #0dbd8b` outline with `outline-offset: 2px`.
- **Disabled:** `opacity: 0.45`, `cursor: not-allowed`.
- **Minimum contrast:** `4.5:1` for normal text (`#f3f6fa` on `#0b0f14`/`#11161d`/`#171e28`; `#0b0f14` on `#0dbd8b`).
