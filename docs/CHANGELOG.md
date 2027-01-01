# Changelog — PontoLAN

## [0.9.20] — 2026-12-30

### Added
- **AGPL-3.0-or-later** licensing across the whole project, with the source code available at https://github.com/alefdias/pontolan.
- Terms of Use and Privacy Policy in pt-BR, English and Español, with mandatory acceptance only after scrolling to the end (app and Inno Setup installer).
- Windows installers in three languages (`PortugueseBR`, `English`, `Spanish`; MSI `pt-BR`, `en-US`, `es-ES`).
- Screenshots of every app screen in the README (`docs/screenshots/`).
- Bundled Noto Color Emoji font (OFL license) for consistent emojis on Windows.
- **Create conversation** button in the Address Book to open a chat with a registered contact.

### Changed
- Simplified Address Book, without contact editing or Wake-on-LAN through the UI.

### Fixed
- MSI installer (WiX) failed with `LGHT0311` (code page 1252) because of the UTF-8 BOM in the terms file; the combined file is now saved without a BOM.

## [0.9.19] — 2026-12-30

### Added
- Portuguese pixel effect search: localized names, categories and tags for all 244 effects in pt-BR, EN and ES. You can search for `fogo`, `raio`, `coração`, `explosão`, `chuva` etc. without knowing the original English name.
- Language selector in Settings (`pt-BR`, `en`, `es`) that immediately switches the entire interface, menus, buttons, toasts, notifications, search and effect names/tags, without restarting the app.
- Automatic system language detection on first install: systems in Portuguese or Brazilian time zone use `pt-BR`, Spanish systems use `es`, others use `en`; manual choice takes precedence and is saved in `pontolan_idioma`.

### Fixed
- Emoji count in the 0.9.18 changelog: 631 emojis (not 629).

## [0.9.18] — 2026-12-30

### Added
- Pixel effects from the `patch-gg/pixelfx` project (244 effects, MIT license) in chat: ✨ button in the composer, catalog with categories and search, animated preview and sending to the conversation.
- Sent effects appear as an animated card on both sides (`[fx:<id>]`) and can be replayed or paused.
- Emoji picker expanded from 20 to 631 emojis in 9 categories, with Portuguese search and local catalog (works offline).
- pixelfx license attribution in `src/lib/pixelfx/LICENSE` and `src/lib/pixelfx/NOTICE.md`.

### Changed
- Conversation previews, history search and notifications show the effect name (e.g. `✨ Effect: confetti`) instead of the `[fx:...]` code.

## [0.9.17] — 2026-12-30

### Fixed
- Reactions no longer appear as code in history: conversation previews show the reaction emoji (e.g. `🙏 Reaction`) instead of `[react:...]`.
- Edits, deletions, votes and internal confirmations no longer clutter conversation previews and history search results.

## [0.9.16] — 2026-12-30

### Changed
- Conversation list filters return to button format (All, Online, Unread and ⭐ Favorites), keeping the `+` menu and the other 0.9.15 changes.

## [0.9.15] — 2026-12-30

### Changed
- Simplified interface: sidebar with only 4 main tabs (Conversations, Calls, Address Book and Settings).
- Discover on network, Rooms/Groups, Broadcast, Notes and Group call now live in the `+` menu inside Conversations; Notes also appears in the chat header and history search remains on `Ctrl+K`.
- Settings reorganized into 3 sections: Account (profile, name, theme and color), Privacy and Network, and System.
- Conversation list filters became a single button with a menu (All, Online, Unread and Favorites).

## [0.9.14] — 2026-12-30

### Fixed
- Audio and image playback directly in chat: enabled the Tauri `asset` protocol and allowed access to the internal `pontolan` folder (audio in `sistema`), `Downloads` and old temporary audio files.

## [0.9.13] — 2026-12-30

### Fixed
- Audio files (voice messages) now live in `%APPDATA%\pontolan\sistema\` (Linux: `~/.config/pontolan/sistema/`), with automatic migration of old audio files in `Downloads`/temporary folders.
- Fixed text and audio ordering: received audio preserves the sender's original timestamp.
- Audio and files sent to an offline contact stay pending and are delivered automatically when they connect (including after restarting the app).
- Update check on startup and every hour, with a native system notification.

## [1.0.0] — 2026-12-10

### Added
- P2P chat on a local network (LAN), with no accounts and no central server, using port `47800/TCP`.
- Machine name identification on first run.
- IP Address Book for quick connection by computer name.
- File sending via drag and drop or attachment button.
- Automatic outbox queue for messages sent while the destination machine is offline.
- Fingerprint verification (TOFU) with a security alert on change.
- Dark theme with green accent (`#0dbd8b`).
- Windows installer (`PontoLAN-Setup-1.0.0.exe`) via Inno Setup 6 with an automatic Windows Firewall rule.
- Automatic Windows build workflow on GitHub Actions.
