//! Compresses a folder into `.zip` without external dependencies (*store* method).
//!
//! This way folder sending reuses the same already-tested file protocol:
//! the recipient gets a normal `.zip` and opens it on Windows with no extra program.
//! No compression on purpose — already compressed files (photos, PDF, video)
//! gain nothing and CPU cost would slow down the transfer.

use anyhow::{bail, Context, Result};
use std::{
    fs::{self, File},
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

const LIMITE_ARQUIVOS: usize = 60_000;
const LIMITE_TAMANHO: u64 = 3_800_000_000;
const BLOCO: usize = 64 * 1024;

fn tabela_crc() -> &'static [u32; 256] {
    static TABELA: OnceLock<[u32; 256]> = OnceLock::new();
    TABELA.get_or_init(|| {
        let mut tabela = [0u32; 256];
        for (i, valor) in tabela.iter_mut().enumerate() {
            let mut c = i as u32;
            for _ in 0..8 {
                c = if c & 1 == 1 {
                    0xEDB8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
            *valor = c;
        }
        tabela
    })
}

/// CRC-32 (IEEE), computed in chunks so the file is not loaded into memory.
fn crc_arquivo(caminho: &Path) -> Result<u32> {
    let mut arquivo =
        File::open(caminho).with_context(|| format!("abrindo {}", caminho.display()))?;
    let tabela = tabela_crc();
    let mut crc = 0xFFFF_FFFFu32;
    let mut buffer = vec![0u8; BLOCO];
    loop {
        let lido = arquivo.read(&mut buffer)?;
        if lido == 0 {
            break;
        }
        for byte in &buffer[..lido] {
            crc = tabela[((crc ^ u32::from(*byte)) & 0xFF) as usize] ^ (crc >> 8);
        }
    }
    Ok(crc ^ 0xFFFF_FFFF)
}

struct Item {
    nome: String,
    caminho: PathBuf,
    tamanho: u64,
    crc: u32,
}

fn listar(base: &Path) -> Result<Vec<Item>> {
    let mut pilha = vec![base.to_path_buf()];
    let mut itens = Vec::new();

    while let Some(dir) = pilha.pop() {
        for entrada in fs::read_dir(&dir).with_context(|| format!("lendo {}", dir.display()))? {
            let entrada = entrada?;
            let caminho = entrada.path();
            let meta = fs::symlink_metadata(&caminho)?;
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                pilha.push(caminho);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            if meta.len() > LIMITE_TAMANHO {
                bail!(
                    "o arquivo {} tem mais de 3,8 GB — grande demais para o ZIP",
                    caminho.display()
                );
            }
            let relativo = caminho.strip_prefix(base).unwrap_or(&caminho);
            let nome = relativo
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join("/");
            if nome.is_empty() {
                continue;
            }
            itens.push(Item {
                nome,
                tamanho: meta.len(),
                crc: crc_arquivo(&caminho)?,
                caminho,
            });
        }
    }

    itens.sort_by(|a, b| a.nome.cmp(&b.nome));
    if itens.is_empty() {
        bail!("a pasta está vazia — não há o que enviar");
    }
    if itens.len() > LIMITE_ARQUIVOS {
        bail!("a pasta tem {LIMITE_ARQUIVOS}+ arquivos — envie em partes");
    }
    Ok(itens)
}

fn hora_e_data() -> (u16, u16) {
    use chrono::{Datelike, Timelike};
    let agora = chrono::Local::now();
    let hora = ((agora.hour() as u16) << 11)
        | ((agora.minute() as u16) << 5)
        | (agora.second() as u16 / 2);
    let ano = agora.year().clamp(1980, 2107) as u16;
    let data = ((ano - 1980) << 9) | ((agora.month() as u16) << 5) | (agora.day() as u16);
    (hora, data)
}

fn nome_seguro(nome: &str) -> String {
    let limpo: String = nome
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let limpo = limpo.trim().trim_matches('.').to_string();
    if limpo.is_empty() {
        "pasta".to_string()
    } else {
        limpo
    }
}

/// Compresses `origem` and returns the path of the generated `.zip`.
pub fn pasta_para_zip(origem: &Path) -> Result<PathBuf> {
    if !origem.is_dir() {
        bail!("{} não é uma pasta", origem.display());
    }
    let itens = listar(origem)?;

    let nome_pasta = origem
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "pasta".into());
    let nome_zip = format!("{}.zip", nome_seguro(&nome_pasta));

    let raiz = std::env::temp_dir().join("pontolan-envios");
    fs::create_dir_all(&raiz)?;
    let destino = raiz.join(format!(
        "{}-{}",
        uuid::Uuid::new_v4(),
        nome_seguro(&nome_pasta)
    ));
    fs::create_dir_all(&destino)?;
    let destino = destino.join(nome_zip);

    let arquivo =
        File::create(&destino).with_context(|| format!("criando {}", destino.display()))?;
    let mut out = BufWriter::new(arquivo);
    let (hora, data) = hora_e_data();

    let mut centrais: Vec<Vec<u8>> = Vec::with_capacity(itens.len());
    let mut offset: u64 = 0;

    for item in &itens {
        let nome = item.nome.as_bytes();
        let tamanho = item.tamanho as u32;

        let mut cabecalho = Vec::with_capacity(30 + nome.len());
        cabecalho.extend_from_slice(&0x0403_4B50u32.to_le_bytes()); // local signature
        cabecalho.extend_from_slice(&20u16.to_le_bytes()); // version required
        cabecalho.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 names
        cabecalho.extend_from_slice(&0u16.to_le_bytes()); // method: store
        cabecalho.extend_from_slice(&hora.to_le_bytes());
        cabecalho.extend_from_slice(&data.to_le_bytes());
        cabecalho.extend_from_slice(&item.crc.to_le_bytes());
        cabecalho.extend_from_slice(&tamanho.to_le_bytes());
        cabecalho.extend_from_slice(&tamanho.to_le_bytes());
        cabecalho.extend_from_slice(&(nome.len() as u16).to_le_bytes());
        cabecalho.extend_from_slice(&0u16.to_le_bytes()); // extra
        cabecalho.extend_from_slice(nome);

        out.write_all(&cabecalho)?;
        let mut origem_arquivo = File::open(&item.caminho)?;
        std::io::copy(&mut origem_arquivo, &mut out)?;

        let mut central = Vec::with_capacity(46 + nome.len());
        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes()); // central signature
        central.extend_from_slice(&20u16.to_le_bytes()); // version that created
        central.extend_from_slice(&20u16.to_le_bytes()); // version required
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&hora.to_le_bytes());
        central.extend_from_slice(&data.to_le_bytes());
        central.extend_from_slice(&item.crc.to_le_bytes());
        central.extend_from_slice(&tamanho.to_le_bytes());
        central.extend_from_slice(&tamanho.to_le_bytes());
        central.extend_from_slice(&(nome.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // extra
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attributes
        central.extend_from_slice(&0u32.to_le_bytes()); // external attributes
        central.extend_from_slice(&(offset as u32).to_le_bytes());
        central.extend_from_slice(nome);
        centrais.push(central);

        offset += cabecalho.len() as u64 + item.tamanho;
        if offset > u32::MAX as u64 {
            bail!("a pasta passa de 4 GB — envie em partes");
        }
    }

    let inicio_central = offset;
    for central in &centrais {
        out.write_all(central)?;
        offset += central.len() as u64;
    }
    let tamanho_central = offset - inicio_central;

    out.write_all(&0x0605_4B50u32.to_le_bytes())?; // EOCD
    out.write_all(&0u16.to_le_bytes())?; // disk number
    out.write_all(&0u16.to_le_bytes())?; // central directory disk
    out.write_all(&(centrais.len() as u16).to_le_bytes())?;
    out.write_all(&(centrais.len() as u16).to_le_bytes())?;
    out.write_all(&(tamanho_central as u32).to_le_bytes())?;
    out.write_all(&(inicio_central as u32).to_le_bytes())?;
    out.write_all(&0u16.to_le_bytes())?; // comment
    out.flush()?;

    Ok(destino)
}

/// Removes temporary ZIPs older than 24 h (run when the app opens).
pub fn limpar_antigos() {
    let raiz = std::env::temp_dir().join("pontolan-envios");
    let Ok(entradas) = fs::read_dir(&raiz) else {
        return;
    };
    let limite = std::time::SystemTime::now() - std::time::Duration::from_secs(24 * 60 * 60);
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        let antigo = entrada
            .metadata()
            .and_then(|m| m.modified())
            .map(|m| m < limite)
            .unwrap_or(false);
        if antigo {
            let _ = fs::remove_dir_all(&caminho);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn temp(nome: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("pontolan-zip-{}-{nome}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn zipa_pasta_com_subpasta() {
        let base = temp("ok");
        fs::write(base.join("a.txt"), b"alfa").unwrap();
        fs::create_dir_all(base.join("sub")).unwrap();
        fs::write(base.join("sub/b.txt"), b"beta").unwrap();

        let zip = pasta_para_zip(&base).unwrap();
        let bytes = fs::read(&zip).unwrap();
        assert_eq!(&bytes[..4], b"PK\x03\x04");
        assert_eq!(&bytes[bytes.len() - 22..bytes.len() - 18], b"PK\x05\x06");
        let texto = String::from_utf8_lossy(&bytes);
        assert!(texto.contains("a.txt"));
        assert!(texto.contains("sub/b.txt"));
        assert!(zip.file_name().unwrap().to_string_lossy().ends_with(".zip"));

        let _ = fs::remove_dir_all(&base);
        let _ = fs::remove_dir_all(zip.parent().unwrap());
    }

    #[test]
    fn pasta_vazia_da_erro() {
        let base = temp("vazia");
        assert!(pasta_para_zip(&base).is_err());
        let _ = fs::remove_dir_all(&base);
    }
}
