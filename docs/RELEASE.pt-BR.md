# Guia de Release — PontoLAN

O PontoLAN é distribuído sob a licença **AGPL-3.0-or-later**. O código-fonte
correspondente fica em https://github.com/alefdias/pontolan.

## Versionamento (SemVer)
O projeto segue `MAJOR.MINOR.PATCH` (ex.: `0.9.20`):
- `PATCH`: correções sem quebrar compatibilidade.
- `MINOR`: novos recursos compatíveis.
- `MAJOR`: mudanças incompatíveis de protocolo ou dados.

## Checklist Antes de Publicar
- [ ] Build limpo (`npm run tauri build`) sem erros nem avisos críticos.
- [ ] Testes JS com cobertura (`npm run test:coverage`, linhas/branches >= 80%) e Rust (`cargo test --manifest-path src-tauri/Cargo.toml`) passando.
- [ ] Formatação e lints do Rust limpos (`cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` e `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`).
- [ ] Teste manual em pelo menos **2 máquinas** na rede local (texto + arquivo).
- [ ] `CHANGELOG.md` e `docs/CHANGELOG.md` atualizados com a data e as mudanças da versão.
- [ ] Versão alinhada em `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` e `installer/pontolan.iss` (`MyAppVersion`).
- [ ] Textos legais em `legal/` revisados e `legal/termos-e-privacidade-instalador.txt` regenerado (UTF-8 **sem BOM** + CRLF; o NSIS adiciona o BOM e o WiX converte o texto em RTF cp1252).
- [ ] Checksums (`SHA256SUMS.txt`) gerados e conferidos.

## Termos e idiomas do instalador
- O app exibe Termos de Uso + Política de Privacidade no primeiro uso e só libera o
  aceite depois de o usuário rolar o texto até o fim e marcar a caixa.
- O instalador Inno Setup (`installer/pontolan.iss`) traz a mesma página obrigatória,
  em `pt-BR`, `English` e `Español`, com seletor de idioma (`ShowLanguageDialog=auto`).
- O instalador NSIS/MSI usa `legal/termos-e-privacidade-instalador.txt` como
  `bundle.licenseFile` e aceita os idiomas `PortugueseBR`, `English` e `Spanish`
  (`pt-BR`, `en-US`, `es-ES` no MSI).

## Como Gerar o `.exe` e o Instalador
1. No Windows, compile o aplicativo:
   ```powershell
   npm run tauri build
   ```
2. Gere o instalador com Inno Setup 6:
   ```powershell
   iscc installer\pontolan.iss
   ```
   Saída: `dist-installer\PontoLAN-Setup-<versao>.exe`.

## Onde Guardar os Artifacts
- No GitHub Actions, os arquivos ficam no artifact `pontolan-windows`
  (`PontoLAN-Setup-*.exe`, `*.msi`, `*-setup.exe` do NSIS, `SHA256SUMS.txt` e `latest.json`).
- Para distribuição interna, guarde uma cópia da pasta `dist-installer/` em servidor de arquivos interno ou pendrive de manutenção.

## Como Voltar Atrás (Rollback)
1. Feche o PontoLAN na máquina afetada.
2. Execute o instalador da versão anterior (`PontoLAN-Setup-<versao-anterior>.exe`).
3. O histórico local e a Agenda de IPs são preservados.
