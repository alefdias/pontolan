use std::{
    collections::HashMap,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard, RwLock, RwLockWriteGuard,
    },
    time::{Duration, Instant},
};

use anyhow::{anyhow, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use futures_util::{
    stream::{SplitSink, SplitStream},
    SinkExt, StreamExt,
};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite},
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::timeout,
};
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message, WebSocketStream};

use tauri::{AppHandle, Emitter, Manager};

use crate::{
    crypto::{self, Handshake, Identidade},
    inatividade::{self, RastreadorAtividade, Transicao},
    limite::Permissor,
    log, protocol, seguranca,
    store::{Arquivo, Contato, Conversa, Mensagem, Store},
};

pub const PORTA_PADRAO: u16 = 47800;
const CANAL: usize = 64;
const BLOCO: usize = 32 * 1024;
const PASSO_PROGRESSO: u64 = 64 * 1024;
const VALIDADE_DESCOBERTA: Duration = Duration::from_secs(45);

type SinkWs<S> = SplitSink<WebSocketStream<S>, Message>;
type StreamWs<S> = SplitStream<WebSocketStream<S>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direcao {
    Entrada,
    Saida,
}

pub struct Peer {
    pub tx: mpsc::Sender<String>,
    pub direcao: Direcao,
    pub conn_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Descoberto {
    pub nome: String,
    pub host: String,
    pub porta: u16,
}

#[derive(Clone)]
pub struct Envio {
    pub caminho: PathBuf,
    pub nome: String,
    pub tamanho: u64,
}

pub struct Recepcao {
    pub contato: String,
    pub arquivo: std::fs::File,
    pub caminho: PathBuf,
    pub nome: String,
    pub tamanho: u64,
    pub recebido: u64,
    pub hash: Sha256,
    pub ts: i64,
}

pub enum Transferencia {
    Envio(Envio),
    Recepcao(Recepcao),
}

#[derive(Clone)]
pub struct Oferta {
    pub contato: String,
    pub nome: String,
    pub tamanho: u64,
    pub ts: i64,
}

/// Separate sliding windows for each inbound event category.
struct LimitesEntrada {
    mensagens: Permissor,
    controle: Permissor,
    sinal: Permissor,
}

impl LimitesEntrada {
    fn novo() -> Self {
        Self {
            mensagens: Permissor::novo(Duration::from_secs(10), 60),
            controle: Permissor::novo(Duration::from_secs(10), 40),
            sinal: Permissor::novo(Duration::from_secs(10), 150),
        }
    }
}

pub struct AppState {
    pub app: AppHandle,
    pub identidade: Identidade,
    pub nome: RwLock<String>,
    pub porta: u16,
    pub dados: PathBuf,
    db: Mutex<Store>,
    peers: RwLock<HashMap<String, Peer>>,
    transferencias: Mutex<HashMap<String, Transferencia>>,
    ofertas: Mutex<HashMap<String, Oferta>>,
    descobertos: RwLock<Vec<(Descoberto, Instant)>>,
    presencas: RwLock<HashMap<String, String>>,
    /// True while the current "ocupado" status was set by auto-away, so it can
    /// be restored to "disponivel" when activity resumes.
    auto_ocioso: AtomicBool,
    /// Last activity timestamp reported by the frontend (fallback platforms).
    atividade: Mutex<RastreadorAtividade>,
    /// Per-peer sliding-window limits against message/signal flooding.
    limites: Mutex<LimitesEntrada>,
    pub convites_pendentes: Mutex<HashMap<String, tokio::sync::oneshot::Sender<bool>>>,
    pub mdns: Mutex<Option<mdns_sd::ServiceDaemon>>,
}

impl AppState {
    pub fn novo(
        app: AppHandle,
        identidade: Identidade,
        nome: String,
        porta: u16,
        db: Store,
        dados: PathBuf,
    ) -> Self {
        // Restore the automatic-busy marker so a restart while idle keeps the
        // automatic state and a restart after activity restores availability.
        let auto_ocioso = db.obter_config("presenca_auto").ok().flatten().as_deref() == Some("1")
            && db.obter_config("presenca").ok().flatten().as_deref() == Some("ocupado");
        Self {
            app,
            identidade,
            nome: RwLock::new(nome),
            porta,
            dados,
            db: Mutex::new(db),
            peers: RwLock::new(HashMap::new()),
            transferencias: Mutex::new(HashMap::new()),
            ofertas: Mutex::new(HashMap::new()),
            descobertos: RwLock::new(Vec::new()),
            presencas: RwLock::new(HashMap::new()),
            auto_ocioso: AtomicBool::new(auto_ocioso),
            atividade: Mutex::new(RastreadorAtividade::novo()),
            limites: Mutex::new(LimitesEntrada::novo()),
            convites_pendentes: Mutex::new(HashMap::new()),
            mdns: Mutex::new(None),
        }
    }

    pub fn eh_invisivel(&self) -> bool {
        self.db()
            .obter_config("privacidade_invisivel")
            .ok()
            .flatten()
            .map(|v| v == "1" || v == "true")
            .unwrap_or(false)
    }

    pub fn definir_invisivel(&self, v: bool) -> Result<()> {
        self.db()
            .definir_config("privacidade_invisivel", if v { "1" } else { "0" })
    }

    fn ler_ocultos(&self) -> Vec<String> {
        self.db()
            .obter_config("contatos_ocultos")
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
            .unwrap_or_default()
    }

    pub fn eh_contato_oculto(&self, nome: &str) -> bool {
        let alvo = nome.trim().to_lowercase();
        self.ler_ocultos().iter().any(|n| n.to_lowercase() == alvo)
    }

    pub fn ocultar_contato(&self, nome: &str) {
        let limpo = nome.trim();
        if limpo.is_empty() {
            return;
        }
        let mut lista = self.ler_ocultos();
        if !lista.iter().any(|n| n.eq_ignore_ascii_case(limpo)) {
            lista.push(limpo.to_string());
            if let Ok(json) = serde_json::to_string(&lista) {
                let _ = self.db().definir_config("contatos_ocultos", &json);
            }
        }
    }

    pub fn desocultar_contato(&self, nome: &str) {
        let limpo = nome.trim();
        if limpo.is_empty() {
            return;
        }
        let mut lista = self.ler_ocultos();
        let antes = lista.len();
        lista.retain(|n| !n.eq_ignore_ascii_case(limpo));
        if lista.len() != antes {
            if let Ok(json) = serde_json::to_string(&lista) {
                let _ = self.db().definir_config("contatos_ocultos", &json);
            }
        }
    }

    pub fn db(&self) -> MutexGuard<'_, Store> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn peers(&self) -> RwLockWriteGuard<'_, HashMap<String, Peer>> {
        self.peers.write().unwrap_or_else(|e| e.into_inner())
    }

