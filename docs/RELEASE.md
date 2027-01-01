# Release Guide — PontoLAN

PontoLAN is distributed under the **AGPL-3.0-or-later** license. The corresponding
source code is at https://github.com/alefdias/pontolan.

## Versioning (SemVer)
The project follows `MAJOR.MINOR.PATCH` (e.g. `0.9.20`):
- `PATCH`: non-breaking fixes.
- `MINOR`: new backwards-compatible features.
- `MAJOR`: incompatible protocol or data changes.

## Pre-Release Checklist
- [ ] Clean build (`npm run tauri build`) with no errors or critical warnings.
- [ ] JS tests with coverage (`npm run test:coverage`, lines/branches >= 80%) and Rust tests (`cargo test --manifest-path src-tauri/Cargo.toml`) passing.
- [ ] Rust formatting and lints clean (`cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` and `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`).
- [ ] Manual test on at least **2 machines** on the local network (text + file).
- [ ] `CHANGELOG.md` and `docs/CHANGELOG.md` updated with the version date and changes.
- [ ] Version aligned in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and `installer/pontolan.iss` (`MyAppVersion`).
- [ ] Legal texts in `legal/` reviewed and `legal/termos-e-privacidade-instalador.txt` regenerated (UTF-8 **without BOM** + CRLF; NSIS adds the BOM and WiX converts the text to cp1252 RTF).
- [ ] Checksums (`SHA256SUMS.txt`) generated and verified.

## Installer terms and languages
- The app displays the Terms of Use + Privacy Policy on first use and only enables
  acceptance after the user scrolls the text to the end and checks the box.
- The Inno Setup installer (`installer/pontolan.iss`) includes the same mandatory page,
  in `pt-BR`, `English` and `Español`, with a language selector (`ShowLanguageDialog=auto`).
- The NSIS/MSI installer uses `legal/termos-e-privacidade-instalador.txt` as
  `bundle.licenseFile` and accepts the languages `PortugueseBR`, `English` and `Spanish`
  (`pt-BR`, `en-US`, `es-ES` in the MSI).

## How to Build the `.exe` and the Installer
1. On Windows, build the application:
   ```powershell
   npm run tauri build
   ```
2. Build the installer with Inno Setup 6:
   ```powershell
   iscc installer\pontolan.iss
   ```
   Output: `dist-installer\PontoLAN-Setup-<version>.exe`.

## Where to Store the Artifacts
- On GitHub Actions, files are in the `pontolan-windows` artifact
  (`PontoLAN-Setup-*.exe`, `*.msi`, NSIS `*-setup.exe`, `SHA256SUMS.txt` and `latest.json`).
- For internal distribution, keep a copy of the `dist-installer/` folder on an internal file server or maintenance USB drive.

## How to Roll Back
1. Close PontoLAN on the affected machine.
2. Run the installer for the previous version (`PontoLAN-Setup-<previous-version>.exe`).
3. Local history and the IP Address Book are preserved.
