//! Bridge between the frontend (Svelte) and the Rust core.
//!
//! Every command returns exactly the format `src/lib/api.js` expects.
//! Errors become a human-readable `String` in Portuguese — the frontend shows it directly in the toast.

use std::{path::PathBuf, sync::Arc, time::Duration};

use anyhow::{Context, Result};
use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::State;
use tokio::{net::TcpStream, time::timeout};

use crate::{
    discovery, inatividade, log,
    net::{self, AppState, Descoberto},
    protocol,
    store::{Chamada, Contato, Conversa, Mensagem},
    wol, zipar,
};

type Estado<'a> = State<'a, Arc<AppState>>;
type Res<T> = std::result::Result<T, String>;

const LIMITE_MENSAGENS: u32 = 300;
const LIMITE_EXPORTACAO: u32 = 2000;
const MAX_TEXTO: usize = 8000;
const MAX_NOME: usize = 40;
const TIMEOUT_TESTE: Duration = Duration::from_secs(3);

fn erro<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn validar_nome(nome: &str) -> Res<()> {
    if nome.trim().is_empty() {
        return Err("o nome não pode ficar vazio".into());
    }
    if nome.chars().count() > MAX_NOME {
        return Err(format!("nome muito longo (máximo {MAX_NOME} caracteres)"));
    }
    if nome.chars().any(char::is_control) {
        return Err("o nome tem caracteres inválidos".into());
    }
    Ok(())
}

fn validar_contato(nome: &str, host: &str, porta: u16) -> Res<()> {
    validar_nome(nome)?;
    if host.trim().is_empty() {
        return Err("informe o endereço IP da máquina".into());
    }
    if porta == 0 {
        return Err("porta inválida".into());
    }
    Ok(())
}

#[derive(Serialize)]
pub(crate) struct Status {
    nome: String,
    porta: u16,
    ips: Vec<String>,
    fingerprint: String,
    versao: String,
    online: usize,
    dados: String,
    /// disponivel | ocupado | ausente | nao_perturbe
    presenca: String,
    /// True when "ocupado" was set automatically by inactivity.
    auto_ocioso: bool,
    /// Inactivity threshold in minutes (0 disables auto-away).
    auto_away_min: u32,
    chamadas_perdidas: i64,
    invisivel: bool,
}

#[tauri::command]
pub fn status(state: Estado<'_>) -> Res<Status> {
    let online = state.online().len();
    let presenca = state.presenca_local();
    let chamadas_perdidas = state.db().chamadas_nao_vistas().unwrap_or(0);
    let invisivel = state.eh_invisivel();
    Ok(Status {
        nome: state.nome_local(),
        porta: state.porta,
        ips: net::ips_locais(),
        fingerprint: state.identidade.fingerprint(),
        versao: env!("CARGO_PKG_VERSION").to_string(),
        online,
        dados: state.dados.to_string_lossy().to_string(),
        presenca,
        auto_ocioso: state.auto_ocioso(),
        auto_away_min: state.auto_away_minutos(),
        chamadas_perdidas,
        invisivel,
    })
}

#[tauri::command]
pub fn list_contacts(state: Estado<'_>) -> Res<Vec<Contato>> {
    state.contatos().map_err(erro)
}

#[tauri::command]
pub fn list_conversations(state: Estado<'_>) -> Res<Vec<Conversa>> {
    state.conversas().map_err(erro)
}

#[tauri::command]
pub fn list_messages(state: Estado<'_>, nome: String, limite: Option<u32>) -> Res<Vec<Mensagem>> {
    let limite = limite.unwrap_or(LIMITE_MENSAGENS);
    state.db().mensagens(&nome, limite).map_err(erro)
}

#[tauri::command]
pub fn add_contact(state: Estado<'_>, nome: String, host: String, porta: u16) -> Res<()> {
    let nome = nome.trim();
    let host = host.trim();
    validar_contato(nome, host, porta)?;

    if state.db().contato(nome).map_err(erro)?.is_some() {
        return Err(format!(
            "já existe uma máquina chamada \"{nome}\" — use Editar na agenda para trocar o IP"
        ));
    }
    conferir_ip_livre(&state, nome, host)?;

    state.desocultar_contato(nome);
    state.db().salvar_contato(nome, host, porta).map_err(erro)?;
    log::info(
        "auditoria",
        &format!("contato adicionado: {nome} ({host}:{porta})"),
    );
    state.emitir("contatos", json!({}));
    Ok(())
}

/// Prevents two entries for the same machine: on a network with many stations this
/// creates duplicate conversations and confusion about which IP is correct.
fn conferir_ip_livre(state: &Estado<'_>, nome: &str, host: &str) -> Res<()> {
    let ocupado = state
        .contatos()
        .map_err(erro)?
        .into_iter()
        .find(|c| c.host == host && c.nome != nome);
    if let Some(outro) = ocupado {
        return Err(format!(
            "o IP {host} já está na agenda como \"{}\" — ajuste a outra entrada primeiro",
            outro.nome
        ));
    }
    Ok(())
}
#[tauri::command]
pub fn update_contact(state: Estado<'_>, nome: String, host: String, porta: u16) -> Res<()> {
    let nome = nome.trim();
    let host = host.trim();
    validar_contato(nome, host, porta)?;
    conferir_ip_livre(&state, nome, host)?;

    state.desocultar_contato(nome);
    state.db().salvar_contato(nome, host, porta).map_err(erro)?;
    log::info(
        "auditoria",
        &format!("contato atualizado: {nome} ({host}:{porta})"),
    );
    state.emitir("contatos", json!({}));
    Ok(())
}