    fn transfers(&self) -> MutexGuard<'_, HashMap<String, Transferencia>> {
        self.transferencias
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    fn ofertas(&self) -> MutexGuard<'_, HashMap<String, Oferta>> {
        self.ofertas.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn nome_local(&self) -> String {
        self.nome.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn definir_nome(&self, nome: &str) {
        *self.nome.write().unwrap_or_else(|e| e.into_inner()) = nome.to_string();
    }

    pub fn emitir(&self, evento: &str, payload: Value) {
        let _ = self.app.emit(evento, payload);
    }

    /// Brings the PontoLAN main window to the foreground on the Desktop
    /// (even if minimized or tucked in the system tray).
    pub fn trazer_para_frente(&self) {
        if let Some(janela) = self.app.get_webview_window("main") {
            let _ = janela.unminimize();
            let _ = janela.show();
            let _ = janela.set_always_on_top(true);
            let _ = janela.set_focus();
            let j = janela.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(500)).await;
                let _ = j.set_always_on_top(false);
            });
        }
    }

    /// Brings the main window to the front and keeps it on top of any window
    /// while a voice/video call is playing.
    pub fn trazer_para_frente_chamada(&self) {
        if let Some(janela) = self.app.get_webview_window("main") {
            let _ = janela.unminimize();
            let _ = janela.show();
            let _ = janela.set_always_on_top(true);
            let _ = janela.set_focus();
            let _ = janela.request_user_attention(Some(tauri::UserAttentionType::Critical));
        }
    }

    pub fn esta_online(&self, nome: &str) -> bool {
        self.peers().contains_key(nome)
    }

    pub fn online(&self) -> Vec<String> {
        self.peers().keys().cloned().collect()
    }

    pub fn contatos(&self) -> Result<Vec<Contato>> {
        let mut lista = self.db().contatos()?;
        let online = self.online();
        for c in &mut lista {
            c.online = online.iter().any(|n| n == &c.nome);
            c.presenca = self.presenca_de(&c.nome);
        }
        Ok(lista)
    }

    pub fn conversas(&self) -> Result<Vec<Conversa>> {
        let mut lista = self.db().conversas()?;
        let online = self.online();
        for c in &mut lista {
            c.online = online.iter().any(|n| n == &c.nome);
            c.presenca = self.presenca_de(&c.nome);
        }
        Ok(lista)
    }

    /// Presence announced by the peer (disponivel | ocupado | ausente | nao_perturbe).
    pub fn presenca_de(&self, nome: &str) -> Option<String> {
        self.presencas
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(nome)
            .cloned()
    }

    pub fn definir_presenca(&self, nome: &str, estado: Option<&str>) {
        let mut mapa = self.presencas.write().unwrap_or_else(|e| e.into_inner());
        match estado {
            Some(e) if !e.is_empty() => {
                mapa.insert(nome.to_string(), e.to_string());
            }
            _ => {
                mapa.remove(nome);
            }
        }
    }

    /// My presence, stored in local settings.
    pub fn presenca_local(&self) -> String {
        self.db()
            .obter_config("presenca")
            .ok()
            .flatten()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "disponivel".to_string())
    }

    pub fn anunciar_presenca(&self, estado: &str) {
        for nome in self.online() {
            self.enviar_json(&nome, &json!({ "type": "presence", "estado": estado }));
        }
    }

    /// Minutes of inactivity before automatic "ocupado" (0 disables it).
    pub fn auto_away_minutos(&self) -> u32 {
        self.db()
            .obter_config("ausencia_auto_min")
            .ok()
            .flatten()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .filter(|m| inatividade::minutos_validos(*m))
            .unwrap_or(inatividade::PADRAO_MINUTOS)
    }

    pub fn definir_auto_away_minutos(&self, minutos: u32) -> Result<()> {
        self.db()
            .definir_config("ausencia_auto_min", &minutos.to_string())?;
        log::info(
            "presenca",
            &format!("auto-away configurado para {minutos} min"),
        );
        // Apply right away: disabling restores auto-busy, enabling while
        // already idle marks busy without waiting for the next tick.
        self.avaliar_inatividade();
        Ok(())
    }

    pub fn auto_ocioso(&self) -> bool {
        self.auto_ocioso.load(Ordering::Relaxed)
    }

    /// Updates the fallback activity clock (frontend heartbeat).
    pub fn registrar_atividade(&self) {
        let mut rastreador = self.atividade.lock().unwrap_or_else(|e| e.into_inner());
        rastreador.registrar();
    }

    fn segundos_ociosos(&self) -> u64 {
        inatividade::ocioso_segundos().unwrap_or_else(|| {
            let rastreador = self.atividade.lock().unwrap_or_else(|e| e.into_inner());
            rastreador.segundos()
        })
    }

    /// Manual status chosen by the user; cancels any automatic busy state.
    pub fn definir_presenca_manual(&self, estado: &str) -> Result<()> {
        self.auto_ocioso.store(false, Ordering::Relaxed);
        self.db().definir_config("presenca", estado)?;
        self.db().definir_config("presenca_auto", "0")?;
        self.anunciar_presenca(estado);
        self.emitir(
            "presenca",
            json!({ "nome": self.nome_local(), "online": true, "estado": estado, "auto": false }),
        );
        log::info("presenca", &format!("status manual: {estado}"));
        Ok(())
    }

    fn aplicar_presenca_auto(&self, estado: &str) {
        let _ = self.db().definir_config("presenca", estado);
        let _ = self
            .db()
            .definir_config("presenca_auto", if estado == "ocupado" { "1" } else { "0" });
        self.anunciar_presenca(estado);
        self.emitir(
            "presenca",
            json!({ "nome": self.nome_local(), "online": true, "estado": estado, "auto": true }),
        );
    }

    /// Applies the per-peer sliding-window limits to inbound control events.
    /// File chunks and remote-control input are intentionally not limited.
    fn permitir_entrada(&self, contato: &str, tipo: &str) -> bool {
        let mut limites = self.limites.lock().unwrap_or_else(|e| e.into_inner());
        let agora = Instant::now();
        let permitido = match tipo {
            "msg" => limites.mensagens.permitir(contato, agora),
            "typing" | "presence" => limites.controle.permitir(contato, agora),
            "call-signal" | "remote-signal" | "file-offer" => {
                limites.sinal.permitir(contato, agora)
            }
            _ => true,
        };
        if !permitido {
            log::aviso(
                "limite",
                &format!("evento {tipo} de {contato} excedeu o limite"),
            );
        }
        permitido
    }

    /// Evaluates inactivity once and applies an automatic presence change.
    pub fn avaliar_inatividade(&self) -> Option<String> {
        let minutos = self.auto_away_minutos();
        let limiar_segs = minutos as u64 * 60;
        let ocioso = self.segundos_ociosos();
        let atual = self.presenca_local();
        let auto = self.auto_ocioso.load(Ordering::Relaxed);

        match inatividade::decidir(ocioso, limiar_segs, &atual, auto) {
            Transicao::Ocupado => {
                self.auto_ocioso.store(true, Ordering::Relaxed);
                self.aplicar_presenca_auto("ocupado");
                log::info(
                    "presenca",
                    &format!(
                        "auto-away: ocupado após {ocioso}s sem atividade (limiar {limiar_segs}s)"
                    ),
                );
                Some("ocupado".to_string())
            }
            Transicao::Disponivel => {
                self.auto_ocioso.store(false, Ordering::Relaxed);
                self.aplicar_presenca_auto("disponivel");
                log::info(
                    "presenca",
                    "auto-away: disponivel restaurado após atividade",
                );
                Some("disponivel".to_string())
            }
            Transicao::Nenhuma => None,
        }
    }

    pub fn anunciar_nome(&self, novo: &str) {
        for nome in self.online() {
            self.enviar_json(&nome, &json!({ "type": "rename", "novo": novo }));
        }
    }

    pub fn renomear_peer(&self, antigo: &str, novo: &str) -> bool {
        if antigo == novo || novo.trim().is_empty() {
            return false;
        }
        {
            let mut peers = self.peers();
            if let Some(p) = peers.remove(antigo) {
                peers.insert(novo.to_string(), p);
            }
        }
        {
            let mut pres = self.presencas.write().unwrap_or_else(|e| e.into_inner());
            if let Some(st) = pres.remove(antigo) {
                pres.insert(novo.to_string(), st);
            }
        }
        true
    }

    /// Queues JSON for the peer. Returns `false` when the machine is offline.
    pub fn enviar_json(&self, nome: &str, valor: &Value) -> bool {
        let destino = {
            let peers = self.peers();
            peers.get(nome).map(|p| p.tx.clone())
        };

        let Some(tx) = destino else {
            return false;
        };

        let texto = valor.to_string();
        match tx.try_send(texto) {
            Ok(()) => true,
            Err(mpsc::error::TrySendError::Full(texto)) => {
                tauri::async_runtime::spawn(async move {
                    let _ = tx.send(texto).await;
                });
                true
            }
            Err(mpsc::error::TrySendError::Closed(_)) => false,
        }
    }

    /// Same as `enviar_json`, but waits for space on the channel (used for file chunks).
    pub async fn enviar_json_async(&self, nome: &str, valor: &Value) -> Result<()> {
        let destino = {
            let peers = self.peers();
            peers.get(nome).map(|p| p.tx.clone())
        };

        let tx = destino.ok_or_else(|| anyhow!("{nome} está offline"))?;
        tx.send(valor.to_string())
            .await
            .map_err(|_| anyhow!("conexão com {nome} foi encerrada"))
    }

    fn registrar(
        &self,
        nome: &str,
        direcao: Direcao,
        peer_id_remoto: &str,
        conn_id: &str,
        tx: mpsc::Sender<String>,
    ) -> bool {
        let eu_menor = self.identidade.peer_id() < peer_id_remoto;

        let mut peers = self.peers();

        if let Some(antigo) = peers.get(nome) {
            let antigo_devo_manter = eu_menor == (antigo.direcao == Direcao::Saida);
            if antigo_devo_manter {
                return false;
            }
        }

        peers.insert(
            nome.to_string(),
            Peer {
                tx,
                direcao,
                conn_id: conn_id.to_string(),
            },
        );
        true
    }

    fn remover_peer(&self, nome: &str, conn_id: &str) {
        let mut peers = self.peers();
        if let Some(atual) = peers.get(nome) {
            if atual.conn_id == conn_id {
                peers.remove(nome);
                drop(peers);
                // Presence is announced on every connection; otherwise it would stay "busy" forever.
                self.definir_presenca(nome, None);
            }
        }
    }

    fn descobertos(&self) -> Vec<Descoberto> {
        let agora = Instant::now();
        self.descobertos
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .filter(|(_, visto)| agora.duration_since(*visto) < VALIDADE_DESCOBERTA)
            .map(|(d, _)| d.clone())
            .collect()
    }

    pub fn atualizar_descoberto(&self, novo: Descoberto) {
        {
            let mut lista = self.descobertos.write().unwrap_or_else(|e| e.into_inner());
            lista.retain(|(d, _)| !(d.nome == novo.nome && d.host == novo.host));
            lista.push((novo, Instant::now()));
            lista.retain(|(_, visto)| visto.elapsed() < VALIDADE_DESCOBERTA);
        }
        self.emitir("descobertos", json!({ "peers": self.descobertos() }));
    }

    pub fn limpar_descobertos(&self) {
        let antes = self.descobertos().len();
        {
            let mut lista = self.descobertos.write().unwrap_or_else(|e| e.into_inner());
            lista.retain(|(_, visto)| visto.elapsed() < VALIDADE_DESCOBERTA);
        }
        if self.descobertos().len() != antes {
            self.emitir("descobertos", json!({ "peers": self.descobertos() }));
        }
    }

    pub fn lista_descobertos(&self) -> Vec<Descoberto> {
        self.descobertos()
    }
}

