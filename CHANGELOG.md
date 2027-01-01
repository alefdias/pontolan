# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.9.20] - 2026-12-30

### Added
- Project license changed to **AGPL-3.0-or-later** in `LICENSE`, metadata (`package.json`, `Cargo.toml`, `tauri.conf.json`) and installer artifacts, with the source code available at https://github.com/alefdias/pontolan.
- Terms of Use and Privacy Policy in `pt-BR`, `English` and `Español` (`legal/`), shown on first app use and in the installer; acceptance is only enabled after the user scrolls the text to the end and checks the box, and the accepted version is recorded locally.
- Mandatory Terms of Use and Privacy Policy page in the Inno Setup installer, with language selector (`pt-BR`, `English`, `Español`), localized texts and acceptance validation.
- NSIS and MSI installers configured with the three languages and `legal/termos-e-privacidade-instalador.txt`.
- README with real screenshots of every app screen in `docs/screenshots/`.
- **Noto Color Emoji** font embedded in `src/assets/fonts/` (OFL license) as a global fallback so emojis look the same on any Windows.
- **Create conversation** button in the Address Book to open a chat directly with a registered contact.

### Changed
- NSIS uninstaller with localized message in all three languages and a notice about the free source code.
- Simplified Address Book: adding/removing contacts, connection test and conversation creation; removed editing and Wake-on-LAN through the UI.

### Fixed
- **MSI (WiX)** installer failed in `light.exe` (`LGHT0311`, code page 1252) because of the UTF-8 BOM in `legal/termos-e-privacidade-instalador.txt`; the combined file is now saved without a BOM (NSIS gets its own BOM from Tauri).

## [0.9.19] - 2026-12-30

### Added
- Portuguese pixel effect search (`fogo`, `raio`, `coração`, `explosão`, `chuva`) with localized names, categories and tags in pt-BR, EN and ES for all 244 effects.
- Language selector in Settings (`pt-BR`, `en`, `es`) that immediately switches interface, menus, buttons, toasts, notifications, search and pixel effects, without restarting the app.
- Automatic system language detection on first install (pt-BR in Portuguese or Brazilian time zone, es in Spanish, en otherwise), always manually changeable.

## [0.9.12] - 2026-12-28

### Fixed
- **Notification for audio messages and files:** received voice messages (`audio-*`) are now accepted automatically in the background and trigger sound, a notification balloon (`🎙️ Voice message`) and taskbar highlight just like text messages. Regular file offers also play sound and show a notification on arrival.

## [0.9.11] - 2026-12-22

### Fixed
- **System tab in Settings:** fixed a typo (`secao === 'sistema'` → `secao = 'sistema'`) in [Settings.svelte](src/lib/components/Settings.svelte) that prevented the System tab from opening when clicked.
- **Compact chat text field:** initial height fixed at `40px` aligned with the buttons and shortened placeholder in [Chat.svelte](src/lib/components/Chat.svelte) and [app.css](src/app.css).
- **Single balloon in light theme:** only the inner balloon is shown when the app is open/in focus (in another conversation) and only the light floating balloon in the lower-right corner when minimized/in the background, without duplicating the native Windows notification.
- **Responsive chat during video call:** buttons and header of the `.call-chat-drawer` side drawer adapted to fit without cutting off and wrap downward in windows down to `1050px`.

## [0.9.10] - 2026-12-22

### Fixed
- **Total freeze and white balloon when receiving a message on Windows:** `show_toast_popup` and `open_from_popup` are now asynchronous commands (`async fn`), avoiding the WebView2 main-thread deadlock when creating the balloon window on Windows. In addition, the balloon now reuses the hidden window (`hide`/`show`) with background color `#0f172a` so it never flashes white or freezes the system.

## [0.9.9] - 2026-12-22

### Added
- **Floating balloon in the lower-right corner:** when a message or announcement arrives with PontoLAN minimized or in the background, a dedicated balloon rises in the lower-right corner of the screen showing who sent it and the text to read without opening the app (closes by itself after 8.5s or opens the conversation when clicked).

### Improved
- **Windows-compatible WAV audio and clean chat player:** recorded voice messages are now converted to `.wav` (100% native on Windows) and show only the audio player directly in the conversation, without showing a file card to open the folder.

## [0.9.8] - 2026-12-22

### Added
- **Delete conversation in the sidebar:** right-click or the `⋮` icon on any conversation to **Favorite**, **Clear messages** or **Delete conversation**. Deleted conversations disappear from the list and are not automatically re-added by the network radar until you add them again in **Discover on Network** or the **Address Book**.

### Fixed
- **Sent file appears immediately in chat:** fixed `oferecer_arquivo` in [net.rs](src-tauri/src/net.rs) (now emits the `mensagem` event) and `enviarArquivo` in [App.svelte](src/App.svelte) to display the file card immediately after sending, without closing and reopening the app.