#[tauri::command]
pub fn remove_contact(state: Estado<'_>, nome: String) -> Res<()> {
    let limpo = nome.trim();
    state.ocultar_contato(limpo);
    let _ = state.db().limpar_conversa(limpo);
    state.db().remover_contato(limpo).map_err(erro)?;
    log::info("auditoria", &format!("contato removido: {limpo}"));
    state.emitir("contatos", json!({}));
    Ok(())
}

#[derive(Serialize)]
pub(crate) struct Resposta {
    ok: bool,
    nome: Option<String>,
    mensagem: Option<String>,
}

#[tauri::command]
pub async fn connect(state: Estado<'_>, nome: String) -> Res<Resposta> {
    let alvo = nome.trim().to_string();
    if alvo.is_empty() {
        return Ok(Resposta {
            ok: false,
            nome: None,
            mensagem: Some("informe o nome da máquina".into()),
        });
    }

    let st = state.inner().clone();
    match net::discar(st, alvo).await {
        Ok(nome_remoto) => Ok(Resposta {
            ok: true,
            nome: Some(nome_remoto),
            mensagem: None,
        }),
        Err(e) => Ok(Resposta {
            ok: false,
            nome: None,
            mensagem: Some(e.to_string()),
        }),
    }
}

#[tauri::command]
pub fn send_message(state: Estado<'_>, nome: String, texto: String) -> Res<Mensagem> {
    let conteudo = texto.trim().to_string();
    if conteudo.is_empty() {
        return Err("a mensagem está vazia".into());
    }
    if conteudo.chars().count() > MAX_TEXTO {
        return Err(format!(
            "mensagem muito longa (máximo {MAX_TEXTO} caracteres)"
        ));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let ts = protocol::agora_ms();
    let online = state.esta_online(&nome);

    let mut mensagem = Mensagem {
        id: id.clone(),
        contato: nome.clone(),
        direcao: "enviada".into(),
        tipo: "texto".into(),
        texto: conteudo.clone(),
        ts,
        status: if online {
            "enviado".into()
        } else {
            "pendente".into()
        },
        arquivo: None,
    };

    state.db().inserir_mensagem(&mensagem).map_err(erro)?;

    if online {
        let enviado = state.enviar_json(
            &nome,
            &json!({ "type": "msg", "id": id, "ts": ts, "texto": conteudo }),
        );

        if !enviado {
            state.db().atualizar_status(&id, "pendente").map_err(erro)?;
            mensagem.status = "pendente".into();
        }
    }

    state.emitir("contatos", json!({}));
    Ok(mensagem)
}

#[tauri::command]
pub fn typing(state: Estado<'_>, nome: String) -> Res<()> {
    state.enviar_json(&nome, &json!({ "type": "typing", "on": true }));
    Ok(())
}

#[tauri::command]
pub fn call_signal(state: Estado<'_>, nome: String, sinal: Value) -> Res<()> {
    state.enviar_json(&nome, &json!({ "type": "call-signal", "sinal": sinal }));
    Ok(())
}

#[tauri::command]
pub fn remote_signal(state: Estado<'_>, nome: String, sinal: Value) -> Res<()> {
    state.enviar_json(&nome, &json!({ "type": "remote-signal", "sinal": sinal }));
    Ok(())
}

#[tauri::command]
pub fn remote_input(state: Estado<'_>, nome: String, evento: Value) -> Res<()> {
    state.enviar_json(&nome, &json!({ "type": "remote-input", "evento": evento }));
    Ok(())
}

#[tauri::command]
pub fn capture_primary_screen() -> Res<String> {
    #[cfg(windows)]
    {
        use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
        let monitores =
            xcap::Monitor::all().map_err(|e| format!("erro listando monitores: {e}"))?;
        let monitor = monitores
            .into_iter()
            .find(|m| m.is_primary())
            .or_else(|| xcap::Monitor::all().ok()?.into_iter().next())
            .ok_or_else(|| "nenhum monitor encontrado".to_string())?;
        let rgba = monitor
            .capture_image()
            .map_err(|e| format!("erro capturando tela: {e}"))?;
        let (w, h) = (rgba.width(), rgba.height());
        let dyn_img = image::DynamicImage::ImageRgba8(
            image::RgbaImage::from_raw(w, h, rgba.into_raw())
                .ok_or_else(|| "falha ao montar imagem da tela".to_string())?,
        );
        let redim = if w > 1280 {
            let nova_h = (h as u64 * 1280 / w as u64).max(1) as u32;
            dyn_img.resize(1280, nova_h, image::imageops::FilterType::Triangle)
        } else {
            dyn_img
        };
        let rgb = redim.to_rgb8();
        let mut buf = Vec::with_capacity(64 * 1024);
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 58);
        enc.encode_image(&rgb)
            .map_err(|e| format!("erro codificando frame JPEG: {e}"))?;
        Ok(format!("data:image/jpeg;base64,{}", B64.encode(buf)))
    }
    #[cfg(not(windows))]
    {
        Err("use_display_media".to_string())
    }
}