pub fn ips_locais() -> Vec<String> {
    if let Ok(lista) = local_ip_address::list_afinet_netifas() {
        let mut ips: Vec<String> = lista
            .into_iter()
            .filter(|(_, ip)| ip.is_ipv4() && !ip.is_loopback())
            .map(|(_, ip)| ip.to_string())
            .collect();
        ips.sort();
        ips.dedup();
        if !ips.is_empty() {
            return ips;
        }
    }
    local_ip_address::local_ip()
        .map(|ip| vec![ip.to_string()])
        .unwrap_or_default()
}

pub fn pasta_downloads() -> Result<PathBuf> {
    let base = dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join("Downloads")))
        .ok_or_else(|| anyhow!("não encontrei a pasta de downloads"))?;
    Ok(base)
}

/// App-internal folder for audio: `%APPDATA%\pontolan\sistema`
/// (Windows) or `~/.config/pontolan/sistema` (Linux).
pub fn pasta_audios(dados: &Path) -> PathBuf {
    dados.join("sistema")
}

/// Recognizes names generated by `save_voice_note`
/// (`audio-AAAAMMDD-HHMMSS.ext`, case-insensitive).
pub fn eh_nota_de_voz(nome: &str) -> bool {
    let Some((base, ext)) = nome.rsplit_once('.') else {
        return false;
    };
    if !matches!(
        ext.to_ascii_lowercase().as_str(),
        "wav" | "webm" | "ogg" | "mp3" | "m4a"
    ) {
        return false;
    }
    if !base.is_ascii() || base.len() != 21 {
        return false;
    }
    let bytes = base.as_bytes();
    if !bytes[..6].eq_ignore_ascii_case(b"audio-") || bytes[14] != b'-' {
        return false;
    }
    bytes[6..14].iter().all(u8::is_ascii_digit) && bytes[15..21].iter().all(u8::is_ascii_digit)
}

pub fn sanitizar_nome(nome: &str) -> String {
    let mut saida = String::with_capacity(nome.len());
    for c in nome.chars() {
        if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' || c == '.' {
            saida.push(c);
        } else {
            saida.push('_');
        }
    }
    let limpo = saida.trim().trim_start_matches('.').trim().to_string();
    if limpo.is_empty() {
        "arquivo".to_string()
    } else if limpo.chars().count() > 120 {
        limpo.chars().take(120).collect()
    } else {
        limpo
    }
}

fn caminho_unico(dir: &Path, nome: &str) -> PathBuf {
    let candidato = dir.join(nome);
    if !candidato.exists() {
        return candidato;
    }

    let caminho = Path::new(nome);
    let tronco = caminho
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "arquivo".to_string());
    let extensao = caminho
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();

    for n in 1..5000 {
        let tentativa = dir.join(format!("{tronco} ({n}){extensao}"));
        if !tentativa.exists() {
            return tentativa;
        }
    }
    dir.join(format!("{tronco}-{}{extensao}", uuid::Uuid::new_v4()))
}

pub async fn abrir_listener(preferida: u16) -> Result<(TcpListener, u16)> {
    for deslocamento in 0..20u16 {
        let porta = preferida.saturating_add(deslocamento);
        if porta == 0 {
            continue;
        }
        if let Ok(listener) = TcpListener::bind(("0.0.0.0", porta)).await {
            return Ok((listener, porta));
        }
    }
    Err(anyhow!(
        "nenhuma porta livre a partir de {preferida} — libere a porta no firewall"
    ))
}

pub async fn aceitar_conexoes(state: Arc<AppState>, listener: TcpListener) {
    loop {
        match listener.accept().await {
            Ok((stream, endereco)) => {
                let st = state.clone();
                tauri::async_runtime::spawn(async move {
                    atender(st, stream, endereco).await;
                });
            }
            Err(_) => tokio::time::sleep(Duration::from_millis(400)).await,
        }
    }
}

async fn atender(state: Arc<AppState>, stream: TcpStream, endereco: SocketAddr) {
    let ws = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(_) => return,
    };

    let (sink, mut rx_ws) = ws.split();
    let primeira_linha = match ler_json(&mut rx_ws).await {
        Ok(v) => v,
        Err(_) => return,
    };

    let modo = primeira_linha
        .get("modo")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    if modo == "convite" {
        let _ = atender_convite(state, sink, rx_ws, primeira_linha, endereco).await;
        return;
    }

    match negociar_partes(
        state.clone(),
        sink,
        rx_ws,
        Direcao::Entrada,
        Some(endereco),
        Some(primeira_linha),
    )
    .await
    {
        Ok(Some(sessao)) => manter(state, sessao).await,
        Ok(None) => {}
        Err(_) => {}
    }
}

async fn atender_convite<S>(
    state: Arc<AppState>,
    mut sink: SinkWs<S>,
    mut stream: StreamWs<S>,
    hello_inicial: Value,
    endereco: SocketAddr,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let remoto = protocol::verificar_hello(&hello_inicial)?;
    let self_id = state.identidade.peer_id().to_string();
    if remoto.peer_id == self_id {
        return Ok(());
    }

    let nome_local = state.nome_local();
    let hs = Handshake::novo();
    let ts = protocol::agora_ms();
    let nonce = protocol::novo_nonce();
    let ed_publica = state.identidade.publica_b64();
    let eph_publica = hs.publica_b64();
    let canonico = protocol::canonico(
        protocol::VERSAO,
        &self_id,
        &nome_local,
        &ed_publica,
        &eph_publica,
        ts,
        &nonce,
    );
    let assinatura = state.identidade.assinar(canonico.as_bytes());
    let hello = json!({
        "type": "hello",
        "v": protocol::VERSAO,
        "peer_id": self_id,
        "nome": nome_local,
        "ed_publica": ed_publica,
        "eph_publica": eph_publica,
        "ts": ts,
        "nonce": nonce,
        "sig": assinatura,
    });
    enviar_texto(&mut sink, hello.to_string()).await?;

    let (chave_envio, chave_receb) = hs.derivar(
        &remoto.eph_publica,
        self_id.as_str() < remoto.peer_id.as_str(),
    )?;

    enviar_seguro(
        &mut sink,
        &chave_envio,
        &json!({ "type": "ready", "nome": nome_local }),
    )
    .await?;
    let primeiro = abrir_frame(&chave_receb, &ler_json(&mut stream).await?)?;
    if primeiro.get("type").and_then(Value::as_str) != Some("ready") {
        return Err(anyhow!("handshake de convite inesperado"));
    }

    let req_msg = abrir_frame(&chave_receb, &ler_json(&mut stream).await?)?;
    if req_msg.get("type").and_then(Value::as_str) != Some("pair-request") {
        return Ok(());
    }
    let porta_remota = req_msg
        .get("porta")
        .and_then(Value::as_u64)
        .map(|p| p as u16)
        .unwrap_or(PORTA_PADRAO);

    let (tx_resp, rx_resp) = tokio::sync::oneshot::channel::<bool>();
    let req_id = uuid::Uuid::new_v4().to_string();
    state
        .convites_pendentes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(req_id.clone(), tx_resp);

    enviar_seguro(&mut sink, &chave_envio, &json!({ "type": "pair-pending" })).await?;

    state.trazer_para_frente();
    state.emitir(
        "pedido-conexao",
        json!({
            "id": req_id,
            "nome": remoto.nome,
            "host": endereco.ip().to_string(),
            "porta": porta_remota,
            "fingerprint": remoto.fingerprint,
        }),
    );

    let aceitou = tokio::select! {
        r = timeout(Duration::from_secs(180), rx_resp) => {
            matches!(r, Ok(Ok(true)))
        }
        _ = async {
            while let Some(Ok(_)) = stream.next().await {}
        } => false
    };

    state
        .convites_pendentes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&req_id);

    if aceitou {
        let host_ip = endereco.ip().to_string();
        let _ = state
            .db()
            .salvar_contato(&remoto.nome, &host_ip, porta_remota);
        if !remoto.fingerprint.is_empty() {
            let _ = state
                .db()
                .definir_fingerprint(&remoto.nome, &remoto.fingerprint);
        }
        state.emitir("contatos", json!({}));
        let _ = enviar_seguro(
            &mut sink,
            &chave_envio,
            &json!({
                "type": "pair-accept",
                "nome": nome_local,
                "porta": state.porta,
                "fingerprint": state.identidade.fingerprint(),
            }),
        )
        .await;
    } else {
        let _ = enviar_seguro(&mut sink, &chave_envio, &json!({ "type": "pair-reject" })).await;
    }

    Ok(())
}

