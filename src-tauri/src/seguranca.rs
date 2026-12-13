//! Proteções contra propagação de vírus e malware via transferência de arquivos na LAN.
//!
//! 3 camadas nativas:
//! 1. Bloqueio de extensão dupla disfarçada (ex.: `nota.pdf.exe`) e caractere Unicode RLO (`\u{202E}`).
//! 2. Marca da Web (MOTW / `Zone.Identifier`) em arquivos recebidos no Windows para ativar
//!    o Modo Protegido do Word/Excel (bloqueando macros maliciosas) e SmartScreen.
//! 3. Varredura automática silenciosa via Windows Defender (`MpCmdRun.exe`) antes de liberar o arquivo.

use std::path::Path;

const EXTS_EXECUTAVEIS: &[&str] = &[
    "exe", "scr", "bat", "cmd", "com", "pif", "vbs", "vbe", "js", "jse", "wsf", "wsh", "ps1",
    "hta", "msi", "msp", "lnk", "reg", "dll", "jar", "cpl", "inf",
];

const EXTS_ISCA: &[&str] = &[
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "rtf", "csv", "jpg", "jpeg", "png",
    "gif", "webp", "bmp", "mp3", "mp4", "wav", "zip", "rar", "7z", "odt", "ods",
];

/// Detecta nomes enganosos usados por malwares:
/// - Extensão dupla onde a última é executável e a penúltima parece documento/mídia (`boleto.pdf.exe`)
/// - Caractere Unicode Right-To-Left Override (`\u{202E}`), usado para inverter visualmente a extensão.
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

/// Grava o fluxo NTFS `Zone.Identifier` (Mark of the Web) no Windows para que o
/// Microsoft Office abra documentos recebidos em Modo Protegido (sem executar macros).
#[cfg(windows)]
pub fn aplicar_marca_web(caminho: &Path) {
    let ads = format!("{}:Zone.Identifier", caminho.to_string_lossy());
    let conteudo = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=pontolan://lan\r\n";
    let _ = std::fs::write(ads, conteudo);
}

#[cfg(not(windows))]
pub fn aplicar_marca_web(_caminho: &Path) {}

/// Localiza o executável oficial `MpCmdRun.exe` do Windows Defender.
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

/// Escaneia o arquivo recebido com o Windows Defender de forma silenciosa (sem janela preta).
/// Retorna `Err(motivo)` se o Defender detectar ameaça (`exit code == 2`).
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
            // Código 2 no MpCmdRun.exe significa ameaça/vírus detectado.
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