## [0.9.7] - 2026-12-22

### Improved
- **Maximum volume on notification and call sounds:** [sound.js](src/lib/sound.js) now uses an audio compressor (`DynamicsCompressorNode`), combined waves (`triangle` + `square`) and maximum gain (`0.95`–`1.0`) so messages, general announcements, urgent alerts and calls play very loud and clear.

## [0.9.6] - 2026-12-22

### Added
- **Group call integrated into the conversation screen:** an active group call now fills the conversation area (like an individual call), with a **💬 Chat** button to open and close the responsive side panel during the call.
- **Loud ringtone and always-on-top during calls:** when receiving a voice or video call (individual or group), PontoLAN plays a louder, continuous ringtone, exits the tray/minimized state and stays on top of any open window (`always_on_top`) until you answer or decline (regular messages only notify).

## [0.9.5] - 2026-12-22

### Added
- **Delete for everyone or only for me:** when clicking the trash icon on a message, you can choose **Delete for everyone** (on sent messages) or **Delete only for me** (on any message).
- **Quick buttons in General Announcement:** added **Select all** and **Unselect all** in the recipient selection.

### Fixed
- **Sounds, notifications and taskbar badge (minimized):** fixed the payload format in the message listener (`e.payload.mensagem`) that prevented playing sound, alerting general announcements and drawing attention when minimized; added continuous ringing for incoming calls (`iniciarToqueChamada`/`pararToqueChamada`), safe `AudioContext` unlock in WebView2, notifications when the window is minimized or unfocused, and unread count preserved while minimized to show the red balloon with the number on the taskbar icon.
- **Recipient selection in General Announcement:** fixed the `$effect` that reset checked boxes on every background update.
- **Initial computer name:** fixed the `$effect` in onboarding that refilled the old name when deleting all characters from the field.

## [0.9.4] - 2026-12-16

### Fixed
- **Freeze on launch on Windows and Linux ("not responding"):** eliminated a deadlock in the database mutex (`state.db()`) inside `commands::status` (where `chamadas_perdidas` and `invisivel` competed for the same lock on the main thread), plus two other similar deadlocks in `net.rs` (`negociar_partes` in stealth mode and `preparar_contato` when renaming by fingerprint). With this, all old contacts and conversations from `pontolan.db` load immediately on startup.

## [0.9.0] - 2026-12-14

### Added
- **Privacy & Stealth Mode (Off the Network):** choose at install time or in **Settings → Privacy** to keep the computer hidden from automatic local network discovery.
- **IP Search and Request with Mutual Acceptance:** in **Discover on Network**, look up a hidden computer by IP; the destination machine pops up with an approval request and only appears for chatting after clicking **Accept and appear**.
- **Professional Tabbed Settings:** organized into **Account**, **Privacy**, **Appearance**, **Network & Backup** and **System**.
- **File Transfer inside Remote Access (X ↔ Y):** **Send file** / **Send folder** buttons, drag-and-drop on the remote screen and direct acceptance of received files without leaving the remote session.

## [0.8.9] - 2026-12-14

### Improved
- Replaced `reg.exe` with the native `winreg` API and `SolidCompression=no` in Inno Setup to reduce antivirus false positives.

## [0.8.8] - 2026-12-14

### Added
- Call video filling the whole conversation area with a responsive side chat drawer.
- Native full-screen capture in Windows remote access (`xcap`), with no screen selection window, and automatic focus when receiving a call or remote request.

## [0.8.7] - 2026-12-13

### Added
- 3-layer antivirus protection on transfers: scan via Windows Defender (`MpCmdRun.exe`), blocking of disguised double extensions and writing of `Zone.Identifier`.

## [0.8.6] - 2026-12-12

### Fixed
- Duplicate autostart on Windows: PontoLAN now uses **single instance**, so opening it again (logon, shortcut or update) only brings the existing window to the front instead of starting a second process.
- Installers (Inno Setup and NSIS) stop writing `HKLM\...\Run\PontoLAN` and now remove that old entry; the app keeps a single entry in `HKCU\...\Run`, recreated on every startup.
- `CHANGELOG.md` updated with the complete version history (0.3.0 to 0.8.6).

## [0.8.5] - 2026-12-12

### Added
- Computers discovered on the network are automatically added and connected to conversations.

## [0.8.4] - 2026-12-12

### Added
- Mandatory autostart alongside Windows.

### Fixed
- The main window opens visible, unminimized and focused after logon.

## [0.8.3] - 2026-12-12

### Fixed
- Machine name change synchronized in real time and on reconnection with peers.

## [0.8.2] - 2026-12-12

### Added
- Red numeric unread message badge on the Windows taskbar icon and in the Conversations menu, WhatsApp style.

## [0.8.1] - 2026-12-12

### Changed
- Unified uninstaller in Inno Setup, with friendly messages in PT-BR and no duplication in Control Panel; NSIS only cleans up old entries.

