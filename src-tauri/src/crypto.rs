use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hkdf::Hkdf;
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey as X25519Public, StaticSecret};
use std::{fs, path::Path};

const INFO_CHAVE: &[u8] = b"pontolan-sessao-v1";

#[derive(Serialize, Deserialize)]
struct ArquivoIdentidade {
    versao: u32,
    ed_privada: String,
    ed_publica: String,
}

pub struct Identidade {
    assinatura: SigningKey,
    publica: [u8; 32],
    peer_id: String,
}

impl Identidade {
    pub fn carregar_ou_criar(dir: &Path) -> Result<Self> {
        let caminho = dir.join("identity.json");

        if caminho.exists() {
            let texto = fs::read_to_string(&caminho)
                .with_context(|| format!("lendo {}", caminho.display()))?;
            let arquivo: ArquivoIdentidade = serde_json::from_str(&texto)
                .with_context(|| format!("identidade inválida em {}", caminho.display()))?;

            let privada = B64
                .decode(arquivo.ed_privada.as_bytes())
                .map_err(|_| anyhow!("chave privada da identidade corrompida"))?;
            let privada: [u8; 32] = privada
                .try_into()
                .map_err(|_| anyhow!("tamanho inválido da chave privada"))?;

            let assinatura = SigningKey::from_bytes(&privada);
            let publica = assinatura.verifying_key().to_bytes();

            if arquivo.ed_publica != B64.encode(publica) {
                return Err(anyhow!(
                    "a chave pública não corresponde à privada em {}",
                    caminho.display()
                ));
            }

            return Ok(Self::montar(assinatura, publica));
        }

        let mut semente = [0u8; 32];
        OsRng.fill_bytes(&mut semente);
        let assinatura = SigningKey::from_bytes(&semente);
        let publica = assinatura.verifying_key().to_bytes();

        let arquivo = ArquivoIdentidade {
            versao: 1,
            ed_privada: B64.encode(assinatura.to_bytes()),
            ed_publica: B64.encode(publica),
        };

        fs::write(&caminho, serde_json::to_vec_pretty(&arquivo)?)
            .with_context(|| format!("gravando {}", caminho.display()))?;
        restringir_arquivo(&caminho)?;

        Ok(Self::montar(assinatura, publica))
    }

    fn montar(assinatura: SigningKey, publica: [u8; 32]) -> Self {
        let peer_id = peer_id_de(&publica);
        Self {
            assinatura,
            publica,
            peer_id,
        }
    }

    pub fn peer_id(&self) -> &str {
        &self.peer_id
    }

    pub fn publica_b64(&self) -> String {
        B64.encode(self.publica)
    }

    pub fn fingerprint(&self) -> String {
        fingerprint_de(&self.publica)
    }

    pub fn assinar(&self, dados: &[u8]) -> String {
        B64.encode(self.assinatura.sign(dados).to_bytes())
    }
}

pub fn peer_id_de(publica: &[u8; 32]) -> String {
    let hash = Sha256::digest(publica);
    hash[..8].iter().map(|b| format!("{b:02x}")).collect()
}

