//! Protections against virus and malware spread via file transfers on the LAN.
//!
//! 3 native layers:
//! 1. Blocks disguised double extensions (e.g. `nota.pdf.exe`) and Unicode RLO character (`\u{202E}`).
//! 2. Mark of the Web (MOTW / `Zone.Identifier`) on files received on Windows to trigger
//!    Word/Excel Protected Mode (blocking malicious macros) and SmartScreen.
//! 3. Automatic silent scan via Windows Defender (`MpCmdRun.exe`) before releasing the file.

use std::path::Path;

const EXTS_EXECUTAVEIS: &[&str] = &[
    "exe", "scr", "bat", "cmd", "com", "pif", "vbs", "vbe", "js", "jse", "wsf", "wsh", "ps1",
    "hta", "msi", "msp", "lnk", "reg", "dll", "jar", "cpl", "inf",
];

const EXTS_ISCA: &[&str] = &[
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "rtf", "csv", "jpg", "jpeg", "png",
    "gif", "webp", "bmp", "mp3", "mp4", "wav", "zip", "rar", "7z", "odt", "ods",
];

/// Detects deceptive names used by malware:
/// - Double extension where the last one is executable and the second-to-last looks like a document/media file (`boleto.pdf.exe`)
/// - Unicode Right-To-Left Override character (`\u{202E}`), used to visually reverse the extension.
pub fn eh_extensao_dupla_suspeita(nome: &str) -> bool {
    if nome.contains('\u{202E}') || nome.contains('\u{202D}') || nome.contains('\u{200F}') {
        return true;
    }

    let partes: Vec<String> = nome
        .trim()
        .split('.')
        .map(|p| p.trim().to_ascii_lowercase())
        .filter(|p| !p.is_empty())
        .collect();

    if partes.len() < 3 {
        return false;
    }

    let ultima = partes[partes.len() - 1].as_str();
    let penultima = partes[partes.len() - 2].as_str();

    EXTS_EXECUTAVEIS.contains(&ultima) && EXTS_ISCA.contains(&penultima)
}

/// Writes the NTFS `Zone.Identifier` stream (Mark of the Web) on Windows so that
/// Microsoft Office opens received documents in Protected Mode (without running macros).
#[cfg(windows)]
pub fn aplicar_marca_web(caminho: &Path) {
    let ads = format!("{}:Zone.Identifier", caminho.to_string_lossy());
    let conteudo = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=pontolan://lan\r\n";
    let _ = std::fs::write(ads, conteudo);
}

#[cfg(not(windows))]
pub fn aplicar_marca_web(_caminho: &Path) {}

/// Locates the official Windows Defender `MpCmdRun.exe` executable.
#[cfg(windows)]
fn localizar_mpcmdrun() -> Option<std::path::PathBuf> {
    let mut candidatos: Vec<std::path::PathBuf> = Vec::new();

    if let Ok(program_data) = std::env::var("ProgramData") {
        let plat = std::path::PathBuf::from(program_data)
            .join("Microsoft")
            .join("Windows Defender")
            .join("Platform");
        if let Ok(entries) = std::fs::read_dir(plat) {
            let mut versoes: Vec<std::path::PathBuf> = entries
                .flatten()
                .map(|e| e.path().join("MpCmdRun.exe"))
                .filter(|p| p.is_file())
                .collect();
            versoes.sort();
            versoes.reverse();
            candidatos.extend(versoes);
        }
    }

    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidatos.push(
            std::path::PathBuf::from(pf)
                .join("Windows Defender")
                .join("MpCmdRun.exe"),
        );
    }

    candidatos.into_iter().find(|p| p.is_file())
}

/// Scans the received file with Windows Defender silently (no black window).
/// Returns `Err(reason)` if Defender detects a threat (`exit code == 2`).
#[cfg(windows)]
pub fn escanear_defender(caminho: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let Some(mp) = localizar_mpcmdrun() else {
        return Ok(());
    };

    let status = std::process::Command::new(mp)
        .args([
            "-Scan",
            "-ScanType",
            "3",
            "-File",
            &caminho.to_string_lossy(),
            "-DisableRemediation",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    match status {
        Ok(out) => {
            // Code 2 in MpCmdRun.exe means a threat/virus was detected.
            if out.status.code() == Some(2) {
                return Err(
                    "🛡️ Arquivo bloqueado: ameaça detectada pelo Windows Defender (excluído automaticamente)."
                        .to_string(),
                );
            }
            Ok(())
        }
        Err(_) => Ok(()),
    }
}

#[cfg(not(windows))]
pub fn escanear_defender(_caminho: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bloqueia_extensao_dupla_disfarcada() {
        assert!(eh_extensao_dupla_suspeita("nota_fiscal.pdf.exe"));
        assert!(eh_extensao_dupla_suspeita("exame.JPG.scr"));
        assert!(eh_extensao_dupla_suspeita("planilha.xlsx.bat"));
        assert!(eh_extensao_dupla_suspeita("fatura.docx.vbs"));
        assert!(eh_extensao_dupla_suspeita("relatorio\u{202E}fdp.exe"));
    }

    #[test]
    fn permite_arquivos_normais() {
        assert!(!eh_extensao_dupla_suspeita("relatorio.pdf"));
        assert!(!eh_extensao_dupla_suspeita("instalador.exe"));
        assert!(!eh_extensao_dupla_suspeita("backup.2026.01.zip"));
        assert!(!eh_extensao_dupla_suspeita("foto.final.png"));
    }
}