/// Connects to a machine by IP (even in Stealth Mode) by sending an approval
/// request. The destination machine only appears after accepting the invitation.
pub async fn solicitar_por_ip(state: Arc<AppState>, host: String, porta: u16) -> Result<Value> {
    let url = format!("ws://{}:{}/", host, porta);
    let (ws, _) = timeout(Duration::from_secs(5), connect_async(url.as_str()))
        .await
        .map_err(|_| anyhow!("tempo esgotado ao tentar alcançar {host}:{porta}"))?
        .with_context(|| format!("não foi possível alcançar {host}:{porta}"))?;

    let (mut sink, mut stream) = ws.split();
    let self_id = state.identidade.peer_id().to_string();
    let nome_local = state.nome_local();
    let hs = Handshake::novo();
    let ts = protocol::agora_ms();
    let nonce = protocol::novo_nonce();
    let ed_publica = state.identidade.publica_b64();
    let eph_publica = hs.publica_b64();
    let canonico = protocol::canonico(
        protocol::VERSAO,
        &self_id,
        &nome_local,
        &ed_publica,
        &eph_publica,
        ts,
        &nonce,
    );
    let assinatura = state.identidade.assinar(canonico.as_bytes());
    let hello = json!({
        "type": "hello",
        "v": protocol::VERSAO,
        "peer_id": self_id,
        "nome": nome_local,
        "ed_publica": ed_publica,
        "eph_publica": eph_publica,
        "ts": ts,
        "nonce": nonce,
        "sig": assinatura,
        "modo": "convite",
    });

    enviar_texto(&mut sink, hello.to_string()).await?;
    let remoto = protocol::verificar_hello(&ler_json(&mut stream).await?)?;
    if remoto.peer_id == self_id {
        return Err(anyhow!("esse IP pertence a este mesmo computador"));
    }

    let (chave_envio, chave_receb) = hs.derivar(
        &remoto.eph_publica,
        self_id.as_str() < remoto.peer_id.as_str(),
    )?;

    enviar_seguro(
        &mut sink,
        &chave_envio,
        &json!({ "type": "ready", "nome": nome_local }),
    )
    .await?;
    let primeiro = abrir_frame(&chave_receb, &ler_json(&mut stream).await?)?;
    if primeiro.get("type").and_then(Value::as_str) != Some("ready") {
        return Err(anyhow!("handshake inesperado"));
    }

    enviar_seguro(
        &mut sink,
        &chave_envio,
        &json!({ "type": "pair-request", "porta": state.porta }),
    )
    .await?;

    let resp = abrir_frame(&chave_receb, &ler_json(&mut stream).await?)?;
    let tipo = resp.get("type").and_then(Value::as_str).unwrap_or("");
    if tipo == "pair-pending" {
        let st_bg = state.clone();
        let host_bg = host.clone();
        let porta_bg = porta;
        tauri::async_runtime::spawn(async move {
            let _sink_keep = sink;
            if let Ok(Ok(frame)) = timeout(Duration::from_secs(185), ler_json(&mut stream)).await {
                if let Ok(msg) = abrir_frame(&chave_receb, &frame) {
                    match msg.get("type").and_then(Value::as_str).unwrap_or("") {
                        "pair-accept" => {
                            let nome_r = msg
                                .get("nome")
                                .and_then(Value::as_str)
                                .unwrap_or(&remoto.nome)
                                .to_string();
                            let porta_r = msg
                                .get("porta")
                                .and_then(Value::as_u64)
                                .map(|p| p as u16)
                                .unwrap_or(porta_bg);
                            let fp_r = msg
                                .get("fingerprint")
                                .and_then(Value::as_str)
                                .unwrap_or(&remoto.fingerprint)
                                .to_string();
                            let _ = st_bg.db().salvar_contato(&nome_r, &host_bg, porta_r);
                            if !fp_r.is_empty() {
                                let _ = st_bg.db().definir_fingerprint(&nome_r, &fp_r);
                            }
                            st_bg.emitir("contatos", json!({}));
                            st_bg.emitir(
                                "convite-aceito",
                                json!({ "nome": nome_r, "host": host_bg }),
                            );
                            let _ = discar(st_bg, nome_r).await;
                        }
                        _ => {
                            st_bg.emitir("convite-recusado", json!({ "host": host_bg }));
                        }
                    }
                }
            }
        });
        return Ok(json!({ "status": "pendente", "host": host }));
    }

    Err(anyhow!("resposta inesperada da máquina destino"))
}

/// Connects, performs the handshake, and returns the remote machine name. The conversation
/// continues in the background; this `await` does not last until disconnect.
pub async fn discar(state: Arc<AppState>, nome: String) -> Result<String> {
    if state.esta_online(&nome) {
        return Ok(nome);
    }

    let contato = state
        .db()
        .contato(&nome)?
        .ok_or_else(|| anyhow!("{nome} não está na agenda"))?;

    let url = format!("ws://{}:{}/", contato.host, contato.porta);
    let (ws, _) = timeout(Duration::from_secs(4), connect_async(url.as_str()))
        .await
        .map_err(|_| anyhow!("tempo esgotado ao conectar em {nome}"))?
        .with_context(|| {
            format!(
                "não consegui conectar em {}:{}",
                contato.host, contato.porta
            )
        })?;

    let Some(sessao) = negociar_com_hello(state.clone(), ws, Direcao::Saida, None, None).await?
    else {
        return Ok(nome);
    };

    let nome_remoto = sessao.nome_remoto.clone();
    tauri::async_runtime::spawn(async move {
        manter(state, sessao).await;
    });

    Ok(nome_remoto)
}

struct Sessao<S> {
    sink: SinkWs<S>,
    stream: StreamWs<S>,
    chave_envio: [u8; 32],
    chave_receb: [u8; 32],
    nome_remoto: String,
    conn_id: String,
    rx: mpsc::Receiver<String>,
}

async fn negociar_com_hello<S>(
    state: Arc<AppState>,
    ws: WebSocketStream<S>,
    direcao: Direcao,
    origem: Option<SocketAddr>,
    hello_ja_lido: Option<Value>,
) -> Result<Option<Sessao<S>>>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (sink, stream) = ws.split();
    negociar_partes(state, sink, stream, direcao, origem, hello_ja_lido).await
}