#[tauri::command]
pub fn save_clipboard_image(bytes: Vec<u8>) -> Res<String> {
    let dir = std::env::temp_dir().join("pontolan-prints");
    std::fs::create_dir_all(&dir).map_err(|e| format!("erro criando pasta: {e}"))?;
    let nome = format!("print-{}.png", chrono::Local::now().format("%Y%m%d-%H%M%S"));
    let caminho = dir.join(nome);
    std::fs::write(&caminho, &bytes).map_err(|e| format!("erro salvando print: {e}"))?;
    Ok(caminho.to_string_lossy().to_string())
}

#[tauri::command]
pub fn save_voice_note(state: Estado<'_>, bytes: Vec<u8>, ext: Option<String>) -> Res<String> {
    // Audio files live inside the app data folder (`.../sistema`), not in Downloads.
    let dir = net::pasta_audios(&state.dados);
    std::fs::create_dir_all(&dir).map_err(|e| format!("erro criando pasta de áudio: {e}"))?;
    let extensao = match ext.as_deref().map(str::trim) {
        Some("wav" | "mp3" | "ogg" | "webm" | "m4a") => ext.as_deref().unwrap_or("wav"),
        _ => "wav",
    };
    let nome = format!(
        "audio-{}.{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S"),
        extensao
    );
    let caminho = dir.join(nome);
    std::fs::write(&caminho, &bytes).map_err(|e| format!("erro salvando áudio: {e}"))?;
    Ok(caminho.to_string_lossy().to_string())
}

