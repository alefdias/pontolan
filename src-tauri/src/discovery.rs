//! Automatic discovery on the local network via mDNS.
//!
//! The IP-based contact list remains the main path. This module is just a
//! convenience: when it works, computers show up on their own in the
//! "on the network" list. When the network blocks multicast, nothing breaks — the user just
//! enters the IP manually.

use std::{sync::Arc, time::Duration};

use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};

use crate::net::{self, ips_locais, AppState, Descoberto};
use serde_json::json;

/// Announced service type. Must end with `._tcp.local.`.
pub const SERVICO: &str = "_pontolan._tcp.local.";

/// UDP port used for direct discovery via LAN broadcast (reliable fallback for mDNS).
const PORTA_BEACON_UDP: u16 = 47801;

/// How often stale discoveries are purged.
const INTERVALO_LIMPEZA: Duration = Duration::from_secs(15);

/// mDNS host name. Accepts only plain ASCII to avoid breaking the protocol.
fn host_local() -> String {
    let bruto = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "pontolan".to_string());

    let limpo: String = bruto
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();

    let limpo = limpo.trim_matches('-');
    if limpo.is_empty() {
        "pontolan".to_string()
    } else {
        limpo.chars().take(40).collect()
    }
}

/// Builds the announcement. The instance name is the `peer_id` (stable), and the friendly
/// name goes in the TXT record — so renaming the machine does not create an orphaned service.
fn montar_info(state: &AppState) -> Option<ServiceInfo> {
    if state.eh_invisivel() {
        return None;
    }
    let ips = ips_locais();
    if ips.is_empty() {
        return None;
    }

    let instancia = state.identidade.peer_id().to_string();
    let nome = state.nome_local();

    let propriedades: Vec<(&str, String)> = vec![
        ("peer", instancia.clone()),
        ("nome", nome),
        ("v", "1".to_string()),
    ];

    ServiceInfo::new(
        SERVICO,
        &instancia,
        &format!("{}.local.", host_local()),
        ips.as_slice(),
        state.porta,
        propriedades.as_slice(),
    )
    .ok()
}

/// Registers a discovered computer in the network list and, when this PC is not
/// in Stealth Mode, automatically adds/updates it in conversations and connects.
fn processar_descoberto(state: &Arc<AppState>, descoberto: Descoberto) {
    let nome_d = descoberto.nome.trim().to_string();
    let host_d = descoberto.host.clone();
    let porta_d = descoberto.porta;
    state.atualizar_descoberto(descoberto);

    if !state.eh_invisivel()
        && !nome_d.is_empty()
        && !nome_d.eq_ignore_ascii_case(&state.nome_local())
        && !state.eh_contato_oculto(&nome_d)
    {
        let mudou = match state.db().contato(&nome_d) {
            Ok(Some(c)) => c.host != host_d || c.porta != porta_d,
            Ok(None) => true,
            Err(_) => false,
        };
        if mudou {
            if state.db().salvar_contato(&nome_d, &host_d, porta_d).is_ok() {
                state.emitir("contatos", json!({}));
            }
        }
        if !state.esta_online(&nome_d) {
            let st = state.clone();
            let alvo = nome_d.clone();
            tauri::async_runtime::spawn(async move {
                let _ = net::discar(st, alvo).await;
            });
        }
    }
}

fn destinos_broadcast() -> Vec<std::net::SocketAddr> {
    let mut alvos = vec![std::net::SocketAddr::from(([255, 255, 255, 255], PORTA_BEACON_UDP))];
    for ip_str in ips_locais() {
        if let Ok(std::net::IpAddr::V4(v4)) = ip_str.parse::<std::net::IpAddr>() {
            let o = v4.octets();
            let sub = std::net::SocketAddr::from(([o[0], o[1], o[2], 255], PORTA_BEACON_UDP));
            if !alvos.contains(&sub) {
                alvos.push(sub);
            }
        }
    }
    alvos
}

fn montar_beacon_json(state: &AppState) -> Vec<u8> {
    json!({
        "tipo": "pontolan-beacon",
        "peer": state.identidade.peer_id(),
        "nome": state.nome_local(),
        "porta": state.porta,
    })
    .to_string()
    .into_bytes()
}

