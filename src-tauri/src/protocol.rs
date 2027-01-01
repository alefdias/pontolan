use anyhow::{anyhow, Result};
use serde_json::Value;

use crate::crypto;

pub const VERSAO: u32 = 1;
pub const TOLERANCIA_MS: i64 = 10 * 60 * 1000;

pub fn agora_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn novo_nonce() -> String {
    use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
    use rand::{rngs::OsRng, RngCore};

    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    B64.encode(bytes)
}

/// Canonical text signed in `hello`. Both sides build it exactly the same way,
/// so we do not depend on JSON key ordering.
pub fn canonico(
    versao: u32,
    peer_id: &str,
    nome: &str,
    ed_publica: &str,
    eph_publica: &str,
    ts: i64,
    nonce: &str,
) -> String {
    format!(
        "pontolan-hello-v{versao}\n{peer_id}\n{nome}\n{ed_publica}\n{eph_publica}\n{ts}\n{nonce}"
    )
}

#[derive(Debug, Clone)]
pub struct HelloRemoto {
    pub peer_id: String,
    pub nome: String,
    pub ed_publica: String,
    pub eph_publica: String,
    pub fingerprint: String,
}

pub fn verificar_hello(valor: &Value) -> Result<HelloRemoto> {
    let tipo = valor.get("type").and_then(Value::as_str).unwrap_or("");
    if tipo != "hello" {
        return Err(anyhow!("esperava hello, recebi {tipo:?}"));
    }

    let versao = valor.get("v").and_then(Value::as_u64).unwrap_or(0);
    if versao != VERSAO as u64 {
        return Err(anyhow!(
            "versão de protocolo incompatível ({versao} != {VERSAO})"
        ));
    }

    let campo = |chave: &str| -> Result<String> {
        valor
            .get(chave)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| anyhow!("hello sem o campo {chave}"))
    };

    let peer_id = campo("peer_id")?;
    let nome = campo("nome")?;
    let ed_publica = campo("ed_publica")?;
    let eph_publica = campo("eph_publica")?;
    let nonce = campo("nonce")?;
    let assinatura = campo("sig")?;
    let ts = valor.get("ts").and_then(Value::as_i64).unwrap_or(0);

    if nonce.len() < 16 {
        return Err(anyhow!("nonce curto demais"));
    }

    let agora = agora_ms();
    if (agora - ts).abs() > TOLERANCIA_MS {
        return Err(anyhow!(
            "relógio fora da tolerância — acerte a hora das máquinas"
        ));
    }

    let confere = {
        use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
        let bytes = B64
            .decode(ed_publica.as_bytes())
            .map_err(|_| anyhow!("chave pública em base64 inválida"))?;
        let chave: [u8; 32] = bytes
            .try_into()
            .map_err(|_| anyhow!("tamanho de chave pública inválido"))?;
        crypto::peer_id_de(&chave)
    };
    if confere != peer_id {
        return Err(anyhow!("peer_id não corresponde à chave pública"));
    }

    let dados = canonico(
        versao as u32,
        &peer_id,
        &nome,
        &ed_publica,
        &eph_publica,
        ts,
        &nonce,
    );
    crypto::verificar_assinatura(&ed_publica, dados.as_bytes(), &assinatura)?;

    let fingerprint = {
        use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
        let bytes = B64.decode(ed_publica.as_bytes())?;
        let chave: [u8; 32] = bytes
            .try_into()
            .map_err(|_| anyhow!("tamanho de chave pública inválido"))?;
        crypto::fingerprint_de(&chave)
    };

    Ok(HelloRemoto {
        peer_id,
        nome,
        ed_publica,
        eph_publica,
        fingerprint,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonico_e_estavel() {
        let a = canonico(1, "abc", "farmacia", "ed", "eph", 10, "n");
        let b = canonico(1, "abc", "farmacia", "ed", "eph", 10, "n");
        assert_eq!(a, b);
    }

    #[test]
    fn hello_sem_campos_falha() {
        assert!(verificar_hello(&json!({"type": "hello"})).is_err());
    }

    #[test]
    fn hello_com_tipo_errado_falha() {
        assert!(verificar_hello(&json!({"type": "msg"})).is_err());
    }
}
