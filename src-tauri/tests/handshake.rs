//! Handshake real por socket: prova que dois clientes que seguem o protocolo
//! do PontoLAN negociam chaves distintas, trocam `ready` cifrado e conversam
//! sem servidor intermediário.

use std::net::SocketAddr;

use anyhow::{anyhow, Result};
use futures_util::{SinkExt, StreamExt};
use pontolan_lib::{
    crypto::{self, Handshake, Identidade},
    protocol,
};
use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message, WebSocketStream};

type Chaves = ([u8; 32], [u8; 32], String);

fn dir_temporario(rotulo: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "pontolan-handshake-{rotulo}-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).expect("criar dir temporário");
    dir
}

async fn enviar<S>(ws: &mut WebSocketStream<S>, valor: Value) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    ws.send(Message::Text(valor.to_string().into())).await?;
    Ok(())
}

async fn ler<S>(ws: &mut WebSocketStream<S>) -> Result<Value>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    loop {
        match ws.next().await {
            Some(Ok(Message::Text(t))) => return Ok(serde_json::from_str(&t)?),
            Some(Ok(Message::Ping(_))) | Some(Ok(Message::Pong(_))) => continue,
            Some(Ok(Message::Close(_))) | None => return Err(anyhow!("conexão encerrada")),
            Some(Ok(_)) => continue,
            Some(Err(e)) => return Err(e.into()),
        }
    }
}

fn montar_hello(identidade: &Identidade, nome: &str, hs: &Handshake) -> Value {
    let peer_id = identidade.peer_id().to_string();
    let ed_publica = identidade.publica_b64();
    let eph_publica = hs.publica_b64();
    let ts = protocol::agora_ms();
    let nonce = protocol::novo_nonce();
    let canonico = protocol::canonico(
        protocol::VERSAO,
        &peer_id,
        nome,
        &ed_publica,
        &eph_publica,
        ts,
        &nonce,
    );
    json!({
        "type": "hello",
        "v": protocol::VERSAO,
        "peer_id": peer_id,
        "nome": nome,
        "ed_publica": ed_publica,
        "eph_publica": eph_publica,
        "ts": ts,
        "nonce": nonce,
        "sig": identidade.assinar(canonico.as_bytes()),
    })
}

async fn enviar_seguro<S>(ws: &mut WebSocketStream<S>, chave: &[u8; 32], valor: Value) -> Result<()>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (n, c) = crypto::cifrar(chave, valor.to_string().as_bytes())?;
    enviar(ws, json!({"type": "secure", "e": {"n": n, "c": c}})).await
}

async fn abrir_seguro<S>(ws: &mut WebSocketStream<S>, chave: &[u8; 32]) -> Result<Value>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let envelope = ler(ws).await?;
    let e = envelope
        .get("e")
        .ok_or_else(|| anyhow!("frame sem campo e"))?;
    let n = e.get("n").and_then(Value::as_str).unwrap_or_default();
    let c = e.get("c").and_then(Value::as_str).unwrap_or_default();
    let claro = crypto::decifrar(chave, n, c)?;
    Ok(serde_json::from_slice(&claro)?)
}

/// Um lado do handshake. Devolve (chave de envio, chave de recebimento, nome remoto).
async fn handshake<S>(
    ws: &mut WebSocketStream<S>,
    identidade: &Identidade,
    nome: &str,
) -> Result<Chaves>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let hs = Handshake::novo();
    enviar(ws, montar_hello(identidade, nome, &hs)).await?;
    let remoto = protocol::verificar_hello(&ler(ws).await?)?;

    if remoto.peer_id == identidade.peer_id() {
        return Err(anyhow!("conexão com a própria máquina"));
    }

    let eu_menor = identidade.peer_id() < remoto.peer_id.as_str();
    let (envio, receb) = hs.derivar(&remoto.eph_publica, eu_menor)?;

    enviar_seguro(ws, &envio, json!({"type": "ready", "nome": nome})).await?;
    let ready = abrir_seguro(ws, &receb).await?;
    if ready.get("type").and_then(Value::as_str) != Some("ready") {
        return Err(anyhow!("esperava ready, recebi {ready:?}"));
    }

    Ok((envio, receb, remoto.nome))
}

async fn servo(listener: TcpListener, identidade: Identidade) -> Result<Chaves> {
    let (socket, _) = listener.accept().await?;
    let _ = socket.set_nodelay(true);
    let mut ws = accept_async(socket).await?;
    handshake(&mut ws, &identidade, "cozinha").await
}