async fn negociar_partes<S>(
    state: Arc<AppState>,
    mut sink: SinkWs<S>,
    mut stream: StreamWs<S>,
    direcao: Direcao,
    origem: Option<SocketAddr>,
    hello_ja_lido: Option<Value>,
) -> Result<Option<Sessao<S>>>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let self_id = state.identidade.peer_id().to_string();
    let nome_local = state.nome_local();
    let hs = Handshake::novo();

    let ts = protocol::agora_ms();
    let nonce = protocol::novo_nonce();
    let ed_publica = state.identidade.publica_b64();
    let eph_publica = hs.publica_b64();
    let canonico = protocol::canonico(
        protocol::VERSAO,
        &self_id,
        &nome_local,
        &ed_publica,
        &eph_publica,
        ts,
        &nonce,
    );
    let assinatura = state.identidade.assinar(canonico.as_bytes());

    let hello = json!({
        "type": "hello",
        "v": protocol::VERSAO,
        "peer_id": self_id,
        "nome": nome_local,
        "ed_publica": ed_publica,
        "eph_publica": eph_publica,
        "ts": ts,
        "nonce": nonce,
        "sig": assinatura,
    });

    enviar_texto(&mut sink, hello.to_string()).await?;

    let bruto_remoto = match hello_ja_lido {
        Some(v) => v,
        None => ler_json(&mut stream).await?,
    };
    let remoto = protocol::verificar_hello(&bruto_remoto)?;

    if remoto.peer_id == self_id {
        let _ = enviar_texto(&mut sink, json!({"type": "bye"}).to_string()).await;
        return Err(anyhow!("conexão com a própria máquina"));
    }

    // If this computer is in Stealth Mode and the incoming peer is not authorized in the contact list,
    // requires an explicit request by IP (does not accept automatic discovery/connection from strangers).
    if matches!(direcao, Direcao::Entrada) && state.eh_invisivel() {
        let por_nome = state.db().contato(&remoto.nome)?.is_some();
        let por_fp = if !por_nome && !remoto.fingerprint.is_empty() {
            state
                .db()
                .contato_por_fingerprint(&remoto.fingerprint)?
                .is_some()
        } else {
            false
        };
        if !por_nome && !por_fp {
            let _ = enviar_texto(&mut sink, json!({"type": "bye"}).to_string()).await;
            return Ok(None);
        }
    }

    let (chave_envio, chave_receb) = hs.derivar(
        &remoto.eph_publica,
        self_id.as_str() < remoto.peer_id.as_str(),
    )?;

    enviar_seguro(
        &mut sink,
        &chave_envio,
        &json!({"type": "ready", "nome": nome_local}),
    )
    .await?;

    let primeiro = abrir_frame(&chave_receb, &ler_json(&mut stream).await?)?;
    if primeiro.get("type").and_then(Value::as_str) != Some("ready") {
        return Err(anyhow!("handshake inesperado"));
    }

    let nome_remoto = remoto.nome.clone();
    let conn_id = uuid::Uuid::new_v4().to_string();
    let (tx, rx) = mpsc::channel::<String>(CANAL);

    if !state.registrar(&nome_remoto, direcao, &remoto.peer_id, &conn_id, tx) {
        let _ = enviar_texto(&mut sink, json!({"type": "bye"}).to_string()).await;
        return Ok(None);
    }

    preparar_contato(&state, &nome_remoto, &remoto.fingerprint, origem)?;
    state.emitir("presenca", json!({ "nome": nome_remoto, "online": true }));
    state.emitir("contatos", json!({}));
    state.enviar_json(
        &nome_remoto,
        &json!({ "type": "presence", "estado": state.presenca_local() }),
    );

    // Delivers what was pending while the machine was offline.
    flush_fila(state.clone(), nome_remoto.clone());

    Ok(Some(Sessao {
        sink,
        stream,
        chave_envio,
        chave_receb,
        nome_remoto,
        conn_id,
        rx,
    }))
}

async fn manter<S>(state: Arc<AppState>, sessao: Sessao<S>)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let Sessao {
        sink,
        stream,
        chave_envio,
        chave_receb,
        mut nome_remoto,
        conn_id,
        rx,
    } = sessao;

    let _ = loop_conexao(
        state.clone(),
        &mut nome_remoto,
        sink,
        stream,
        chave_envio,
        chave_receb,
        rx,
    )
    .await;

    state.remover_peer(&nome_remoto, &conn_id);
    state.emitir("presenca", json!({ "nome": nome_remoto, "online": false }));
    state.emitir("contatos", json!({}));
}

fn preparar_contato(
    state: &Arc<AppState>,
    nome_remoto: &str,
    fingerprint: &str,
    origem: Option<SocketAddr>,
) -> Result<()> {
    let mut existente = state.db().contato(nome_remoto)?;
    if existente.is_none() && !fingerprint.is_empty() {
        let antigo = state.db().contato_por_fingerprint(fingerprint)?;
        if let Some(antigo) = antigo {
            if antigo.nome != nome_remoto
                && state
                    .db()
                    .renomear_contato(&antigo.nome, nome_remoto)
                    .unwrap_or(false)
            {
                state.emitir(
                    "contato-renomeado",
                    json!({ "antigo": antigo.nome, "novo": nome_remoto }),
                );
                existente = state.db().contato(nome_remoto)?;
            }
        }
    }
    if existente.is_none() {
        if let Some(endereco) = origem {
            state
                .db()
                .salvar_contato(nome_remoto, &endereco.ip().to_string(), PORTA_PADRAO)?;
        }
    }

    if fingerprint.is_empty() {
        return Ok(());
    }

    let anterior = state.db().definir_fingerprint(nome_remoto, fingerprint)?;
    if let Some(anterior) = anterior {
        if anterior != fingerprint {
            state.emitir(
                "alerta",
                json!({
                    "mensagem": format!(
                        "o fingerprint de {nome_remoto} mudou — confirme com a pessoa \
                         antes de continuar a conversa"
                    )
                }),
            );
        }
    }

    Ok(())
}

