//! Descoberta automática na rede local via mDNS.
//!
//! A agenda por IP continua sendo o caminho principal. Este módulo é só uma
//! conveniência: quando funciona, os computadores aparecem sozinhos na lista
//! "na rede". Quando a rede bloqueia multicast, nada quebra — o usuário só
//! cadastra o IP na mão.

use std::{sync::Arc, time::Duration};

use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};

use crate::net::{self, ips_locais, AppState, Descoberto};
use serde_json::json;

/// Tipo de serviço anunciado. Precisa terminar em `._tcp.local.`.
pub const SERVICO: &str = "_cais._tcp.local.";

/// De quanto em quanto tempo varremos descobertas antigas.
const INTERVALO_LIMPEZA: Duration = Duration::from_secs(15);

/// Nome do host mDNS. Aceita apenas ASCII simples para não quebrar o protocolo.
fn host_local() -> String {
    let bruto = hostname::get()
        .map(|h| h.to_string_lossy().to_string())
        .unwrap_or_else(|_| "cais".to_string());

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
        "cais".to_string()
    } else {
        limpo.chars().take(40).collect()
    }
}

/// Monta o anúncio. O nome da instância é o `peer_id` (estável), e o nome
/// amigável vai no TXT — assim renomear a máquina não cria um serviço órfão.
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

/// Liga o anúncio e a escuta. Falhas são silenciosas de propósito: sem mDNS a
/// agenda manual continua funcionando.
pub fn iniciar(state: Arc<AppState>) {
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
                    let nome_d = descoberto.nome.trim().to_string();
                    let host_d = descoberto.host.clone();
                    let porta_d = descoberto.porta;
                    estado_busca.atualizar_descoberto(descoberto);

                    // Adiciona ou atualiza IP automaticamente na lista de conversas e conecta
                    // (se este computador não estiver em Modo Invisível / fora da rede).
                    if !estado_busca.eh_invisivel()
                        && !nome_d.is_empty()
                        && !nome_d.eq_ignore_ascii_case(&estado_busca.nome_local())
                    {
                        let mudou = match estado_busca.db().contato(&nome_d) {
                            Ok(Some(c)) => c.host != host_d || c.porta != porta_d,
                            Ok(None) => true,
                            Err(_) => false,
                        };
                        if mudou {
                            if estado_busca.db().salvar_contato(&nome_d, &host_d, porta_d).is_ok() {
                                estado_busca.emitir("contatos", json!({}));
                            }
                        }
                        if !estado_busca.esta_online(&nome_d) {
                            let st = estado_busca.clone();
                            let alvo = nome_d.clone();
                            tauri::async_runtime::spawn(async move {
                                let _ = net::discar(st, alvo).await;
                            });
                        }
                    }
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

/// Reanuncia depois de trocar o nome da máquina ou a porta.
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
        // Re-registrar o mesmo nome substitui o anúncio anterior.
        let _ = daemon.register(info);
    }
}

/// Converte um serviço resolvido em algo que o front sabe exibir.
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