pub fn fingerprint_de(publica: &[u8; 32]) -> String {
    let hex: String = publica.iter().map(|b| format!("{b:02X}")).collect();
    hex.as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn verificar_assinatura(publica_b64: &str, dados: &[u8], assinatura_b64: &str) -> Result<()> {
    let publica = B64
        .decode(publica_b64.as_bytes())
        .map_err(|_| anyhow!("chave pública em base64 inválida"))?;
    let publica: [u8; 32] = publica
        .try_into()
        .map_err(|_| anyhow!("tamanho de chave pública inválido"))?;

    let chave = VerifyingKey::from_bytes(&publica).map_err(|_| anyhow!("chave pública inválida"))?;

    let assinatura = B64
        .decode(assinatura_b64.as_bytes())
        .map_err(|_| anyhow!("assinatura em base64 inválida"))?;
    let assinatura = Signature::from_slice(&assinatura).map_err(|_| anyhow!("assinatura inválida"))?;

    chave
        .verify(dados, &assinatura)
        .map_err(|_| anyhow!("assinatura não confere"))
}

pub struct Handshake {
    segredo: StaticSecret,
    publica: [u8; 32],
}

impl Handshake {
    pub fn novo() -> Self {
        let segredo = StaticSecret::random_from_rng(OsRng);
        let publica = X25519Public::from(&segredo).to_bytes();
        Self { segredo, publica }
    }

    pub fn publica_b64(&self) -> String {
        B64.encode(self.publica)
    }

    /// Deriva duas chaves direcionais. `eu_menor` decide quem usa qual metade,
    /// para que os dois lados nunca cifrem com a mesma chave.
    pub fn derivar(
        &self,
        remota_b64: &str,
        eu_menor: bool,
    ) -> Result<([u8; 32], [u8; 32])> {
        let remota = B64
            .decode(remota_b64.as_bytes())
            .map_err(|_| anyhow!("chave efêmera em base64 inválida"))?;
        let remota: [u8; 32] = remota
            .try_into()
            .map_err(|_| anyhow!("tamanho de chave efêmera inválido"))?;

        let remota = X25519Public::from(remota);
        let segredo_compartilhado = self.segredo.diffie_hellman(&remota);
        if segredo_compartilhado.as_bytes().iter().all(|b| *b == 0) {
            return Err(anyhow!("segredo compartilhado inválido"));
        }

        let (mut a, mut b) = (self.publica, remota.to_bytes());
        if b < a {
            std::mem::swap(&mut a, &mut b);
        }
        let mut salt = Vec::with_capacity(64);
        salt.extend_from_slice(&a);
        salt.extend_from_slice(&b);

        let hk = Hkdf::<Sha256>::new(Some(&salt), segredo_compartilhado.as_bytes());
        let mut okm = [0u8; 64];
        hk.expand(INFO_CHAVE, &mut okm)
            .map_err(|_| anyhow!("falha ao derivar a chave da sessão"))?;

        let (k1, k2) = okm.split_at(32);
        let mut primeira = [0u8; 32];
        let mut segunda = [0u8; 32];
        primeira.copy_from_slice(k1);
        segunda.copy_from_slice(k2);

        if eu_menor {
            Ok((primeira, segunda))
        } else {
            Ok((segunda, primeira))
        }
    }
}

pub fn cifrar(chave: &[u8; 32], texto: &[u8]) -> Result<(String, String)> {
    let cifra =
        ChaCha20Poly1305::new_from_slice(chave).map_err(|_| anyhow!("chave de cifra inválida"))?;

    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);

    let dados = cifra
        .encrypt(Nonce::from_slice(&nonce), texto)
        .map_err(|_| anyhow!("falha ao cifrar"))?;

    Ok((B64.encode(nonce), B64.encode(dados)))
}

pub fn decifrar(chave: &[u8; 32], nonce_b64: &str, dados_b64: &str) -> Result<Vec<u8>> {
    let cifra =
        ChaCha20Poly1305::new_from_slice(chave).map_err(|_| anyhow!("chave de cifra inválida"))?;

    let nonce = B64
        .decode(nonce_b64.as_bytes())
        .map_err(|_| anyhow!("nonce em base64 inválido"))?;
    if nonce.len() != 12 {
        return Err(anyhow!("nonce com tamanho inválido"));
    }

    let dados = B64
        .decode(dados_b64.as_bytes())
        .map_err(|_| anyhow!("conteúdo cifrado em base64 inválido"))?;

    cifra
        .decrypt(Nonce::from_slice(&nonce), dados.as_ref())
        .map_err(|_| anyhow!("não consegui decifrar — chave errada ou dado adulterado"))
}

#[cfg(unix)]
fn restringir_arquivo(caminho: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissoes = fs::metadata(caminho)?.permissions();
    permissoes.set_mode(0o600);
    fs::set_permissions(caminho, permissoes)?;
    Ok(())
}

#[cfg(not(unix))]
fn restringir_arquivo(_caminho: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn peer_id_tem_16_caracteres_hex() {
        let id = peer_id_de(&[7u8; 32]);
        assert_eq!(id.len(), 16);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn dois_lados_derivam_as_mesmas_chaves() {
        let a = Handshake::novo();
        let b = Handshake::novo();

        let (a_envia, a_recebe) = a.derivar(&b.publica_b64(), true).unwrap();
        let (b_envia, b_recebe) = b.derivar(&a.publica_b64(), false).unwrap();

        assert_eq!(a_envia, b_recebe);
        assert_eq!(a_recebe, b_envia);
        assert_ne!(a_envia, a_recebe);
    }

    #[test]
    fn cifra_e_decifra_ida_e_volta() {
        let chave = [9u8; 32];
        let (nonce, dados) = cifrar(&chave, b"farmacia online").unwrap();
        let claro = decifrar(&chave, &nonce, &dados).unwrap();
        assert_eq!(claro, b"farmacia online");
    }

    #[test]
    fn chave_errada_nao_decifra() {
        let (nonce, dados) = cifrar(&[1u8; 32], b"segredo").unwrap();
        assert!(decifrar(&[2u8; 32], &nonce, &dados).is_err());
    }

    #[test]
    fn assinatura_confere_e_rejeita_adulteracao() {
        let dir = std::env::temp_dir().join(format!("pontolan-assina-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let identidade = Identidade::carregar_ou_criar(&dir).unwrap();

        let msg = b"hello";
        let assinatura = identidade.assinar(msg);
        let publica = identidade.publica_b64();

        assert!(verificar_assinatura(&publica, msg, &assinatura).is_ok());
        assert!(verificar_assinatura(&publica, b"hello2", &assinatura).is_err());

        let _ = std::fs::remove_dir_all(dir);
    }
}
