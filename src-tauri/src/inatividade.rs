//! Idle detection rules for automatic presence (auto-away).
//!
//! On Windows the idle time comes from `GetLastInputInfo`, which reports
//! system-wide mouse/keyboard inactivity and keeps working while the window is
//! minimized or hidden to the tray. Other platforms fall back to the activity
//! timestamp reported by the frontend.

use std::time::Instant;

/// Default inactive threshold in minutes (5 minutes is responsive enough to
/// signal "busy" without marking short breaks as away).
pub const PADRAO_MINUTOS: u32 = 5;

/// Thresholds offered in Settings; `0` disables auto-away.
pub const MINUTOS_PERMITIDOS: [u32; 3] = [0, 5, 10];

pub fn minutos_validos(minutos: u32) -> bool {
    MINUTOS_PERMITIDOS.contains(&minutos)
}

/// Presence transition decided by the idle-state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transicao {
    Nenhuma,
    Ocupado,
    Disponivel,
}

/// Decides what to do on each tick without touching app state.
///
/// Rules:
/// - idle past the threshold while manually "disponivel" -> "ocupado";
/// - activity after an automatic "ocupado" -> back to "disponivel";
/// - manual "ausente"/"nao_perturbe"/"ocupado" statuses are never overridden;
/// - disabling auto-away (`limiar_segs == 0`) restores an automatic busy state.
pub fn decidir(
    ocioso_segs: u64,
    limiar_segs: u64,
    presenca_atual: &str,
    auto_ocioso: bool,
) -> Transicao {
    if limiar_segs == 0 {
        return if auto_ocioso && presenca_atual == "ocupado" {
            Transicao::Disponivel
        } else {
            Transicao::Nenhuma
        };
    }

    if ocioso_segs >= limiar_segs {
        if !auto_ocioso && presenca_atual == "disponivel" {
            Transicao::Ocupado
        } else {
            Transicao::Nenhuma
        }
    } else if auto_ocioso {
        if presenca_atual == "ocupado" {
            Transicao::Disponivel
        } else {
            Transicao::Nenhuma
        }
    } else {
        Transicao::Nenhuma
    }
}

/// Seconds since the last system-wide user input, when the platform exposes it.
#[cfg(windows)]
pub fn ocioso_segundos() -> Option<u64> {
    use std::mem::size_of;

    #[repr(C)]
    struct LastInputInfo {
        cb_size: u32,
        dw_time: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetLastInputInfo(plii: *mut LastInputInfo) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetTickCount() -> u32;
    }

    let mut info = LastInputInfo {
        cb_size: size_of::<LastInputInfo>() as u32,
        dw_time: 0,
    };
    // SAFETY: `info` is a valid, properly sized LASTINPUTINFO buffer and the
    // Win32 calls only read the system tick counters.
    let ok = unsafe { GetLastInputInfo(&mut info) };
    if ok == 0 {
        return None;
    }
    // SAFETY: GetTickCount has no preconditions and the subtraction wraps
    // correctly across the 49-day 32-bit tick rollover.
    let agora = unsafe { GetTickCount() };
    let diff_ms = agora.wrapping_sub(info.dw_time);
    Some((diff_ms as u64) / 1000)
}

/// Fallback used on platforms without a system-wide idle timer.
#[cfg(not(windows))]
pub fn ocioso_segundos() -> Option<u64> {
    None
}

/// Tracks the last activity observed by the frontend (fallback platforms).
pub struct RastreadorAtividade {
    ultima: Instant,
}

impl RastreadorAtividade {
    pub fn novo() -> Self {
        Self {
            ultima: Instant::now(),
        }
    }

    pub fn registrar(&mut self) {
        self.ultima = Instant::now();
    }

    pub fn segundos(&self) -> u64 {
        self.ultima.elapsed().as_secs()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn padrao_e_cinco_minutos() {
        assert_eq!(PADRAO_MINUTOS, 5);
        assert!(minutos_validos(0));
        assert!(minutos_validos(5));
        assert!(minutos_validos(10));
        assert!(!minutos_validos(7));
    }

    #[test]
    fn ficar_ocioso_muda_disponivel_para_ocupado() {
        assert_eq!(
            decidir(300, 300, "disponivel", false),
            Transicao::Ocupado
        );
        assert_eq!(
            decidir(301, 300, "disponivel", false),
            Transicao::Ocupado
        );
    }

    #[test]
    fn atividade_restaura_ocupado_automatico() {
        assert_eq!(decidir(10, 300, "ocupado", true), Transicao::Disponivel);
        assert_eq!(decidir(299, 300, "ocupado", true), Transicao::Disponivel);
    }

    #[test]
    fn nao_mexe_em_status_manual() {
        // Manual "ocupado" stays busy even after activity.
        assert_eq!(decidir(10, 300, "ocupado", false), Transicao::Nenhuma);
        // Manual "ausente"/"nao_perturbe" is never overridden by auto-away.
        assert_eq!(decidir(600, 300, "ausente", false), Transicao::Nenhuma);
        assert_eq!(
            decidir(600, 300, "nao_perturbe", false),
            Transicao::Nenhuma
        );
        // Still inside the threshold and available: nothing to do.
        assert_eq!(decidir(299, 300, "disponivel", false), Transicao::Nenhuma);
    }

    #[test]
    fn desativar_restaura_ocupado_automatico() {
        assert_eq!(decidir(600, 0, "ocupado", true), Transicao::Disponivel);
        assert_eq!(decidir(0, 0, "ocupado", false), Transicao::Nenhuma);
        assert_eq!(decidir(0, 0, "disponivel", false), Transicao::Nenhuma);
    }

    #[test]
    fn rastreador_conta_segundos_desde_o_registro() {
        let mut r = RastreadorAtividade::novo();
        assert!(r.segundos() <= 1);
        r.registrar();
        assert_eq!(r.segundos(), 0);
    }
}
