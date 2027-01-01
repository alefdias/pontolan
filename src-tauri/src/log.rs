//! Local rotating application log.
//!
//! Writes short operational lines to `<data>/logs/pontolan.log` and rotates to
//! `pontolan.log.1` when the active file passes 2 MB. Logs never include keys,
//! passwords, or message bodies — only events and short sanitized details.

// Helpers shared with the diagnostics/backup features still being wired in.
#![allow(dead_code)]

use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use chrono::Local;

const LIMITE_BYTES: u64 = 2 * 1024 * 1024;
static PASTA: OnceLock<PathBuf> = OnceLock::new();

pub fn iniciar(dados: &Path) {
    let dir = dados.join("logs");
    let _ = fs::create_dir_all(&dir);
    let _ = PASTA.set(dir);
}

pub fn pasta(dados: &Path) -> PathBuf {
    dados.join("logs")
}

fn caminho_ativo() -> Option<PathBuf> {
    PASTA.get().map(|dir| dir.join("pontolan.log"))
}

/// Writes one log line to an explicit directory (used by tests and at runtime).
pub fn registrar_em(dir: &Path, nivel: &str, evento: &str, detalhe: &str) {
    let _ = fs::create_dir_all(dir);
    let caminho = dir.join("pontolan.log");
    let linha = format!(
        "{} [{}] {}: {}\n",
        Local::now().format("%Y-%m-%dT%H:%M:%S%.3f%:z"),
        nivel,
        evento,
        detalhe.replace(['\r', '\n'], " ")
    );

    if let Ok(meta) = fs::metadata(&caminho) {
        if meta.len() > LIMITE_BYTES {
            let rotado = dir.join("pontolan.log.1");
            let _ = fs::remove_file(&rotado);
            let _ = fs::rename(&caminho, rotado);
        }
    }

    if let Ok(mut arquivo) = OpenOptions::new().create(true).append(true).open(&caminho) {
        let _ = arquivo.write_all(linha.as_bytes());
    }
}

fn registrar(nivel: &str, evento: &str, detalhe: &str) {
    if let Some(caminho) = caminho_ativo() {
        if let Some(dir) = caminho.parent() {
            registrar_em(dir, nivel, evento, detalhe);
        }
    }
}

pub fn info(evento: &str, detalhe: &str) {
    registrar("INFO", evento, detalhe);
}

pub fn aviso(evento: &str, detalhe: &str) {
    registrar("WARN", evento, detalhe);
}

pub fn erro(evento: &str, detalhe: &str) {
    registrar("ERROR", evento, detalhe);
}

/// Returns the last `limite` lines from the active log plus the rotated file.
pub fn ler_ultimas(dados: &Path, limite: usize) -> String {
    ler_ultimas_em(&pasta(dados), limite)
}

pub fn ler_ultimas_em(dir: &Path, limite: usize) -> String {
    let mut linhas: Vec<String> = Vec::new();
    for nome in ["pontolan.log.1", "pontolan.log"] {
        if let Ok(texto) = fs::read_to_string(dir.join(nome)) {
            linhas.extend(texto.lines().map(str::to_string));
        }
    }
    let inicio = linhas.len().saturating_sub(limite);
    linhas[inicio..].join("\n")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn temp_dir(nome: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("pontolan-log-{nome}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn grava_e_le_linhas_sem_quebrar_com_quebra_de_linha() {
        let dir = temp_dir("basico");
        registrar_em(&dir, "INFO", "teste", "linha 1\nlinha 2");
        let texto = ler_ultimas_em(&dir, 10);
        assert!(texto.contains("[INFO] teste: linha 1 linha 2"));
        assert_eq!(texto.lines().count(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn limita_a_leitura_as_ultimas_linhas() {
        let dir = temp_dir("limite");
        for i in 0..20 {
            registrar_em(&dir, "INFO", "contador", &i.to_string());
        }
        let texto = ler_ultimas_em(&dir, 5);
        assert_eq!(texto.lines().count(), 5);
        assert!(texto.lines().last().unwrap().ends_with(": 19"));
        let _ = fs::remove_dir_all(dir);
    }
}