async fn loop_conexao<S>(
    state: Arc<AppState>,
    nome_remoto: &mut String,
    mut sink: SinkWs<S>,
    mut stream: StreamWs<S>,
    chave_envio: [u8; 32],
    chave_receb: [u8; 32],
    mut rx: mpsc::Receiver<String>,
) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    loop {
        tokio::select! {
            entrada = stream.next() => {
                match entrada {
                    Some(Ok(Message::Text(texto))) => {
                        let texto = texto.to_string();
                        let valor: Value = match serde_json::from_str(&texto) {
                            Ok(v) => v,
                            Err(_) => continue,
                        };

                        match valor.get("type").and_then(Value::as_str).unwrap_or("") {
                            "secure" => {
                                let interno = match abrir_frame(&chave_receb, &valor) {
                                    Ok(v) => v,
                                    Err(_) => continue,
                                };
                                if interno.get("type").and_then(Value::as_str) == Some("rename") {
                                    if let Some(novo) = interno.get("novo").and_then(Value::as_str) {
                                        let novo = novo.trim();
                                        if !novo.is_empty() && novo != nome_remoto.as_str() {
                                            let antigo = nome_remoto.clone();
                                            if state.db().renomear_contato(&antigo, novo).unwrap_or(false) {
                                                state.renomear_peer(&antigo, novo);
                                                *nome_remoto = novo.to_string();
                                                state.emitir(
                                                    "contato-renomeado",
                                                    json!({ "antigo": antigo, "novo": novo }),
                                                );
                                                state.emitir("contatos", json!({}));
                                            }
                                        }
                                    }
                                    continue;
                                }
                                let respostas = tratar_interno(&state, nome_remoto.as_str(), &interno).await;
                                for resposta in respostas {
                                    enviar_seguro(&mut sink, &chave_envio, &resposta).await?;
                                }
                            }
                            "ping" => {
                                enviar_texto(&mut sink, json!({"type": "pong"}).to_string()).await?;
                            }
                            "pong" => {}
                            "bye" => break,
                            _ => {}
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
            saida = rx.recv() => {
                match saida {
                    Some(texto) => {
                        match serde_json::from_str::<Value>(&texto) {
                            Ok(valor) => enviar_seguro(&mut sink, &chave_envio, &valor).await?,
                            Err(_) => continue,
                        }
                    }
                    None => break,
                }
            }
        }
    }

    let _ = enviar_texto(&mut sink, json!({"type": "bye"}).to_string()).await;
    Ok(())
}

async fn tratar_interno(state: &Arc<AppState>, contato: &str, interno: &Value) -> Vec<Value> {
    let tipo = interno.get("type").and_then(Value::as_str).unwrap_or("");
    if !state.permitir_entrada(contato, tipo) {
        return Vec::new();
    }

    match tipo {
        "ready" => Vec::new(),

        "msg" => {
            let id = interno
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if id.is_empty() {
                return Vec::new();
            }
            let texto = interno
                .get("texto")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let ts = interno
                .get("ts")
                .and_then(Value::as_i64)
                .unwrap_or_else(protocol::agora_ms);

            let mensagem = Mensagem {
                id: id.clone(),
                contato: contato.to_string(),
                direcao: "recebida".to_string(),
                tipo: "texto".to_string(),
                texto,
                ts,
                status: "entregue".to_string(),
                arquivo: None,
            };

            if state.db().inserir_mensagem(&mensagem).is_ok() {
                state.emitir("mensagem", json!({ "nome": contato, "mensagem": mensagem }));
            }

            vec![json!({ "type": "ack", "id": id })]
        }

        "ack" => {
            let id = interno.get("id").and_then(Value::as_str).unwrap_or("");
            if !id.is_empty() && state.db().atualizar_status(id, "entregue").is_ok() {
                state.emitir(
                    "status",
                    json!({ "nome": contato, "id": id, "status": "entregue" }),
                );
            }
            Vec::new()
        }

        "typing" => {
            let on = interno.get("on").and_then(Value::as_bool).unwrap_or(false);
            state.emitir("digitando", json!({ "nome": contato, "on": on }));
            Vec::new()
        }

        "presence" => {
            let estado = interno
                .get("estado")
                .and_then(Value::as_str)
                .unwrap_or("disponivel")
                .to_string();
            state.definir_presenca(contato, Some(&estado));
            state.emitir(
                "presenca",
                json!({ "nome": contato, "online": true, "estado": estado }),
            );
            state.emitir("contatos", json!({}));
            Vec::new()
        }

        "call-signal" => {
            if let Some(sinal) = interno.get("sinal") {
                let tipo = sinal.get("tipo").and_then(Value::as_str);
                if matches!(tipo, Some("offer" | "group-invite")) {
                    state.trazer_para_frente_chamada();
                }
                state.emitir("chamada-sinal", json!({ "nome": contato, "sinal": sinal }));
            }
            Vec::new()
        }

        "remote-signal" => {
            if let Some(sinal) = interno.get("sinal") {
                if sinal.get("tipo").and_then(Value::as_str) == Some("request") {
                    state.trazer_para_frente();
                }
                state.emitir("remoto-sinal", json!({ "nome": contato, "sinal": sinal }));
            }
            Vec::new()
        }

        "remote-input" => {
            if let Some(ev) = interno.get("evento").cloned() {
                std::thread::spawn(move || {
                    aplicar_entrada_remota(&ev);
                });
            }
            Vec::new()
        }

        "file-offer" => {
            let id = interno
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let nome = interno
                .get("nome")
                .and_then(Value::as_str)
                .unwrap_or("arquivo")
                .to_string();
            let tamanho = interno.get("tamanho").and_then(Value::as_u64).unwrap_or(0);
            let ts = interno.get("ts").and_then(Value::as_i64).unwrap_or(0);

            if id.is_empty() {
                return Vec::new();
            }

            if seguranca::eh_extensao_dupla_suspeita(&nome) {
                let motivo =
                    format!("🛡️ Arquivo bloqueado por segurança: extensão dupla suspeita ({nome})");
                state.emitir(
                    "arquivo-erro",
                    json!({ "id": id, "contato": contato, "mensagem": motivo }),
                );
                state.emitir("alerta", json!({ "mensagem": motivo }));
                return vec![json!({
                    "type": "file-reject",
                    "id": id,
                    "motivo": "arquivo bloqueado por segurança (extensão dupla suspeita)"
                })];
            }

            state.ofertas().insert(
                id.clone(),
                Oferta {
                    contato: contato.to_string(),
                    nome: nome.clone(),
                    tamanho,
                    ts,
                },
            );

            state.emitir(
                "arquivo-oferta",
                json!({
                    "id": id,
                    "contato": contato,
                    "nome": nome,
                    "tamanho": tamanho,
                    "ts": ts,
                }),
            );
            Vec::new()
        }

        "file-accept" => {
            let id = interno.get("id").and_then(Value::as_str).unwrap_or("");
            iniciar_envio(state.clone(), contato.to_string(), id.to_string());
            Vec::new()
        }

        "file-reject" => {
            let id = interno.get("id").and_then(Value::as_str).unwrap_or("");
            let motivo = interno
                .get("motivo")
                .and_then(Value::as_str)
                .unwrap_or("recusado pelo destinatário");

            if let Some(_envio) = state.transfers().remove(id) {
                let _ = state.db().atualizar_status(id, "recusado");
                state.emitir(
                    "arquivo-erro",
                    json!({ "id": id, "contato": contato, "mensagem": motivo }),
                );
            }
            Vec::new()
        }

        "file-chunk" => {
            let id = interno.get("id").and_then(Value::as_str).unwrap_or("");
            let dados = interno.get("dados").and_then(Value::as_str).unwrap_or("");
            receber_bloco(state, contato, id, dados);
            Vec::new()
        }

        "file-end" => {
            let id = interno.get("id").and_then(Value::as_str).unwrap_or("");
            let sha = interno.get("sha256").and_then(Value::as_str).unwrap_or("");
            concluir_recepcao(state, contato, id, sha);
            Vec::new()
        }

        "file-cancel" => {
            let id = interno.get("id").and_then(Value::as_str).unwrap_or("");
            cancelar_local(state, id, "cancelado pelo remetente");
            Vec::new()
        }

        _ => Vec::new(),
    }
}

fn iniciar_envio(state: Arc<AppState>, contato: String, id: String) {
    let envio = {
        let transferencias = state.transfers();
        match transferencias.get(&id) {
            Some(Transferencia::Envio(e)) => Some(e.clone()),
            _ => None,
        }
    };

    let Some(envio) = envio else {
        state.enviar_json(&contato, &json!({ "type": "file-cancel", "id": id }));
        return;
    };

    tauri::async_runtime::spawn(async move {
        if let Err(erro) = enviar_arquivo(state.clone(), contato.clone(), id.clone(), envio).await {
            state.emitir(
                "arquivo-erro",
                json!({ "id": id, "contato": contato, "mensagem": erro.to_string() }),
            );
        }
    });
}

async fn enviar_arquivo(
    state: Arc<AppState>,
    contato: String,
    id: String,
    envio: Envio,
) -> Result<()> {
    let mut arquivo = tokio::fs::File::open(&envio.caminho)
        .await
        .with_context(|| format!("abrindo {}", envio.caminho.display()))?;

    let mut hash = Sha256::new();
    let mut enviado: u64 = 0;
    let mut sequencia: u64 = 0;
    let mut ultimo_aviso: u64 = 0;
    let mut buffer = vec![0u8; BLOCO];

    loop {
        let lidos = arquivo.read(&mut buffer).await?;
        if lidos == 0 {
            break;
        }

        hash.update(&buffer[..lidos]);
        enviado += lidos as u64;
        sequencia += 1;

        let dados = B64.encode(&buffer[..lidos]);
        state
            .enviar_json_async(
                &contato,
                &json!({ "type": "file-chunk", "id": id, "seq": sequencia, "dados": dados }),
            )
            .await?;

        if enviado == envio.tamanho || enviado - ultimo_aviso >= PASSO_PROGRESSO {
            ultimo_aviso = enviado;
            state.emitir(
                "arquivo-progresso",
                json!({
                    "id": id,
                    "contato": contato,
                    "direcao": "enviada",
                    "enviado": enviado,
                    "total": envio.tamanho,
                }),
            );
        }
    }

    let sha = hash_hex(&hash.finalize());
    state
        .enviar_json_async(
            &contato,
            &json!({ "type": "file-end", "id": id, "sha256": sha }),
        )
        .await?;

    let _ = state.transfers().remove(&id);

    let arquivo_meta = Arquivo {
        nome: envio.nome.clone(),
        tamanho: envio.tamanho,
        caminho: Some(envio.caminho.to_string_lossy().to_string()),
        sha256: Some(sha),
        status: "enviado".to_string(),
    };
    let _ = state.db().atualizar_arquivo(&id, &arquivo_meta, "enviado");

    state.emitir(
        "status",
        json!({ "nome": contato, "id": id, "status": "enviado" }),
    );
    state.emitir(
        "arquivo-progresso",
        json!({
            "id": id,
            "contato": contato,
            "direcao": "enviada",
            "enviado": envio.tamanho,
            "total": envio.tamanho,
        }),
    );

    Ok(())
}

fn receber_bloco(state: &Arc<AppState>, contato: &str, id: &str, dados_b64: &str) {
    use std::io::Write;

    let bytes = match B64.decode(dados_b64.as_bytes()) {
        Ok(b) => b,
        Err(_) => return,
    };

    let mut transferencias = state.transfers();
    let Some(Transferencia::Recepcao(recepcao)) = transferencias.get_mut(id) else {
        return;
    };

    if recepcao.arquivo.write_all(&bytes).is_err() {
        return;
    }

    recepcao.hash.update(&bytes);
    recepcao.recebido += bytes.len() as u64;

    let recebido = recepcao.recebido;
    let total = recepcao.tamanho;

    if recebido == total || recebido % PASSO_PROGRESSO < bytes.len() as u64 {
        state.emitir(
            "arquivo-progresso",
            json!({
                "id": id,
                "contato": contato,
                "direcao": "recebida",
                "enviado": recebido,
                "total": total,
            }),
        );
    }
}

fn concluir_recepcao(state: &Arc<AppState>, contato: &str, id: &str, sha_esperado: &str) {
    let recepcao = {
        let mut transferencias = state.transfers();
        match transferencias.remove(id) {
            Some(Transferencia::Recepcao(r)) => Some(r),
            outro => {
                if let Some(o) = outro {
                    transferencias.insert(id.to_string(), o);
                }
                None
            }
        }
    };

    let Some(mut recepcao) = recepcao else {
        return;
    };

    let _ = std::io::Write::flush(&mut recepcao.arquivo);
    drop(recepcao.arquivo);

    let sha = hash_hex(&recepcao.hash.finalize());
    if !sha_esperado.is_empty() && sha != sha_esperado {
        let _ = std::fs::remove_file(&recepcao.caminho);
        state.emitir(
            "arquivo-erro",
            json!({
                "id": id,
                "contato": contato,
                "mensagem": "hash do arquivo não confere — transferência descartada",
            }),
        );
        return;
    }

    // Layer 3: Mark of the Web (MOTW) to trigger Office/SmartScreen Protected Mode
    seguranca::aplicar_marca_web(&recepcao.caminho);

    // Layer 1: Silent scan via Windows Defender in the background before releasing
    let state_bg = state.clone();
    let contato_bg = contato.to_string();
    let id_bg = id.to_string();
    let caminho_bg = recepcao.caminho.clone();
    let nome_bg = recepcao.nome.clone();
    let tamanho_bg = recepcao.tamanho;
    // Preserves the sender's original timestamp so earlier text keeps
    // coming before the audio; older senders (without `ts`) use local time.
    let ts_mensagem = if recepcao.ts > 0 {
        recepcao.ts
    } else {
        protocol::agora_ms()
    };

    tauri::async_runtime::spawn(async move {
        let caminho_scan = caminho_bg.clone();
        let scan = tokio::task::spawn_blocking(move || seguranca::escanear_defender(&caminho_scan))
            .await
            .unwrap_or(Ok(()));

        if let Err(motivo) = scan {
            let _ = std::fs::remove_file(&caminho_bg);
            state_bg.emitir(
                "arquivo-erro",
                json!({
                    "id": id_bg,
                    "contato": contato_bg,
                    "mensagem": motivo,
                }),
            );
            state_bg.emitir(
                "alerta",
                json!({
                    "mensagem": format!("{motivo} ({nome_bg})"),
                }),
            );
            return;
        }

        let meta = Arquivo {
            nome: nome_bg.clone(),
            tamanho: tamanho_bg,
            caminho: Some(caminho_bg.to_string_lossy().to_string()),
            sha256: Some(sha),
            status: "recebido".to_string(),
        };

        let mensagem = Mensagem {
            id: id_bg.clone(),
            contato: contato_bg.clone(),
            direcao: "recebida".to_string(),
            tipo: "arquivo".to_string(),
            texto: String::new(),
            ts: ts_mensagem,
            status: "entregue".to_string(),
            arquivo: Some(meta),
        };

        let _ = state_bg.db().inserir_mensagem(&mensagem);

        state_bg.emitir(
            "arquivo-concluido",
            json!({
                "id": id_bg,
                "contato": contato_bg,
                "nome": nome_bg,
                "caminho": caminho_bg.to_string_lossy(),
                "tamanho": tamanho_bg,
            }),
        );
        state_bg.emitir(
            "mensagem",
            json!({ "nome": contato_bg, "mensagem": mensagem }),
        );
    });
}

fn cancelar_local(state: &Arc<AppState>, id: &str, motivo: &str) {
    let removida = state.transfers().remove(id);
    if let Some(Transferencia::Recepcao(r)) = removida {
        drop(r.arquivo);
        let _ = std::fs::remove_file(&r.caminho);
        state.emitir(
            "arquivo-erro",
            json!({ "id": id, "contato": r.contato, "mensagem": motivo }),
        );
    } else if removida.is_some() {
        let _ = state.db().atualizar_status(id, "cancelado");
    }
    let _ = state.ofertas().remove(id);
}

pub async fn oferecer_arquivo(
    state: &Arc<AppState>,
    contato: &str,
    caminho: &str,
) -> Result<Mensagem> {
    let caminho_arquivo = PathBuf::from(caminho);
    let metadados = tokio::fs::metadata(&caminho_arquivo)
        .await
        .with_context(|| format!("não encontrei {caminho}"))?;

    if !metadados.is_file() {
        return Err(anyhow!("{caminho} não é um arquivo"));
    }

    let nome = caminho_arquivo
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "arquivo".to_string());

    let id = uuid::Uuid::new_v4().to_string();
    let ts = protocol::agora_ms();

    let mensagem = Mensagem {
        id: id.clone(),
        contato: contato.to_string(),
        direcao: "enviada".to_string(),
        tipo: "arquivo".to_string(),
        texto: String::new(),
        ts,
        status: "pendente".to_string(),
        arquivo: Some(Arquivo {
            nome: nome.clone(),
            tamanho: metadados.len(),
            caminho: Some(caminho_arquivo.to_string_lossy().to_string()),
            sha256: None,
            status: "pendente".to_string(),
        }),
    };

    state.db().inserir_mensagem(&mensagem)?;
    state.emitir("mensagem", json!({ "nome": contato, "mensagem": mensagem }));
    state.transfers().insert(
        id.clone(),
        Transferencia::Envio(Envio {
            caminho: caminho_arquivo,
            nome: nome.clone(),
            tamanho: metadados.len(),
        }),
    );

    // If the recipient is offline, the offer stays pending in the database and is
    // resent by `flush_fila` as soon as they connect.
    if state.esta_online(contato) {
        state.enviar_json(
            contato,
            &json!({
                "type": "file-offer",
                "id": id,
                "nome": nome,
                "tamanho": metadados.len(),
                "ts": ts,
            }),
        );
    }

    Ok(mensagem)
}

pub async fn aceitar_arquivo(state: &Arc<AppState>, contato: &str, id: &str) -> Result<()> {
    let oferta = state
        .ofertas()
        .remove(id)
        .ok_or_else(|| anyhow!("oferta não encontrada ou expirada"))?;

    // Voice messages stay in the app's internal folder (`.../sistema`), never in
    // Downloads; regular files still go to Downloads\<contact>.
    let dir = if eh_nota_de_voz(&oferta.nome) {
        pasta_audios(&state.dados)
    } else {
        pasta_downloads()?.join(sanitizar_nome(&oferta.contato))
    };
    tokio::fs::create_dir_all(&dir).await?;

    let destino = caminho_unico(&dir, &sanitizar_nome(&oferta.nome));
    let arquivo = std::fs::File::create(&destino)
        .with_context(|| format!("criando {}", destino.display()))?;

    state.transfers().insert(
        id.to_string(),
        Transferencia::Recepcao(Recepcao {
            contato: contato.to_string(),
            arquivo,
            caminho: destino,
            nome: oferta.nome,
            tamanho: oferta.tamanho,
            recebido: 0,
            hash: Sha256::new(),
            ts: oferta.ts,
        }),
    );

    state
        .enviar_json_async(contato, &json!({ "type": "file-accept", "id": id }))
        .await?;
    Ok(())
}

pub async fn recusar_arquivo(state: &Arc<AppState>, contato: &str, id: &str) -> Result<()> {
    let _ = state.ofertas().remove(id);
    state
        .enviar_json_async(
            contato,
            &json!({ "type": "file-reject", "id": id, "motivo": "recusado pelo destinatário" }),
        )
        .await?;
    Ok(())
}

pub async fn cancelar_arquivo(state: &Arc<AppState>, contato: &str, id: &str) -> Result<()> {
    let removida = state.transfers().remove(id);
    if let Some(Transferencia::Recepcao(r)) = removida {
        drop(r.arquivo);
        let _ = std::fs::remove_file(&r.caminho);
    }
    let _ = state.ofertas().remove(id);
    let _ = state.db().atualizar_status(id, "cancelado");
    let _ = state
        .enviar_json_async(contato, &json!({ "type": "file-cancel", "id": id }))
        .await;
    Ok(())
}

async fn enviar_texto<S>(sink: &mut SinkWs<S>, texto: String) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    sink.send(Message::Text(texto.into())).await?;
    Ok(())
}

async fn ler_texto<S>(stream: &mut StreamWs<S>) -> Result<String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    loop {
        match stream.next().await {
            Some(Ok(Message::Text(texto))) => return Ok(texto.to_string()),
            Some(Ok(Message::Ping(_))) | Some(Ok(Message::Pong(_))) => continue,
            Some(Ok(Message::Close(_))) | None => return Err(anyhow!("conexão encerrada")),
            Some(Err(erro)) => return Err(erro.into()),
            _ => continue,
        }
    }
}