## [0.8.0] - 2026-12-12

### Added
- Quick audio in chat, sidebar filters and doodle editor on screenshots.
- Read confirmation on Broadcast messages.

## [0.7.10] - 2026-12-12

### Fixed
- NSIS auto-updater folder aligned with the Inno Setup installer (`Program Files\PontoLAN`).

## [0.7.9] - 2026-12-12

### Changed
- Sidebar menu tabs integrated directly into the main screen, with no overlaid popup.

## [0.7.8] - 2026-12-12

### Fixed
- Blue theme (`#2563eb`) set as the global default, with migration from the old saved color.

## [0.7.7] - 2026-12-12

### Added
- Neutral Carbon Dark Mode with a Light/Dark toggle in the sidebar.

## [0.7.6] - 2026-12-12

### Changed
- Profile photo moved to the top of Settings.
- Removed the old green gradient from buttons.

## [0.7.5] - 2026-12-12

### Fixed
- Sidebar adjusted to the mockup: Conversations and Search contacts at the top, profile at the bottom.

## [0.7.4] - 2026-12-12

### Fixed
- White sidebar with the approved mockup layout.

## [0.7.3] - 2026-12-12

### Changed
- PontoLAN logo moved to the top of the left menu (NavRail).

## [0.7.2] - 2026-12-12

### Fixed
- Removed leftover greens, duplicate "+ Network" button and redundant sidebar footer.

## [0.7.1] - 2026-12-12

### Fixed
- Received files are saved directly to the Downloads folder.

## [0.7.0] - 2026-12-12

### Changed
- Royal Blue/Indigo redesign with minimalist SVG icons and a new official icon.

## [0.6.1] - 2026-12-12

### Added
- Discover on Network tab to add friends, with a clean search in the sidebar.

## [0.6.0] - 2026-12-12

### Added
- Change profile photo by clicking the avatar, including webcam capture.

## [0.5.9] - 2026-12-12

### Added
- Interactive poll voting and event attendance confirmation.

## [0.5.8] - 2026-12-12

### Changed
- Unified "+" button with a menu for file, folder, poll and event.

## [0.5.7] - 2026-12-12

### Fixed
- Message action bar aligned so it does not get cut off at the left edge.

## [0.5.6] - 2026-12-12

### Added
- One-click file and folder opening, WhatsApp-style visual checks and conversation clearing.

## [0.5.5] - 2026-12-12

### Added
- Automatic background reconnection, keeping contacts online even when minimized or in the tray.

## [0.5.4] - 2026-12-12

### Fixed
- File and folder picker opens directly in the Desktop folder.

## [0.5.3] - 2026-12-12

### Added
- Auto-update banner, clickable message notification and P2P avatar sync.
- Updated website screenshots.

## [0.5.2] - 2026-12-12

### Added
- Logo and names follow the theme color, profile photo and official icon on the Windows shortcut.

## [0.5.1] - 2026-12-12

### Added
- Call video fitted into chat and support for all file types.

## [0.5.0] - 2026-12-11

### Added
- Favorites, message forwarding, auto-reply, theme colors and quick search with Ctrl+K.

## [0.4.0] - 2026-12-11

### Added
- Chat groups, edit/delete messages, emojis, file gallery and drag contacts.
- Broadcast, paste screenshot with Ctrl+V, image preview, quoted reply, reactions and quick replies.
- Urgent alert, screen sharing in calls, pinned message, notes and reminders.
- P2P group video call on the LAN.
- First-run onboarding, backup/restore and integrated auto-update.

## [0.3.0] - 2026-12-10

### Added
- Online presence, message search, Wake-on-LAN and folder sending.
- Integrated Tauri auto-update.
- Complete P2P remote access and light mode.
- Full rebranding to PontoLAN, with a new icon and first-run flow.
- Sounds when sending and receiving messages, side NavRail with icons and remote access password field.
- Department status, native notifications, Ctrl+F search and floating compact mode (260x460).
- Autostart with Windows.

### Fixed
- Call answering: caller ICE was no longer discarded and media errors became a notice.

## [0.2.0] - 2026-12-10

### Added
- P2P voice and video calls on the LAN via direct WebRTC (`iceServers: []`).
- Call signaling over the existing encrypted channel (`47800/TCP`).
- Voice and video call buttons in the conversation header.
- Incoming call screen with **Answer** and **Decline**.
- In-call controls: **Mute** and **Turn off camera**.

## [0.1.0] - 2026-12-10

### Added
- P2P text messages on the local network (port `47800/TCP`), with no accounts and no server.
- File sending and receiving on the local network.
- IP Address Book for connecting by machine name.
- System tray on Windows.
- Local outbox queue when the destination machine is offline.
- Fingerprint verification (TOFU) with a security alert.
- Windows installer (`PontoLAN-Setup-0.1.0.exe`) via Inno Setup 6.