#[tauri::command]
pub fn open_file(caminho: String) -> Res<()> {
    #[cfg(windows)]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &caminho])
            .spawn()
            .map_err(|e| format!("não foi possível abrir o arquivo: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(&caminho)
            .spawn()
            .map_err(|e| format!("não foi possível abrir o arquivo: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn open_folder(caminho: String) -> Res<()> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{caminho}"))
            .spawn()
            .map_err(|e| format!("não foi possível abrir a pasta: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        let pasta = std::path::Path::new(&caminho)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or(caminho);
        std::process::Command::new("xdg-open")
            .arg(&pasta)
            .spawn()
            .map_err(|e| format!("não foi possível abrir a pasta: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn clear_conversation(state: Estado<'_>, nome: String) -> Res<()> {
    state.db().limpar_conversa(&nome).map_err(erro)?;
    Ok(())
}

#[tauri::command]
pub fn mark_read(state: Estado<'_>, nome: String) -> Res<()> {
    state.db().marcar_lido(&nome).map_err(erro)?;
    Ok(())
}

#[derive(Serialize)]
pub(crate) struct Diagnostico {
    ok: bool,
    latencia_ms: u64,
    mensagem: String,
}

#[tauri::command]
pub async fn diagnose(state: Estado<'_>, nome: String) -> Res<Diagnostico> {
    let contato = state
        .db()
        .contato(&nome)
        .map_err(erro)?
        .ok_or_else(|| format!("{nome} não está na agenda"))?;

    let endereco = format!("{}:{}", contato.host, contato.porta);
    let inicio = std::time::Instant::now();

    let resultado = timeout(TIMEOUT_TESTE, TcpStream::connect(&endereco)).await;

    Ok(match resultado {
        Ok(Ok(_)) => Diagnostico {
            ok: true,
            latencia_ms: inicio.elapsed().as_millis() as u64,
            mensagem: String::new(),
        },
        Ok(Err(e)) => Diagnostico {
            ok: false,
            latencia_ms: 0,
            mensagem: format!("sem resposta em {endereco} ({e})"),
        },
        Err(_) => Diagnostico {
            ok: false,
            latencia_ms: 0,
            mensagem: format!("tempo esgotado em {endereco} — firewall?"),
        },
    })
}

#[tauri::command]
pub fn discovered(state: Estado<'_>) -> Vec<Descoberto> {
    state.lista_descobertos()
}

#[derive(Serialize)]
pub(crate) struct Exportado {
    caminho: String,
}

fn pasta_exportacao() -> Result<PathBuf> {
    let dir = net::pasta_downloads()?.join("exportacoes");
    std::fs::create_dir_all(&dir).with_context(|| format!("criando {}", dir.display()))?;
    Ok(dir)
}

#[tauri::command]
pub fn export_conversation(state: Estado<'_>, nome: String) -> Res<Exportado> {
    let mensagens = state
        .db()
        .mensagens(&nome, LIMITE_EXPORTACAO)
        .map_err(erro)?;

    let dir = pasta_exportacao().map_err(erro)?;
    let carimbo = Local::now().format("%Y-%m-%d_%H%M%S");
    let arquivo = format!("{}-{carimbo}.txt", net::sanitizar_nome(&nome));
    let caminho = dir.join(arquivo);

    let mut texto = String::new();
    texto.push_str(&format!("Conversa com {nome}\n"));
    texto.push_str(&format!(
        "Exportada em {}\n",
        Local::now().format("%d/%m/%Y %H:%M")
    ));
    texto.push_str(&"=".repeat(60));
    texto.push_str("\n\n");

    for m in mensagens {
        let hora = Local
            .timestamp_millis_opt(m.ts)
            .single()
            .map(|d| d.format("%d/%m/%Y %H:%M").to_string())
            .unwrap_or_else(|| "?".to_string());

        let autor = if m.direcao == "enviada" {
            "eu"
        } else {
            nome.as_str()
        };
        let corpo = if m.tipo == "arquivo" {
            match m.arquivo.as_ref() {
                Some(a) => format!("📎 {} ({} bytes)", a.nome, a.tamanho),
                None => "📎 arquivo".to_string(),
            }
        } else {
            m.texto
        };

        texto.push_str(&format!("[{hora}] {autor}: {corpo}\n"));
    }

    std::fs::write(&caminho, texto)
        .with_context(|| format!("gravando {}", caminho.display()))
        .map_err(erro)?;

    Ok(Exportado {
        caminho: caminho.to_string_lossy().to_string(),
    })
}

#[derive(Serialize, Deserialize)]
pub(crate) struct ContatoArquivo {
    nome: String,
    host: String,
    #[serde(default)]
    porta: Option<u16>,
    #[serde(default)]
    mac: Option<String>,
}

#[tauri::command]
pub fn export_contacts(state: Estado<'_>) -> Res<Exportado> {
    let contatos = state.contatos().map_err(erro)?;
    let mut lista = Vec::with_capacity(contatos.len());
    for c in contatos {
        lista.push(ContatoArquivo {
            nome: c.nome,
            host: c.host,
            porta: Some(c.porta),
            mac: c.mac,
        });
    }

    let dir = pasta_exportacao().map_err(erro)?;
    let caminho = dir.join("agenda-pontolan.json");
    let json = serde_json::to_vec_pretty(&lista).map_err(erro)?;
    std::fs::write(&caminho, json)
        .with_context(|| format!("gravando {}", caminho.display()))
        .map_err(erro)?;

    Ok(Exportado {
        caminho: caminho.to_string_lossy().to_string(),
    })
}

fn parse_contatos_importados(texto: &str) -> Res<Vec<ContatoArquivo>> {
    let corpo = texto.trim().trim_start_matches('\u{feff}');
    if corpo.is_empty() {
        return Err("o arquivo está vazio".into());
    }
    if corpo.starts_with('[') || corpo.starts_with('{') {
        let valor: Value = serde_json::from_str(corpo).map_err(|_| {
            "o arquivo não é uma agenda válida (use JSON ou CSV com nome, host e porta)".to_string()
        })?;
        return if valor.is_array() {
            serde_json::from_value(valor)
                .map_err(|_| "a agenda JSON contém um contato inválido".to_string())
        } else {
            let contatos = valor
                .get("contatos")
                .cloned()
                .ok_or_else(|| "o arquivo não tem a lista \"contatos\"".to_string())?;
            serde_json::from_value(contatos)
                .map_err(|_| "a agenda JSON contém um contato inválido".to_string())
        };
    }

    // CSV: nome,host[,porta][,mac]; a header row is optional.
    let mut lista = Vec::new();
    for (indice, linha) in corpo.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() {
            continue;
        }
        let campos: Vec<String> = linha
            .split(',')
            .map(|c| c.trim().trim_matches('"').trim().to_string())
            .collect();
        if indice == 0
            && campos
                .first()
                .map(|c| c.eq_ignore_ascii_case("nome") || c.eq_ignore_ascii_case("name"))
                .unwrap_or(false)
        {
            continue;
        }
        if campos.len() < 2 {
            return Err(format!(
                "linha {} inválida no CSV (use nome,host,porta,mac)",
                indice + 1
            ));
        }
        let porta = match campos.get(2).map(|s| s.as_str()) {
            Some(v) if !v.is_empty() => Some(
                v.parse::<u16>()
                    .map_err(|_| format!("porta inválida na linha {}", indice + 1))?,
            ),
            _ => None,
        };
        let mac = campos.get(3).filter(|m| !m.is_empty()).cloned();
        lista.push(ContatoArquivo {
            nome: campos[0].clone(),
            host: campos[1].clone(),
            porta,
            mac,
        });
    }
    if lista.is_empty() {
        return Err("nenhum contato encontrado no arquivo".into());
    }
    Ok(lista)
}

#[tauri::command]
pub fn import_contacts(state: Estado<'_>, caminho: String) -> Res<Value> {
    let texto = std::fs::read_to_string(&caminho)
        .with_context(|| format!("abrindo {caminho}"))
        .map_err(erro)?;

    let lista = parse_contatos_importados(&texto)?;

    let mut importados = 0usize;
    for contato in lista {
        let porta = contato.porta.unwrap_or(net::PORTA_PADRAO);
        if validar_contato(contato.nome.trim(), contato.host.trim(), porta).is_err() {
            continue;
        }
        if state
            .db()
            .salvar_contato(contato.nome.trim(), contato.host.trim(), porta)
            .is_ok()
        {
            let mac = contato.mac.unwrap_or_default();
            let mac = mac.trim();
            if !mac.is_empty() && wol::normalizar_mac(mac).is_ok() {
                let _ = state.db().definir_mac(contato.nome.trim(), Some(mac));
            }
            importados += 1;
        }
    }

    log::info(
        "auditoria",
        &format!("agenda importada: {importados} contato(s)"),
    );
    state.emitir("contatos", json!({}));
    Ok(json!({ "importados": importados }))
}

#[tauri::command]
pub fn update_settings(state: Estado<'_>, nome: String) -> Res<()> {
    let limpo = nome.trim().to_string();
    validar_nome(&limpo)?;

    state.db().definir_config("nome", &limpo).map_err(erro)?;
    state.definir_nome(&limpo);
    state.anunciar_nome(&limpo);

    let st = state.inner().clone();
    discovery::reanunciar(&st);

    state.emitir("contatos", json!({}));
    Ok(())
}

#[tauri::command]
pub fn set_privacy(state: Estado<'_>, invisivel: bool) -> Res<()> {
    state.definir_invisivel(invisivel).map_err(erro)?;
    let st = state.inner().clone();
    discovery::reanunciar(&st);
    state.emitir("contatos", json!({}));
    Ok(())
}

#[tauri::command]
pub fn discover_now(state: Estado<'_>) -> Res<()> {
    let st = state.inner().clone();
    discovery::procurar_agora(&st);
    Ok(())
}

#[tauri::command]
pub async fn request_peer_by_ip(state: Estado<'_>, host: String, porta: Option<u16>) -> Res<Value> {
    let bruto = host.trim();
    if bruto.is_empty() {
        return Err("informe o endereço IP da máquina".into());
    }
    let (h, p) = if let Some((ip, pt)) = bruto.rsplit_once(':') {
        let porta_parse = pt
            .parse::<u16>()
            .unwrap_or(porta.unwrap_or(net::PORTA_PADRAO));
        (ip.trim().to_string(), porta_parse)
    } else {
        (bruto.to_string(), porta.unwrap_or(net::PORTA_PADRAO))
    };

    let st = state.inner().clone();
    net::solicitar_por_ip(st, h, p).await.map_err(erro)
}

#[tauri::command]
pub fn respond_pair_request(state: Estado<'_>, id: String, aceitar: bool) -> Res<()> {
    let tx = state
        .convites_pendentes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(id.trim());
    if let Some(sender) = tx {
        let _ = sender.send(aceitar);
    }
    log::info(
        "auditoria",
        &format!(
            "solicitação de pareamento {}: {}",
            if aceitar { "aceita" } else { "recusada" },
            id.trim()
        ),
    );
    Ok(())
}

#[tauri::command]
pub async fn send_file(state: Estado<'_>, nome: String, caminho: String) -> Res<Mensagem> {
    let st = state.inner().clone();
    net::oferecer_arquivo(&st, &nome, &caminho)
        .await
        .map_err(erro)
}

#[tauri::command]
pub async fn accept_file(state: Estado<'_>, nome: String, id: String) -> Res<()> {
    let st = state.inner().clone();
    log::info("auditoria", &format!("arquivo aceito de {nome}: {id}"));
    net::aceitar_arquivo(&st, &nome, &id).await.map_err(erro)
}

#[tauri::command]
pub async fn reject_file(state: Estado<'_>, nome: String, id: String) -> Res<()> {
    let st = state.inner().clone();
    log::info("auditoria", &format!("arquivo recusado de {nome}: {id}"));
    net::recusar_arquivo(&st, &nome, &id).await.map_err(erro)
}

#[tauri::command]
pub async fn cancel_file(state: Estado<'_>, nome: String, id: String) -> Res<()> {
    let st = state.inner().clone();
    net::cancelar_arquivo(&st, &nome, &id).await.map_err(erro)
}

// ---------------------------------------------------------------- history

/// Searches the entire history (all conversations), not just what the screen has.
/// An optional `contato` restricts results to one conversation.
#[tauri::command]
pub fn search_messages(
    state: Estado<'_>,
    termo: String,
    contato: Option<String>,
    limite: Option<u32>,
) -> Res<Vec<Mensagem>> {
    let limite = limite.unwrap_or(200);
    state
        .db()
        .buscar_mensagens_filtrado(&termo, contato.as_deref(), limite)
        .map_err(erro)
}

// -------------------------------------------------------------- diagnostics

#[derive(Serialize)]
pub(crate) struct ItemDiagnostico {
    nome: String,
    ok: bool,
    detalhe: String,
}

#[derive(Serialize)]
pub(crate) struct DiagnosticoSistema {
    ok: bool,
    versao: String,
    checks: Vec<ItemDiagnostico>,
}

#[tauri::command]
pub fn diagnostico_sistema(state: Estado<'_>) -> Res<DiagnosticoSistema> {
    let mut checks = Vec::new();

    let dados = match std::fs::metadata(&state.dados) {
        Ok(meta) if meta.is_dir() => {
            let teste = state
                .dados
                .join(format!(".diagnostico-{}", uuid::Uuid::new_v4()));
            match std::fs::write(&teste, b"ok").and_then(|_| std::fs::remove_file(&teste)) {
                Ok(_) => (true, state.dados.to_string_lossy().to_string()),
                Err(e) => (false, format!("sem permissão de escrita: {e}")),
            }
        }
        _ => (false, "pasta de dados não encontrada".to_string()),
    };
    checks.push(ItemDiagnostico {
        nome: "Pasta de dados".into(),
        ok: dados.0,
        detalhe: dados.1,
    });

    let banco = match state.db().contatos() {
        Ok(lista) => (true, format!("{} contato(s) na agenda", lista.len())),
        Err(e) => (false, format!("falha ao ler o banco: {e}")),
    };
    checks.push(ItemDiagnostico {
        nome: "Banco de dados".into(),
        ok: banco.0,
        detalhe: banco.1,
    });

    let fingerprint = state.identidade.fingerprint();
    let identidade_ok =
        fingerprint.len() == 64 && fingerprint.chars().all(|c| c.is_ascii_hexdigit());
    checks.push(ItemDiagnostico {
        nome: "Identidade".into(),
        ok: identidade_ok,
        detalhe: if identidade_ok {
            fingerprint.clone()
        } else {
            "impressão digital inválida".into()
        },
    });

    let endereco = std::net::SocketAddr::from(([127, 0, 0, 1], state.porta));
    let rede = match std::net::TcpStream::connect_timeout(&endereco, Duration::from_millis(400)) {
        Ok(_) => (true, format!("escutando em 127.0.0.1:{}", state.porta)),
        Err(e) => (false, format!("porta {} indisponível: {e}", state.porta)),
    };
    checks.push(ItemDiagnostico {
        nome: "Rede local".into(),
        ok: rede.0,
        detalhe: rede.1,
    });

    let pasta_logs = log::pasta(&state.dados);
    let logs = match std::fs::create_dir_all(&pasta_logs) {
        Ok(_) => (true, pasta_logs.to_string_lossy().to_string()),
        Err(e) => (
            false,
            format!("não foi possível criar a pasta de logs: {e}"),
        ),
    };
    checks.push(ItemDiagnostico {
        nome: "Logs".into(),
        ok: logs.0,
        detalhe: logs.1,
    });

    let ok = checks.iter().all(|c| c.ok);
    Ok(DiagnosticoSistema {
        ok,
        versao: env!("CARGO_PKG_VERSION").to_string(),
        checks,
    })
}

/// Last `linhas` lines of the rotating log file.
#[tauri::command]
pub fn ler_logs(state: Estado<'_>, linhas: Option<usize>) -> Res<String> {
    let limite = linhas.unwrap_or(200).clamp(1, 2000);
    Ok(log::ler_ultimas(&state.dados, limite))
}

/// Builds a ZIP with the recent logs and non-secret system info.
#[tauri::command]
pub fn exportar_diagnostico(state: Estado<'_>) -> Res<Exportado> {
    let carimbo = Local::now().format("%Y-%m-%d_%H%M%S");
    let temp = std::env::temp_dir().join(format!("pontolan-diag-{}", uuid::Uuid::new_v4()));
    let pasta = temp.join("pontolan-diagnostico");
    std::fs::create_dir_all(&pasta).map_err(erro)?;

    let mut texto = String::new();
    texto.push_str("PontoLAN - diagnostico\n");
    texto.push_str(&format!(
        "Gerado em {}\n",
        Local::now().format("%Y-%m-%d %H:%M:%S")
    ));
    texto.push_str(&format!("Versao: {}\n", env!("CARGO_PKG_VERSION")));
    texto.push_str(&format!(
        "Sistema: {} {}\n",
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
    texto.push_str(&format!("Porta: {}\n", state.porta));
    texto.push_str(&format!(
        "Fingerprint: {}\n",
        state.identidade.fingerprint()
    ));
    texto.push_str(&format!("Pasta de dados: {}\n", state.dados.display()));
    texto.push_str(&format!("Logs: {}\n", log::pasta(&state.dados).display()));
    texto.push_str("\nUltimas linhas do log:\n");
    texto.push_str(&log::ler_ultimas(&state.dados, 200));
    texto.push('\n');
    std::fs::write(pasta.join("diagnostico.txt"), texto).map_err(erro)?;

    for nome in ["pontolan.log", "pontolan.log.1"] {
        let origem = log::pasta(&state.dados).join(nome);
        if origem.is_file() {
            std::fs::copy(&origem, pasta.join(nome)).map_err(erro)?;
        }
    }

    let zip = zipar::pasta_para_zip(&pasta).map_err(erro)?;
    let dir = pasta_exportacao().map_err(erro)?;
    let destino = dir.join(format!("pontolan-diagnostico-{carimbo}.zip"));
    std::fs::copy(&zip, &destino).map_err(erro)?;
    let _ = std::fs::remove_dir_all(&temp);
    if let Some(pai) = zip.parent() {
        let _ = std::fs::remove_dir_all(pai);
    }
    log::info("diagnostico", "pacote de diagnostico exportado");
    Ok(Exportado {
        caminho: destino.to_string_lossy().to_string(),
    })
}

// ----------------------------------------------------------------- calls

/// Records a call in history. `status` accepts `atendida`, `perdida`,
/// `recusada`, and `falhou`; `duracao` is in seconds.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn log_call(
    state: Estado<'_>,
    contato: String,
    video: bool,
    direcao: String,
    status: String,
    inicio: Option<i64>,
    duracao: Option<i64>,
) -> Res<Chamada> {
    let contato = contato.trim().to_string();
    validar_nome(&contato)?;

    let direcao = match direcao.as_str() {
        "enviada" | "recebida" => direcao,
        _ => return Err("direção da chamada inválida".into()),
    };
    let status = match status.as_str() {
        "atendida" | "perdida" | "recusada" | "falhou" => status,
        _ => return Err("situação da chamada inválida".into()),
    };

    let chamada = Chamada {
        id: uuid::Uuid::new_v4().to_string(),
        contato,
        video,
        direcao,
        status,
        inicio: inicio.unwrap_or_else(protocol::agora_ms),
        duracao: duracao.unwrap_or(0).clamp(0, 24 * 60 * 60),
    };

    state.db().registrar_chamada(&chamada).map_err(erro)?;
    state.emitir(
        "chamadas",
        json!({ "perdidas": state.db().chamadas_nao_vistas().unwrap_or(0) }),
    );
    Ok(chamada)
}

#[tauri::command]
pub fn list_calls(
    state: Estado<'_>,
    nome: Option<String>,
    limite: Option<u32>,
) -> Res<Vec<Chamada>> {
    let limite = limite.unwrap_or(200);
    state
        .db()
        .chamadas(nome.as_deref().map(str::trim), limite)
        .map_err(erro)
}

#[tauri::command]
pub fn missed_calls(state: Estado<'_>) -> Res<i64> {
    state.db().chamadas_nao_vistas().map_err(erro)
}

#[tauri::command]
pub fn mark_calls_seen(state: Estado<'_>) -> Res<()> {
    state.db().marcar_chamadas_vistas().map_err(erro)?;
    state.emitir("chamadas", json!({ "perdidas": 0 }));
    Ok(())
}

// ----------------------------------------------------------------- presence

const PRESENCAS: [&str; 4] = ["disponivel", "ocupado", "ausente", "nao_perturbe"];

#[tauri::command]
pub fn set_presence(state: Estado<'_>, estado: String) -> Res<()> {
    let estado = estado.trim().to_lowercase();
    if !PRESENCAS.contains(&estado.as_str()) {
        return Err("status inválido".into());
    }

    state.definir_presenca_manual(&estado).map_err(erro)?;
    Ok(())
}

/// Configures automatic away/busy presence after `minutos` of inactivity
/// (0 disables it; allowed values: 0, 5, 10).
#[tauri::command]
pub fn set_auto_away(state: Estado<'_>, minutos: u32) -> Res<()> {
    if !inatividade::minutos_validos(minutos) {
        return Err("tempo de inatividade inválido (use 0, 5 ou 10 minutos)".into());
    }
    state.definir_auto_away_minutos(minutos).map_err(erro)?;
    Ok(())
}

/// Receives a lightweight activity heartbeat from the frontend (used on
/// platforms without a system-wide idle timer).
#[tauri::command]
pub fn registrar_atividade(state: Estado<'_>) -> Res<()> {
    state.registrar_atividade();
    state.avaliar_inatividade();
    Ok(())
}

// ------------------------------------------------------------- Wake-on-LAN

/// Stores (or deletes, if empty) the MAC used to wake the machine remotely.
#[tauri::command]
pub fn set_contact_mac(state: Estado<'_>, nome: String, mac: Option<String>) -> Res<()> {
    let nome = nome.trim();
    validar_nome(nome)?;

    let mac = mac.unwrap_or_default();
    let mac = mac.trim();
    if !mac.is_empty() {
        // Validates before writing: a malformed MAC would only fail when waking.
        wol::normalizar_mac(mac).map_err(erro)?;
    }

    let salvar = if mac.is_empty() { None } else { Some(mac) };
    state.db().definir_mac(nome, salvar).map_err(erro)?;
    state.emitir("contatos", json!({}));
    Ok(())
}

/// Sends the magic packet to the MAC saved in the contacts list.
#[tauri::command]
pub fn wake_on_lan(state: Estado<'_>, nome: String) -> Res<()> {
    let nome = nome.trim();

    let mac = state.db().mac_de(nome).map_err(erro)?.ok_or_else(|| {
        format!("{nome} não tem MAC cadastrado — abra a agenda e informe o MAC da placa")
    })?;

    let host = state
        .db()
        .contato(nome)
        .map_err(erro)?
        .map(|c| c.host)
        .filter(|h| !h.trim().is_empty());

    wol::acordar(&mac, host.as_deref()).map_err(erro)
}

// ------------------------------------------------------------ folder sending

/// Sends a file or folder. A folder becomes a temporary `.zip` (uncompressed) and
/// follows the same file protocol — the recipient receives a normal `.zip`.
#[tauri::command]
pub async fn send_path(state: Estado<'_>, nome: String, caminho: String) -> Res<Mensagem> {
    let st = state.inner().clone();

    let metadados = tokio::fs::metadata(&caminho)
        .await
        .with_context(|| format!("não encontrei {caminho}"))
        .map_err(erro)?;

    let alvo = if metadados.is_dir() {
        let origem = PathBuf::from(&caminho);
        tauri::async_runtime::spawn_blocking(move || zipar::pasta_para_zip(&origem))
            .await
            .map_err(erro)?
            .map_err(erro)?
    } else {
        PathBuf::from(&caminho)
    };

    net::oferecer_arquivo(&st, &nome, &alvo.to_string_lossy())
        .await
        .map_err(erro)
}

#[tauri::command]
pub async fn show_toast_popup(app: tauri::AppHandle, remetente: String, texto: String) -> Res<()> {
    use tauri::{Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

    let largura = 350.0_f64;
    let altura = 116.0_f64;
    let (pos_x, pos_y, phys_x, phys_y) = if let Ok(Some(mon)) = app.primary_monitor() {
        let scale = mon.scale_factor();
        let w = mon.size().width as f64 / scale;
        let h = mon.size().height as f64 / scale;
        let lx = (w - largura - 16.0).max(0.0);
        let ly = (h - altura - 58.0).max(0.0);
        (lx, ly, (lx * scale) as i32, (ly * scale) as i32)
    } else {
        (1540.0, 900.0, 1540, 900)
    };

    if let Some(existente) = app.get_webview_window("notif_popup") {
        let _ = existente.set_position(PhysicalPosition::new(phys_x, phys_y));
        let _ = existente.emit(
            "popup-msg",
            json!({ "remetente": remetente, "texto": texto }),
        );
        let _ = existente.show();
        return Ok(());
    }

    let de_enc = url_encode_simple(&remetente);
    let msg_enc = url_encode_simple(&texto);
    let url = format!("index.html?popup=1&de={de_enc}&msg={msg_enc}");

    let win = WebviewWindowBuilder::new(&app, "notif_popup", WebviewUrl::App(url.into()))
        .title("PontoLAN — Nova mensagem")
        .inner_size(largura, altura)
        .position(pos_x, pos_y)
        .background_color(tauri::window::Color(255, 255, 255, 255))
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .resizable(false)
        .visible(false)
        .build()
        .map_err(erro)?;

    let _ = win.show();
    Ok(())
}

#[tauri::command]
pub async fn hide_toast_popup(app: tauri::AppHandle) -> Res<()> {
    use tauri::Manager;
    if let Some(popup) = app.get_webview_window("notif_popup") {
        let _ = popup.hide();
    }
    Ok(())
}

#[tauri::command]
pub async fn open_from_popup(app: tauri::AppHandle, remetente: String) -> Res<()> {
    use tauri::{Emitter, Manager};

    if let Some(popup) = app.get_webview_window("notif_popup") {
        let _ = popup.hide();
    }
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        let _ = main.set_focus();
        let _ = main.emit("abrir-conversa", json!({ "nome": remetente }));
    }
    Ok(())
}

fn url_encode_simple(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn recusa_nome_vazio() {
        assert!(validar_nome("").is_err());
        assert!(validar_nome("   ").is_err());
    }

    #[test]
    fn recusa_nome_longo_demais() {
        let nome = "a".repeat(MAX_NOME + 1);
        assert!(validar_nome(&nome).is_err());
    }

    #[test]
    fn aceita_nome_normal() {
        assert!(validar_nome("farmacia").is_ok());
        assert!(validar_nome("manutenção").is_ok());
    }

    #[test]
    fn contato_exige_host_e_porta() {
        assert!(validar_contato("cozinha", "", 47800).is_err());
        assert!(validar_contato("cozinha", "192.168.1.70", 0).is_err());
        assert!(validar_contato("cozinha", "192.168.1.70", 47800).is_ok());
    }

    #[test]
    fn importa_contatos_em_csv_com_cabecalho() {
        let lista = parse_contatos_importados(
            "nome,host,porta,mac\nfarmacia,192.168.1.10,47800,AA:BB:CC:DD:EE:FF\ncozinha,192.168.1.11\n",
        )
        .unwrap();
        assert_eq!(lista.len(), 2);
        assert_eq!(lista[0].nome, "farmacia");
        assert_eq!(lista[0].porta, Some(47800));
        assert_eq!(lista[1].porta, None);
        assert_eq!(lista[0].mac.as_deref(), Some("AA:BB:CC:DD:EE:FF"));
    }

    #[test]
    fn importa_contatos_em_csv_sem_cabecalho_e_recusa_linha_invalida() {
        let lista = parse_contatos_importados("sala,10.0.0.5,47800").unwrap();
        assert_eq!(lista.len(), 1);
        assert!(parse_contatos_importados("linha-sem-virgula").is_err());
        assert!(parse_contatos_importados("sala,10.0.0.5,porta-ruim").is_err());
    }
}