async fn ler_json<S>(stream: &mut StreamWs<S>) -> Result<Value>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let texto = ler_texto(stream).await?;
    let valor = serde_json::from_str(&texto).context("mensagem não é JSON válido")?;
    Ok(valor)
}

async fn enviar_seguro<S>(sink: &mut SinkWs<S>, chave: &[u8; 32], valor: &Value) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (nonce, dados) = crypto::cifrar(chave, valor.to_string().as_bytes())?;
    let envelope = json!({
        "type": "secure",
        "e": { "n": nonce, "c": dados },
    });
    enviar_texto(sink, envelope.to_string()).await
}

fn abrir_frame(chave: &[u8; 32], valor: &Value) -> Result<Value> {
    if valor.get("type").and_then(Value::as_str) != Some("secure") {
        return Err(anyhow!("esperava frame seguro"));
    }

    let envelope = valor
        .get("e")
        .ok_or_else(|| anyhow!("frame seguro sem envelope"))?;

    let nonce = envelope
        .get("n")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("frame sem nonce"))?;
    let dados = envelope
        .get("c")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("frame sem conteúdo"))?;

    let claro = crypto::decifrar(chave, nonce, dados)?;
    let valor = serde_json::from_slice(&claro).context("conteúdo decifrado inválido")?;
    Ok(valor)
}