async fn cliente(endereco: SocketAddr, identidade: Identidade) -> Result<Chaves> {
    let (socket, _) = connect_async(format!("ws://{endereco}")).await?;
    let mut ws = socket;
    handshake(&mut ws, &identidade, "farmacia").await
}

#[tokio::test]
async fn dois_lados_negociam_chaves_corretas() -> Result<()> {
    let dir_a = dir_temporario("farmacia");
    let dir_b = dir_temporario("cozinha");

    let identidade_a = Identidade::carregar_ou_criar(&dir_a)?;
    let identidade_b = Identidade::carregar_ou_criar(&dir_b)?;

    assert_ne!(
        identidade_a.peer_id(),
        identidade_b.peer_id(),
        "identidades distintas precisam de peer_id distintos"
    );

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let endereco = listener.local_addr()?;

    let (servo_res, cliente_res) = tokio::join!(
        servo(listener, identidade_b),
        cliente(endereco, identidade_a)
    );

    let (b_envia, b_recebe, nome_cliente) = servo_res?;
    let (a_envia, a_recebe, nome_servo) = cliente_res?;

    assert_eq!(nome_cliente, "farmacia", "o servidor vê o nome do cliente");
    assert_eq!(nome_servo, "cozinha", "o cliente vê o nome do servidor");

    assert_eq!(a_envia, b_recebe, "envio de A = recebimento de B");
    assert_eq!(b_envia, a_recebe, "envio de B = recebimento de A");
    assert_ne!(a_envia, a_recebe, "cada direção usa uma chave diferente");

    let _ = std::fs::remove_dir_all(dir_a);
    let _ = std::fs::remove_dir_all(dir_b);
    Ok(())
}

#[tokio::test]
async fn chave_errada_nao_decifra() -> Result<()> {
    let (n, c) = crypto::cifrar(&[5u8; 32], b"mensagem")?;
    assert!(
        crypto::decifrar(&[6u8; 32], &n, &c).is_err(),
        "chave diferente tem que falhar"
    );
    Ok(())
}

#[test]
fn hello_com_peer_id_falso_e_recusado() -> Result<()> {
    let dir = dir_temporario("falso");
    let identidade = Identidade::carregar_ou_criar(&dir)?;

    let mut hello = montar_hello(&identidade, "farmacia", &Handshake::novo());
    hello["peer_id"] = json!("0000000000000000");
    let erro = protocol::verificar_hello(&hello).unwrap_err().to_string();
    assert!(erro.contains("peer_id"), "esperava erro de peer_id: {erro}");

    let _ = std::fs::remove_dir_all(dir);
    Ok(())
}

#[test]
fn hello_adulterado_falha_na_assinatura() -> Result<()> {
    let dir = dir_temporario("adulterado");
    let identidade = Identidade::carregar_ou_criar(&dir)?;

    let mut hello = montar_hello(&identidade, "farmacia", &Handshake::novo());
    hello["nome"] = json!("cozinha");
    assert!(
        protocol::verificar_hello(&hello).is_err(),
        "trocar o nome invalida a assinatura"
    );

    let _ = std::fs::remove_dir_all(dir);
    Ok(())
}

#[test]
fn relogio_atrasado_alem_da_tolerancia_e_recusado() -> Result<()> {
    let dir = dir_temporario("relogio");
    let identidade = Identidade::carregar_ou_criar(&dir)?;

    let hs = Handshake::novo();
    let peer_id = identidade.peer_id().to_string();
    let ed_publica = identidade.publica_b64();
    let eph_publica = hs.publica_b64();
    let nonce = protocol::novo_nonce();
    let ts = protocol::agora_ms() - (protocol::TOLERANCIA_MS + 60_000);
    let canonico = protocol::canonico(
        protocol::VERSAO,
        &peer_id,
        "farmacia",
        &ed_publica,
        &eph_publica,
        ts,
        &nonce,
    );
    let hello = json!({
        "type": "hello",
        "v": protocol::VERSAO,
        "peer_id": peer_id,
        "nome": "farmacia",
        "ed_publica": ed_publica,
        "eph_publica": eph_publica,
        "ts": ts,
        "nonce": nonce,
        "sig": identidade.assinar(canonico.as_bytes()),
    });

    let erro = protocol::verificar_hello(&hello).unwrap_err().to_string();
    assert!(erro.contains("relógio"), "esperava erro de relógio: {erro}");

    let _ = std::fs::remove_dir_all(dir);
    Ok(())
}
