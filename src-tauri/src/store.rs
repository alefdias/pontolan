use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Arquivo {
    pub nome: String,
    pub tamanho: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caminho: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Mensagem {
    pub id: String,
    pub contato: String,
    /// `enviada` or `recebida`
    pub direcao: String,
    /// `texto` or `arquivo`
    pub tipo: String,
    pub texto: String,
    pub ts: i64,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arquivo: Option<Arquivo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Contato {
    pub nome: String,
    pub host: String,
    pub porta: u16,
    pub online: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mac: Option<String>,
    /// disponivel | ocupado | ausente | nao_perturbe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presenca: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Conversa {
    pub nome: String,
    pub online: bool,
    pub nao_lidas: i64,
    pub previa: String,
    pub ts: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presenca: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Chamada {
    pub id: String,
    pub contato: String,
    pub video: bool,
    /// `enviada` (I called) or `recebida`
    pub direcao: String,
    /// `atendida`, `perdida`, `recusada`, `falhou`
    pub status: String,
    pub inicio: i64,
    pub duracao: i64,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn abrir(caminho: &Path) -> Result<Self> {
        let conn = Connection::open(caminho)
            .with_context(|| format!("abrindo banco {}", caminho.display()))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;

        let store = Self { conn };
        store.criar_esquema()?;
        Ok(store)
    }

    fn criar_esquema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS settings (
                chave TEXT PRIMARY KEY,
                valor TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS contacts (
                nome        TEXT PRIMARY KEY,
                host        TEXT NOT NULL,
                porta       INTEGER NOT NULL,
                fingerprint TEXT,
                criado_em   INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS messages (
                id       TEXT PRIMARY KEY,
                contato  TEXT NOT NULL,
                direcao  TEXT NOT NULL,
                tipo     TEXT NOT NULL DEFAULT 'texto',
                texto    TEXT NOT NULL DEFAULT '',
                ts       INTEGER NOT NULL,
                status   TEXT NOT NULL DEFAULT 'pendente',
                arquivo  TEXT,
                lida     INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_messages_contato_ts
                ON messages (contato, ts);

            CREATE INDEX IF NOT EXISTS idx_messages_pendentes
                ON messages (contato, status);

            CREATE TABLE IF NOT EXISTS calls (
                id      TEXT PRIMARY KEY,
                contato TEXT NOT NULL,
                video   INTEGER NOT NULL DEFAULT 0,
                direcao TEXT NOT NULL,
                status  TEXT NOT NULL,
                inicio  INTEGER NOT NULL,
                duracao INTEGER NOT NULL DEFAULT 0,
                vista   INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_calls_inicio
                ON calls (inicio DESC);
            "#,
        )?;

        // Lightweight migration: `mac` was added after 0.2.0 and may not exist.
        let tem_mac = self
            .conn
            .prepare("SELECT 1 FROM pragma_table_info('contacts') WHERE name = 'mac'")?
            .exists([])?;
        if !tem_mac {
            self.conn
                .execute("ALTER TABLE contacts ADD COLUMN mac TEXT", [])?;
        }
        Ok(())
    }

    pub fn obter_config(&self, chave: &str) -> Result<Option<String>> {
        let valor = self
            .conn
            .query_row(
                "SELECT valor FROM settings WHERE chave = ?1",
                [chave],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        Ok(valor)
    }

    pub fn definir_config(&self, chave: &str, valor: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (chave, valor) VALUES (?1, ?2)
             ON CONFLICT(chave) DO UPDATE SET valor = excluded.valor",
            params![chave, valor],
        )?;
        Ok(())
    }

    pub fn contatos(&self) -> Result<Vec<Contato>> {
        let mut stmt = self
            .conn
            .prepare("SELECT nome, host, porta, fingerprint, mac FROM contacts ORDER BY nome")?;
        let linhas = stmt
            .query_map([], |r| {
                Ok(Contato {
                    nome: r.get(0)?,
                    host: r.get(1)?,
                    porta: r.get::<_, i64>(2)? as u16,
                    fingerprint: r.get(3)?,
                    mac: r.get(4)?,
                    presenca: None,
                    online: false,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }

    pub fn contato(&self, nome: &str) -> Result<Option<Contato>> {
        let contato = self
            .conn
            .query_row(
                "SELECT nome, host, porta, fingerprint, mac FROM contacts WHERE nome = ?1",
                [nome],
                |r| {
                    Ok(Contato {
                        nome: r.get(0)?,
                        host: r.get(1)?,
                        porta: r.get::<_, i64>(2)? as u16,
                        fingerprint: r.get(3)?,
                        mac: r.get(4)?,
                        presenca: None,
                        online: false,
                    })
                },
            )
            .optional()?;
        Ok(contato)
    }

    pub fn contato_por_fingerprint(&self, fp: &str) -> Result<Option<Contato>> {
        if fp.trim().is_empty() {
            return Ok(None);
        }
        let contato = self
            .conn
            .query_row(
                "SELECT nome, host, porta, fingerprint, mac FROM contacts WHERE fingerprint = ?1 LIMIT 1",
                [fp],
                |r| {
                    Ok(Contato {
                        nome: r.get(0)?,
                        host: r.get(1)?,
                        porta: r.get::<_, i64>(2)? as u16,
                        fingerprint: r.get(3)?,
                        mac: r.get(4)?,
                        presenca: None,
                        online: false,
                    })
                },
            )
            .optional()?;
        Ok(contato)
    }

    pub fn renomear_contato(&self, antigo: &str, novo: &str) -> Result<bool> {
        let novo = novo.trim();
        if antigo.is_empty() || novo.is_empty() || antigo == novo {
            return Ok(false);
        }
        if self.contato(novo)?.is_some() {
            return Ok(false);
        }
        let alterados = self.conn.execute(
            "UPDATE contacts SET nome = ?2 WHERE nome = ?1",
            params![antigo, novo],
        )?;
        if alterados == 0 {
            return Ok(false);
        }
        self.conn.execute(
            "UPDATE messages SET contato = ?2 WHERE contato = ?1",
            params![antigo, novo],
        )?;
        self.conn.execute(
            "UPDATE calls SET contato = ?2 WHERE contato = ?1",
            params![antigo, novo],
        )?;
        Ok(true)
    }

    pub fn salvar_contato(&self, nome: &str, host: &str, porta: u16) -> Result<()> {
        if nome.trim().is_empty() {
            return Err(anyhow::anyhow!("nome do contato vazio"));
        }
        if host.trim().is_empty() {
            return Err(anyhow::anyhow!("endereço do contato vazio"));
        }
        self.conn.execute(
            "INSERT INTO contacts (nome, host, porta, criado_em) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(nome) DO UPDATE SET host = excluded.host, porta = excluded.porta",
            params![nome.trim(), host.trim(), porta, crate::protocol::agora_ms()],
        )?;
        Ok(())
    }

    pub fn remover_contato(&self, nome: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM contacts WHERE nome = ?1", [nome])?;
        Ok(())
    }

    /// Returns the previous fingerprint (if any) to detect identity changes.
    pub fn definir_fingerprint(&self, nome: &str, fingerprint: &str) -> Result<Option<String>> {
        let anterior: Option<String> = self
            .conn
            .query_row(
                "SELECT fingerprint FROM contacts WHERE nome = ?1",
                [nome],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten();

        self.conn.execute(
            "UPDATE contacts SET fingerprint = ?2 WHERE nome = ?1",
            params![nome, fingerprint],
        )?;

        Ok(anterior.filter(|f| !f.is_empty()))
    }

    pub fn conversas(&self) -> Result<Vec<Conversa>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT c.nome,
                   m.tipo,
                   m.texto,
                   m.arquivo,
                   COALESCE(m.ts, 0) AS ts,
                   (SELECT COUNT(*) FROM messages x
                     WHERE x.contato = c.nome AND x.direcao = 'recebida' AND x.lida = 0) AS nao_lidas
              FROM contacts c
              LEFT JOIN messages m ON m.id = (
                   SELECT y.id FROM messages y
                    WHERE y.contato = c.nome
                      AND y.texto NOT LIKE '[edit:%'
                      AND y.texto NOT LIKE '[del:%'
                      AND y.texto NOT LIKE '[vote:%'
                      AND y.texto NOT LIKE '[rsvp:%'
                      AND y.texto NOT LIKE '[aviso-ok:%'
                    ORDER BY y.ts DESC, y.rowid DESC
                    LIMIT 1
              )
             ORDER BY COALESCE(m.ts, 0) DESC, c.nome ASC
            "#,
        )?;

        let linhas = stmt
            .query_map([], |r| {
                let tipo: Option<String> = r.get(1)?;
                let texto: Option<String> = r.get(2)?;
                let arquivo: Option<String> = r.get(3)?;
                Ok(Conversa {
                    nome: r.get(0)?,
                    online: false,
                    nao_lidas: r.get(5)?,
                    previa: montar_previa(tipo, texto, arquivo),
                    ts: r.get(4)?,
                    presenca: None,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(linhas)
    }

    pub fn mensagens(&self, contato: &str, limite: u32) -> Result<Vec<Mensagem>> {
        let limite = limite.clamp(1, 2000) as i64;
        let mut stmt = self.conn.prepare(
            r#"
            SELECT * FROM (
                SELECT id, contato, direcao, tipo, texto, ts, status, arquivo
                  FROM messages
                 WHERE contato = ?1
                 ORDER BY ts DESC, rowid DESC
                 LIMIT ?2
            ) ORDER BY ts ASC
            "#,
        )?;

        let linhas = stmt
            .query_map(params![contato, limite], linha_para_mensagem)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }

    pub fn inserir_mensagem(&self, m: &Mensagem) -> Result<()> {
        let arquivo = m.arquivo.as_ref().map(serde_json::to_string).transpose()?;

        self.conn.execute(
            "INSERT INTO messages (id, contato, direcao, tipo, texto, ts, status, arquivo, lida)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0)
             ON CONFLICT(id) DO UPDATE SET
                 status = excluded.status,
                 arquivo = COALESCE(excluded.arquivo, messages.arquivo),
                 lida = messages.lida",
            params![m.id, m.contato, m.direcao, m.tipo, m.texto, m.ts, m.status, arquivo],
        )?;
        Ok(())
    }

    pub fn atualizar_status(&self, id: &str, status: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE messages SET status = ?2 WHERE id = ?1",
            params![id, status],
        )?;
        Ok(())
    }

    pub fn atualizar_arquivo(&self, id: &str, arquivo: &Arquivo, status: &str) -> Result<()> {
        let json = serde_json::to_string(arquivo)?;
        self.conn.execute(
            "UPDATE messages SET arquivo = ?2, status = ?3 WHERE id = ?1",
            params![id, json, status],
        )?;
        Ok(())
    }

    /// Updates only the file metadata (used when moving old audio files
    /// to the app's internal folder without touching the message status).
    pub fn atualizar_caminho_arquivo(&self, id: &str, arquivo: &Arquivo) -> Result<()> {
        let json = serde_json::to_string(arquivo)?;
        self.conn.execute(
            "UPDATE messages SET arquivo = ?2 WHERE id = ?1",
            params![id, json],
        )?;
        Ok(())
    }

    /// Lists messages with file metadata for audio migration.
    pub fn mensagens_com_arquivo(&self) -> Result<Vec<(String, Arquivo)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, arquivo FROM messages WHERE arquivo IS NOT NULL")?;
        let linhas = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        let mut saida = Vec::new();
        for (id, json) in linhas {
            if let Ok(arquivo) = serde_json::from_str::<Arquivo>(&json) {
                saida.push((id, arquivo));
            }
        }
        Ok(saida)
    }

    pub fn marcar_lido(&self, contato: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE messages SET lida = 1 WHERE contato = ?1 AND direcao = 'recebida' AND lida = 0",
            [contato],
        )?;
        Ok(())
    }

    pub fn limpar_conversa(&self, contato: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM messages WHERE contato = ?1", [contato])?;
        Ok(())
    }

    /// Only text goes into the offline queue. Files require the recipient to be online.
    pub fn pendentes(&self, contato: &str) -> Result<Vec<Mensagem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, contato, direcao, tipo, texto, ts, status, arquivo
               FROM messages
              WHERE contato = ?1 AND direcao = 'enviada' AND status = 'pendente'
                AND tipo IN ('texto', 'arquivo')
              ORDER BY ts ASC",
        )?;
        let linhas = stmt
            .query_map([contato], linha_para_mensagem)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }

    /// Searches the full history (all conversations), optionally restricted to one contact.
    pub fn buscar_mensagens_filtrado(
        &self,
        termo: &str,
        contato: Option<&str>,
        limite: u32,
    ) -> Result<Vec<Mensagem>> {
        let termo = termo.trim();
        if termo.is_empty() {
            return Ok(Vec::new());
        }
        let filtro_contato = contato
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(str::to_string);
        let limite = limite.clamp(1, 500) as i64;
        let padrao = format!(
            "%{}%",
            termo
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        );
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, contato, direcao, tipo, texto, ts, status, arquivo
              FROM messages
             WHERE (texto LIKE ?1 ESCAPE '\' OR arquivo LIKE ?1 ESCAPE '\')
               AND (?2 IS NULL OR contato = ?2)
               AND texto NOT LIKE '[react:%'
               AND texto NOT LIKE '[edit:%'
               AND texto NOT LIKE '[del:%'
               AND texto NOT LIKE '[vote:%'
               AND texto NOT LIKE '[rsvp:%'
               AND texto NOT LIKE '[aviso-ok:%'
             ORDER BY ts DESC, rowid DESC
             LIMIT ?3
            "#,
        )?;
        let linhas = stmt
            .query_map(params![padrao, filtro_contato, limite], linha_para_mensagem)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }

    pub fn registrar_chamada(&self, c: &Chamada) -> Result<()> {
        self.conn.execute(
            "INSERT INTO calls (id, contato, video, direcao, status, inicio, duracao, vista)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)",
            params![
                c.id,
                c.contato,
                i64::from(c.video),
                c.direcao,
                c.status,
                c.inicio,
                c.duracao
            ],
        )?;
        Ok(())
    }

    pub fn chamadas(&self, contato: Option<&str>, limite: u32) -> Result<Vec<Chamada>> {
        let limite = limite.clamp(1, 500) as i64;
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, contato, video, direcao, status, inicio, duracao
              FROM calls
             WHERE (?1 IS NULL OR contato = ?1)
             ORDER BY inicio DESC
             LIMIT ?2
            "#,
        )?;
        let linhas = stmt
            .query_map(params![contato, limite], |r| {
                Ok(Chamada {
                    id: r.get(0)?,
                    contato: r.get(1)?,
                    video: r.get::<_, i64>(2)? != 0,
                    direcao: r.get(3)?,
                    status: r.get(4)?,
                    inicio: r.get(5)?,
                    duracao: r.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(linhas)
    }

    /// How many missed calls have not been seen yet (menu badge).
    pub fn chamadas_nao_vistas(&self) -> Result<i64> {
        let total = self.conn.query_row(
            "SELECT COUNT(*) FROM calls WHERE status = 'perdida' AND vista = 0",
            [],
            |r| r.get::<_, i64>(0),
        )?;
        Ok(total)
    }

    pub fn marcar_chamadas_vistas(&self) -> Result<()> {
        self.conn
            .execute("UPDATE calls SET vista = 1 WHERE status = 'perdida'", [])?;
        Ok(())
    }

    pub fn definir_mac(&self, nome: &str, mac: Option<&str>) -> Result<()> {
        let mac = mac.map(str::trim).filter(|m| !m.is_empty());
        self.conn.execute(
            "UPDATE contacts SET mac = ?2 WHERE nome = ?1",
            params![nome, mac],
        )?;
        Ok(())
    }

    pub fn mac_de(&self, nome: &str) -> Result<Option<String>> {
        let mac = self
            .conn
            .query_row("SELECT mac FROM contacts WHERE nome = ?1", [nome], |r| {
                r.get::<_, Option<String>>(0)
            })
            .optional()?
            .flatten();
        Ok(mac)
    }
}

fn linha_para_mensagem(r: &Row<'_>) -> rusqlite::Result<Mensagem> {
    let arquivo_json: Option<String> = r.get(7)?;
    let arquivo = arquivo_json
        .as_deref()
        .and_then(|json| serde_json::from_str::<Arquivo>(json).ok());

    Ok(Mensagem {
        id: r.get(0)?,
        contato: r.get(1)?,
        direcao: r.get(2)?,
        tipo: r.get(3)?,
        texto: r.get(4)?,
        ts: r.get(5)?,
        status: r.get(6)?,
        arquivo,
    })
}

/// Reaction emoji of a message in the format `[react:<id>:<emoji>]`.
fn emoji_reacao(texto: &str) -> Option<&str> {
    let resto = texto.strip_prefix("[react:")?.strip_suffix(']')?;
    let (_, emoji) = resto.split_once(':')?;
    if emoji.is_empty() {
        None
    } else {
        Some(emoji)
    }
}

/// Friendly name of a pixel effect in the format `[fx:<id>]` (e.g. `[fx:ui/confetti]`).
fn efeito_pixel(texto: &str) -> Option<String> {
    let id = texto.strip_prefix("[fx:")?.strip_suffix(']')?;
    if id.is_empty() || id.chars().any(char::is_whitespace) {
        return None;
    }
    let nome = id.rsplit('/').next()?;
    if nome.is_empty() {
        return None;
    }
    Some(nome.replace('-', " "))
}

fn montar_previa(tipo: Option<String>, texto: Option<String>, arquivo: Option<String>) -> String {
    match tipo.as_deref() {
        Some("arquivo") => {
            let nome = arquivo
                .as_deref()
                .and_then(|json| serde_json::from_str::<Arquivo>(json).ok())
                .map(|a| a.nome)
                .unwrap_or_else(|| "arquivo".to_string());
            format!("📎 {nome}")
        }
        Some(_) => {
            let bruto = texto.unwrap_or_default();
            if let Some(emoji) = emoji_reacao(bruto.trim()) {
                return format!("{emoji} Reação");
            }
            if let Some(nome) = efeito_pixel(bruto.trim()) {
                return format!("✨ Efeito: {nome}");
            }
            let limpo = bruto.replace('\n', " ");
            let limpo = limpo.trim();
            if limpo.chars().count() > 90 {
                let corte: String = limpo.chars().take(90).collect();
                format!("{corte}…")
            } else {
                limpo.to_string()
            }
        }
        None => String::new(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn store_temporario() -> (Store, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("pontolan-teste-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let caminho = dir.join("pontolan.db");
        (Store::abrir(&caminho).unwrap(), caminho)
    }

    fn texto(id: &str, direcao: &str, ts: i64) -> Mensagem {
        Mensagem {
            id: id.into(),
            contato: "farmacia".into(),
            direcao: direcao.into(),
            tipo: "texto".into(),
            texto: "oi".into(),
            ts,
            status: "entregue".into(),
            arquivo: None,
        }
    }

    #[test]
    fn busca_filtra_por_contato() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        store
            .salvar_contato("cozinha", "192.168.1.67", 47800)
            .unwrap();
        store
            .inserir_mensagem(&texto("1", "recebida", 100))
            .unwrap();
        let mut outra = texto("2", "recebida", 110);
        outra.contato = "cozinha".into();
        store.inserir_mensagem(&outra).unwrap();

        let so_farmacia = store
            .buscar_mensagens_filtrado("oi", Some("farmacia"), 50)
            .unwrap();
        assert_eq!(so_farmacia.len(), 1);
        assert_eq!(so_farmacia[0].contato, "farmacia");

        let todas = store.buscar_mensagens_filtrado("oi", None, 50).unwrap();
        assert_eq!(todas.len(), 2);
    }

    #[test]
    fn grava_e_le_mensagens_em_ordem() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        store
            .inserir_mensagem(&texto("2", "recebida", 200))
            .unwrap();
        store.inserir_mensagem(&texto("1", "enviada", 100)).unwrap();

        let lista = store.mensagens("farmacia", 50).unwrap();
        assert_eq!(lista.len(), 2);
        assert_eq!(lista[0].id, "1");
        assert_eq!(lista[1].id, "2");
    }

    #[test]
    fn conta_nao_lidas_e_zera_ao_marcar() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        store.inserir_mensagem(&texto("a", "recebida", 10)).unwrap();
        store.inserir_mensagem(&texto("b", "recebida", 20)).unwrap();

        let conversas = store.conversas().unwrap();
        assert_eq!(conversas[0].nao_lidas, 2);

        store.marcar_lido("farmacia").unwrap();
        let conversas = store.conversas().unwrap();
        assert_eq!(conversas[0].nao_lidas, 0);
    }

    #[test]
    fn fila_offline_traz_apenas_texto_pendente() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();

        let mut pendente = texto("p", "enviada", 1);
        pendente.status = "pendente".into();
        store.inserir_mensagem(&pendente).unwrap();

        let mut enviada = texto("e", "enviada", 2);
        enviada.status = "enviado".into();
        store.inserir_mensagem(&enviada).unwrap();

        let fila = store.pendentes("farmacia").unwrap();
        assert_eq!(fila.len(), 1);
        assert_eq!(fila[0].id, "p");
    }

    #[test]
    fn fila_offline_inclui_arquivo_pendente() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();

        let mut audio = texto("a", "enviada", 1);
        audio.tipo = "arquivo".into();
        audio.texto = String::new();
        audio.status = "pendente".into();
        audio.arquivo = Some(Arquivo {
            nome: "audio-20261230-123456.wav".into(),
            tamanho: 10,
            caminho: Some("/tmp/audio.wav".into()),
            sha256: None,
            status: "pendente".into(),
        });
        store.inserir_mensagem(&audio).unwrap();

        let fila = store.pendentes("farmacia").unwrap();
        assert_eq!(fila.len(), 1);
        assert_eq!(fila[0].id, "a");
        assert_eq!(fila[0].tipo, "arquivo");
    }

    #[test]
    fn fingerprint_anterior_e_devolvido() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("cozinha", "192.168.1.70", 47800)
            .unwrap();
        assert!(store
            .definir_fingerprint("cozinha", "AAAA")
            .unwrap()
            .is_none());
        assert_eq!(
            store
                .definir_fingerprint("cozinha", "BBBB")
                .unwrap()
                .as_deref(),
            Some("AAAA")
        );
    }

    #[test]
    fn previa_de_arquivo_mostra_nome() {
        let (store, _) = temp_store();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        let mut m = texto("f", "recebida", 5);
        m.tipo = "arquivo".into();
        m.texto = String::new();
        m.arquivo = Some(Arquivo {
            nome: "nota.pdf".into(),
            tamanho: 10,
            caminho: None,
            sha256: None,
            status: "recebido".into(),
        });
        store.inserir_mensagem(&m).unwrap();

        assert_eq!(store.conversas().unwrap()[0].previa, "📎 nota.pdf");
    }

    #[test]
    fn previa_de_reacao_mostra_o_emoji() {
        let (store, _) = temp_store();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        store
            .inserir_mensagem(&texto("m1", "recebida", 10))
            .unwrap();

        let mut reacao = texto("r1", "enviada", 20);
        reacao.texto = "[react:m1:🙏]".into();
        store.inserir_mensagem(&reacao).unwrap();

        assert_eq!(store.conversas().unwrap()[0].previa, "🙏 Reação");
    }

    #[test]
    fn previa_de_efeito_pixel_mostra_nome() {
        let (store, _) = temp_store();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        store
            .inserir_mensagem(&texto("m1", "recebida", 10))
            .unwrap();

        let mut efeito = texto("f1", "enviada", 20);
        efeito.texto = "[fx:ui/confetti]".into();
        store.inserir_mensagem(&efeito).unwrap();

        assert_eq!(store.conversas().unwrap()[0].previa, "✨ Efeito: confetti");
    }

    #[test]
    fn previa_ignora_edicao_e_exclusao() {
        let (store, _) = temp_store();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        let mut m = texto("m1", "recebida", 10);
        m.texto = "mensagem original".into();
        store.inserir_mensagem(&m).unwrap();

        let mut edicao = texto("e1", "recebida", 20);
        edicao.texto = "[edit:m1:texto novo]".into();
        store.inserir_mensagem(&edicao).unwrap();

        let mut exclusao = texto("d1", "recebida", 30);
        exclusao.texto = "[del:m1]".into();
        store.inserir_mensagem(&exclusao).unwrap();

        assert_eq!(store.conversas().unwrap()[0].previa, "mensagem original");
    }

    #[test]
    fn busca_ignora_mensagens_de_reacao() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        let mut reacao = texto("r1", "enviada", 10);
        reacao.texto = "[react:m1:🙏]".into();
        store.inserir_mensagem(&reacao).unwrap();

        assert!(store
            .buscar_mensagens_filtrado("react", None, 50)
            .unwrap()
            .is_empty());
        assert!(store
            .buscar_mensagens_filtrado("🙏", None, 50)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn busca_encontra_texto_em_qualquer_conversa() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();
        store
            .salvar_contato("cozinha", "192.168.1.67", 47800)
            .unwrap();

        let mut a = texto("m1", "recebida", 10);
        a.texto = "pedido 50% de desconto".into();
        store.inserir_mensagem(&a).unwrap();

        let mut b = texto("m2", "enviada", 20);
        b.contato = "cozinha".into();
        b.texto = "nota fiscal pronta".into();
        store.inserir_mensagem(&b).unwrap();

        let achados = store.buscar_mensagens_filtrado("nota", None, 50).unwrap();
        assert_eq!(achados.len(), 1);
        assert_eq!(achados[0].contato, "cozinha");

        // The `%` in the text is literal, not a wildcard.
        let literais = store.buscar_mensagens_filtrado("50%", None, 50).unwrap();
        assert_eq!(literais.len(), 1);

        assert!(store
            .buscar_mensagens_filtrado("   ", None, 50)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn chamadas_perdidas_contam_e_somem_ao_marcar_vistas() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();

        for (i, (direcao, status)) in [
            ("recebida", "perdida"),
            ("recebida", "perdida"),
            ("enviada", "atendida"),
        ]
        .iter()
        .enumerate()
        {
            store
                .registrar_chamada(&Chamada {
                    id: format!("c{i}"),
                    contato: "farmacia".into(),
                    video: i == 2,
                    direcao: (*direcao).into(),
                    status: (*status).into(),
                    inicio: 1000 + i as i64,
                    duracao: if *status == "atendida" { 42 } else { 0 },
                })
                .unwrap();
        }

        assert_eq!(store.chamadas_nao_vistas().unwrap(), 2);

        let lista = store.chamadas(Some("farmacia"), 10).unwrap();
        assert_eq!(lista.len(), 3);
        assert_eq!(lista[0].id, "c2"); // most recent first
        assert!(lista[0].video);
        assert_eq!(lista[0].duracao, 42);

        store.marcar_chamadas_vistas().unwrap();
        assert_eq!(store.chamadas_nao_vistas().unwrap(), 0);
        assert_eq!(store.chamadas(None, 10).unwrap().len(), 3);
    }

    #[test]
    fn mac_vai_e_volta_pelo_contato() {
        let (store, _) = store_temporario();
        store
            .salvar_contato("farmacia", "192.168.1.66", 47800)
            .unwrap();

        assert!(store.mac_de("farmacia").unwrap().is_none());
        store
            .definir_mac("farmacia", Some("AA:BB:CC:01:02:03"))
            .unwrap();
        assert_eq!(
            store.mac_de("farmacia").unwrap().as_deref(),
            Some("AA:BB:CC:01:02:03")
        );
        assert_eq!(
            store.contato("farmacia").unwrap().unwrap().mac.as_deref(),
            Some("AA:BB:CC:01:02:03")
        );

        // Empty deletes it.
        store.definir_mac("farmacia", Some("  ")).unwrap();
        assert!(store.mac_de("farmacia").unwrap().is_none());
    }

    fn temp_store() -> (Store, std::path::PathBuf) {
        store_temporario()
    }
}