fn hash_hex(hash: &[u8]) -> String {
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn flush_fila(state: Arc<AppState>, contato: String) {
    tauri::async_runtime::spawn(async move {
        let fila = {
            let db = state.db();
            db.pendentes(&contato).unwrap_or_default()
        };

        for mensagem in fila {
            if mensagem.tipo == "arquivo" {
                let Some(meta) = mensagem.arquivo.as_ref() else {
                    continue;
                };
                let Some(caminho) = meta.caminho.clone() else {
                    continue;
                };

                // After restarting the app, the in-memory transfer is gone;
                // rebuilds from the file saved on disk.
                let tem_envio = matches!(
                    state.transfers().get(&mensagem.id),
                    Some(Transferencia::Envio(_))
                );
                if !tem_envio {
                    if !Path::new(&caminho).is_file() {
                        continue;
                    }
                    state.transfers().insert(
                        mensagem.id.clone(),
                        Transferencia::Envio(Envio {
                            caminho: PathBuf::from(caminho),
                            nome: meta.nome.clone(),
                            tamanho: meta.tamanho,
                        }),
                    );
                }

                let envio = state
                    .enviar_json_async(
                        &contato,
                        &json!({
                            "type": "file-offer",
                            "id": mensagem.id,
                            "nome": meta.nome,
                            "tamanho": meta.tamanho,
                            "ts": mensagem.ts,
                        }),
                    )
                    .await;

                if envio.is_err() {
                    break;
                }
                // The status only becomes "sent" when the transfer finishes.
                continue;
            }

            let envio = state
                .enviar_json_async(
                    &contato,
                    &json!({
                        "type": "msg",
                        "id": mensagem.id,
                        "ts": mensagem.ts,
                        "texto": mensagem.texto,
                    }),
                )
                .await;

            if envio.is_err() {
                break;
            }

            let _ = state.db().atualizar_status(&mensagem.id, "enviado");
            state.emitir(
                "status",
                json!({ "nome": contato, "id": mensagem.id, "status": "enviado" }),
            );
        }
    });
}

/// Moves old audio files (saved in Downloads or the temporary folder) to
/// `.../pontolan/sistema` and updates the paths stored in the database.
pub fn migrar_audios_para_sistema(state: &Arc<AppState>) {
    let dir = pasta_audios(&state.dados);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }

    let lista = match state.db().mensagens_com_arquivo() {
        Ok(lista) => lista,
        Err(_) => return,
    };
    if lista.is_empty() {
        return;
    }

    for (id, mut arquivo) in lista {
        if !eh_nota_de_voz(&arquivo.nome) {
            continue;
        }
        let Some(caminho) = arquivo.caminho.clone() else {
            continue;
        };
        let origem = PathBuf::from(&caminho);
        if origem.parent() == Some(dir.as_path()) || !origem.is_file() {
            continue;
        }

        let destino = caminho_unico(&dir, &sanitizar_nome(&arquivo.nome));
        let movido = if std::fs::rename(&origem, &destino).is_ok() {
            true
        } else if std::fs::copy(&origem, &destino).is_ok() {
            let _ = std::fs::remove_file(&origem);
            true
        } else {
            false
        };
        if !movido {
            let _ = std::fs::remove_file(&destino);
            continue;
        }

        arquivo.caminho = Some(destino.to_string_lossy().to_string());
        let _ = state.db().atualizar_caminho_arquivo(&id, &arquivo);
    }
}

#[cfg(windows)]
fn aplicar_entrada_remota(ev: &Value) {
    use enigo::{Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};

    let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
        return;
    };
    let tipo = ev.get("tipo").and_then(Value::as_str).unwrap_or("");
    match tipo {
        "move" => {
            let nx = ev
                .get("x")
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            let ny = ev
                .get("y")
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                .clamp(0.0, 1.0);
            if let Ok((w, h)) = enigo.main_display() {
                let _ = enigo.move_mouse(
                    (nx * w as f64) as i32,
                    (ny * h as f64) as i32,
                    Coordinate::Abs,
                );
            }
        }
        "down" | "up" => {
            let btn = match ev.get("botao").and_then(Value::as_u64).unwrap_or(0) {
                2 => Button::Right,
                1 => Button::Middle,
                _ => Button::Left,
            };
            let dir = if tipo == "down" {
                Direction::Press
            } else {
                Direction::Release
            };
            let _ = enigo.button(btn, dir);
        }
        "wheel" => {
            let dy = ev.get("dy").and_then(Value::as_i64).unwrap_or(0) as i32;
            let _ = enigo.scroll(dy, Axis::Vertical);
        }
        "key" => {
            let k = ev.get("tecla").and_then(Value::as_str).unwrap_or("");
            match k {
                "Enter" => {
                    let _ = enigo.key(Key::Return, Direction::Click);
                }
                "Backspace" => {
                    let _ = enigo.key(Key::Backspace, Direction::Click);
                }
                "Tab" => {
                    let _ = enigo.key(Key::Tab, Direction::Click);
                }
                "Escape" => {
                    let _ = enigo.key(Key::Escape, Direction::Click);
                }
                _ if k.chars().count() == 1 => {
                    let _ = enigo.text(k);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

#[cfg(not(windows))]
fn aplicar_entrada_remota(_ev: &Value) {}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sanitiza_nome_perigoso() {
        let travessia = sanitizar_nome("../../etc/passwd");
        assert_eq!(travessia, "_.._etc_passwd");
        assert!(!travessia.contains('/') && !travessia.contains('\\'));
        assert!(!travessia.starts_with('.'));

        assert_eq!(sanitizar_nome("nota fiscal.pdf"), "nota fiscal.pdf");
        assert_eq!(sanitizar_nome(""), "arquivo");
        assert_eq!(sanitizar_nome("..."), "arquivo");
    }

    #[test]
    fn caminho_unico_nao_sobrescreve() {
        let dir = std::env::temp_dir().join(format!("pontolan-arquivo-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), b"x").unwrap();

        let novo = caminho_unico(&dir, "a.txt");
        assert_eq!(novo.file_name().unwrap().to_string_lossy(), "a (1).txt");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn hash_hex_tem_64_caracteres() {
        let mut h = Sha256::new();
        h.update(b"pontolan");
        assert_eq!(hash_hex(&h.finalize()).len(), 64);
    }

    #[test]
    fn reconhece_nota_de_voz_pelo_nome() {
        assert!(eh_nota_de_voz("audio-20261230-123456.wav"));
        assert!(eh_nota_de_voz("AUDIO-20261230-123456.WEBM"));
        assert!(eh_nota_de_voz("audio-20261230-123456.m4a"));
        assert!(!eh_nota_de_voz("audio-20261230-123456.txt"));
        assert!(!eh_nota_de_voz("audio-2026123-123456.wav"));
        assert!(!eh_nota_de_voz("foto-audio-20261230-123456.wav"));
        assert!(!eh_nota_de_voz("audio-20261230-123456.wav.exe"));
    }
}