fn iniciar_beacon_udp(state: Arc<AppState>) {
    tauri::async_runtime::spawn(async move {
        let Ok(sock) = tokio::net::UdpSocket::bind(("0.0.0.0", PORTA_BEACON_UDP)).await else {
            return;
        };
        let _ = sock.set_broadcast(true);
        let sock = Arc::new(sock);

        // Periodic announcement task (only when visible) and initial probe
        let sock_tx = sock.clone();
        let st_tx = state.clone();
        tauri::async_runtime::spawn(async move {
            let probe = json!({ "tipo": "pontolan-probe", "peer": st_tx.identidade.peer_id() })
                .to_string()
                .into_bytes();
            for alvo in destinos_broadcast() {
                let _ = sock_tx.send_to(&probe, alvo).await;
            }
            loop {
                if !st_tx.eh_invisivel() {
                    let pkt = montar_beacon_json(&st_tx);
                    for alvo in destinos_broadcast() {
                        let _ = sock_tx.send_to(&pkt, alvo).await;
                    }
                }
                tokio::time::sleep(Duration::from_secs(8)).await;
            }
        });

        let mut buf = [0u8; 2048];
        loop {
            let Ok((n, origem)) = sock.recv_from(&mut buf).await else {
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            };
            let Ok(v) = serde_json::from_slice::<serde_json::Value>(&buf[..n]) else {
                continue;
            };
            let tipo = v.get("tipo").and_then(|x| x.as_str()).unwrap_or("");
            let peer = v.get("peer").and_then(|x| x.as_str()).unwrap_or("");
            if peer == state.identidade.peer_id() {
                continue;
            }
            if tipo == "pontolan-probe" {
                if !state.eh_invisivel() {
                    let pkt = montar_beacon_json(&state);
                    let _ = sock.send_to(&pkt, origem).await;
                }
                continue;
            }
            if tipo == "pontolan-beacon" {
                let nome = v
                    .get("nome")
                    .and_then(|x| x.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);
                let porta = v
                    .get("porta")
                    .and_then(|x| x.as_u64())
                    .map(|p| p as u16)
                    .unwrap_or(net::PORTA_PADRAO);
                if let Some(nome) = nome {
                    processar_descoberto(
                        &state,
                        Descoberto {
                            nome,
                            host: origem.ip().to_string(),
                            porta,
                        },
                    );
                }
            }
        }
    });
}

/// Triggers an immediate probe on the local network to refresh the list now.
pub fn procurar_agora(state: &Arc<AppState>) {
    reanunciar(state);
    let st = state.clone();
    tauri::async_runtime::spawn(async move {
        if let Ok(sock) = tokio::net::UdpSocket::bind(("0.0.0.0", 0)).await {
            let _ = sock.set_broadcast(true);
            let probe = json!({ "tipo": "pontolan-probe", "peer": st.identidade.peer_id() })
                .to_string()
                .into_bytes();
            for alvo in destinos_broadcast() {
                let _ = sock.send_to(&probe, alvo).await;
            }
            if !st.eh_invisivel() {
                let pkt = montar_beacon_json(&st);
                for alvo in destinos_broadcast() {
                    let _ = sock.send_to(&pkt, alvo).await;
                }
            }
        }
    });
}

/// Starts announcement and listening. Failures are silent on purpose: without mDNS,
/// UDP broadcast discovery and the manual contact list keep working.
pub fn iniciar(state: Arc<AppState>) {
    iniciar_beacon_udp(state.clone());

    let daemon = match ServiceDaemon::new() {
        Ok(daemon) => daemon,
        Err(_) => return,
    };

    anunciar_com(&daemon, &state);

    let receptor = match daemon.browse(SERVICO) {
        Ok(receptor) => receptor,
        Err(_) => return,
    };

    *state.mdns.lock().unwrap_or_else(|e| e.into_inner()) = Some(daemon);

    let estado_busca = state.clone();
    tauri::async_runtime::spawn(async move {
        while let Ok(evento) = receptor.recv_async().await {
            if let ServiceEvent::ServiceResolved(info) = evento {
                if let Some(descoberto) = converter(&info, estado_busca.identidade.peer_id()) {
                    processar_descoberto(&estado_busca, descoberto);
                }
            }
        }
    });

    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(INTERVALO_LIMPEZA).await;
            state.limpar_descobertos();
        }
    });
}

/// Re-announces after changing the machine name or port.
pub fn reanunciar(state: &Arc<AppState>) {
    let guarda = state.mdns.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(daemon) = guarda.as_ref() {
        anunciar_com(daemon, state);
    }
}

fn anunciar_com(daemon: &ServiceDaemon, state: &AppState) {
    if state.eh_invisivel() {
        let fullname = format!("{}.{}", state.identidade.peer_id(), SERVICO);
        let _ = daemon.unregister(&fullname);
        return;
    }
    if let Some(info) = montar_info(state) {
        // Re-registering the same name replaces the previous announcement.
        let _ = daemon.register(info);
    }
}

/// Converts a resolved service into something the frontend can display.
fn converter(info: &ResolvedService, eu: &str) -> Option<Descoberto> {
    let peer = info.txt_properties.get_property_val_str("peer")?;
    if peer == eu {
        return None;
    }

    let nome = info
        .txt_properties
        .get_property_val_str("nome")
        .map(str::to_string)
        .filter(|n| !n.trim().is_empty())
        .or_else(|| Some(peer.to_string()))?;

    let endereco = info
        .addresses
        .iter()
        .find(|ip| ip.is_ipv4() && !ip.is_loopback())
        .or_else(|| info.addresses.iter().find(|ip| !ip.is_loopback()))?;

    Some(Descoberto {
        nome,
        host: endereco.to_ip_addr().to_string(),
        porta: info.port,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn host_local_so_tem_ascii_seguro() {
        let host = host_local();
        assert!(!host.is_empty());
        assert!(host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-'));
    }

    #[test]
    fn servico_termina_no_dominio_correto() {
        assert!(SERVICO.ends_with("._tcp.local."));
    }
}
