//! Wake-on-LAN: turns on a LAN machine from the MAC saved in the contacts list.
//!
//! The magic packet is 6 bytes `0xFF` followed by the MAC repeated 16 times (102 B).
//! It is sent via broadcast on port 9 (and 7, used by some NICs) both
//! to 255.255.255.255 and to the contact's subnet broadcast — on
//! VLAN networks the global broadcast does not always arrive.

use anyhow::{bail, Result};
use std::net::{IpAddr, SocketAddr, UdpSocket};

/// Accepts `AA:BB:CC:DD:EE:FF`, `aa-bb-cc-dd-ee-ff`, and `AABBCCDDEEFF`.
pub fn normalizar_mac(mac: &str) -> Result<[u8; 6]> {
    let hex: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() != 12 {
        bail!("MAC inválido — use o formato AA:BB:CC:DD:EE:FF");
    }
    let mut bytes = [0u8; 6];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| anyhow::anyhow!("MAC inválido — use o formato AA:BB:CC:DD:EE:FF"))?;
    }
    Ok(bytes)
}

pub fn pacote(mac: [u8; 6]) -> [u8; 102] {
    let mut pacote = [0xFFu8; 102];
    for rodada in 0..16 {
        let inicio = 6 + rodada * 6;
        pacote[inicio..inicio + 6].copy_from_slice(&mac);
    }
    pacote
}

/// `host` is the contact's IP (used to compute the subnet broadcast).
pub fn acordar(mac: &str, host: Option<&str>) -> Result<()> {
    let mac = normalizar_mac(mac)?;
    let pacote = pacote(mac);

    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_broadcast(true)?;

    let mut destinos = vec![
        "255.255.255.255:9".to_string(),
        "255.255.255.255:7".to_string(),
    ];
    if let Some(host) = host {
        if let Ok(IpAddr::V4(ip)) = host.parse::<IpAddr>() {
            let o = ip.octets();
            for porta in [7, 9] {
                destinos.push(format!("{}.{}.{}.255:{porta}", o[0], o[1], o[2]));
            }
        }
    }

    let mut enviados = 0;
    for destino in destinos {
        if let Ok(endereco) = destino.parse::<SocketAddr>() {
            if socket.send_to(&pacote, endereco).is_ok() {
                enviados += 1;
            }
        }
    }

    if enviados == 0 {
        bail!("não consegui enviar o pacote mágico — verifique a rede");
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_formatos_de_mac() {
        let esperado = [0xAA, 0xBB, 0xCC, 0x01, 0x02, 0x03];
        assert_eq!(normalizar_mac("AA:BB:CC:01:02:03").unwrap(), esperado);
        assert_eq!(normalizar_mac("aa-bb-cc-01-02-03").unwrap(), esperado);
        assert_eq!(normalizar_mac("aabbcc010203").unwrap(), esperado);
    }

    #[test]
    fn recusa_mac_invalido() {
        assert!(normalizar_mac("AA:BB:CC").is_err());
        assert!(normalizar_mac("").is_err());
        assert!(normalizar_mac("ZZ:BB:CC:01:02:03").is_err());
    }

    #[test]
    fn pacote_tem_assinatura_e_mac_repetido() {
        let mac = [1, 2, 3, 4, 5, 6];
        let pacote = pacote(mac);
        assert_eq!(pacote.len(), 102);
        assert!(pacote[..6].iter().all(|b| *b == 0xFF));
        for rodada in 0..16 {
            let inicio = 6 + rodada * 6;
            assert_eq!(&pacote[inicio..inicio + 6], &mac);
        }
    }
}
