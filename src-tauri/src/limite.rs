//! Simple per-peer sliding-window rate limiter (abuse protection).

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

pub struct Permissor {
    janela: Duration,
    max: u32,
    registros: HashMap<String, (Instant, u32)>,
}

impl Permissor {
    pub fn novo(janela: Duration, max: u32) -> Self {
        Self {
            janela,
            max,
            registros: HashMap::new(),
        }
    }

    pub fn permitir(&mut self, chave: &str, agora: Instant) -> bool {
        if self.registros.len() > 512 {
            let expiracao = self.janela * 2;
            self.registros
                .retain(|_, (inicio, _)| agora.saturating_duration_since(*inicio) < expiracao);
        }
        let entrada = self
            .registros
            .entry(chave.to_string())
            .or_insert((agora, 0));
        if agora.saturating_duration_since(entrada.0) >= self.janela {
            *entrada = (agora, 0);
        }
        if entrada.1 >= self.max {
            return false;
        }
        entrada.1 += 1;
        true
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bloqueia_acima_do_limite_na_mesma_janela() {
        let mut p = Permissor::novo(Duration::from_secs(5), 3);
        let t0 = Instant::now();
        assert!(p.permitir("farmacia", t0));
        assert!(p.permitir("farmacia", t0));
        assert!(p.permitir("farmacia", t0));
        assert!(!p.permitir("farmacia", t0));
        // Another peer still has its own budget.
        assert!(p.permitir("cozinha", t0));
    }

    #[test]
    fn libera_novamente_depois_da_janela() {
        let mut p = Permissor::novo(Duration::from_secs(5), 1);
        let t0 = Instant::now();
        assert!(p.permitir("farmacia", t0));
        assert!(!p.permitir("farmacia", t0 + Duration::from_secs(1)));
        assert!(p.permitir("farmacia", t0 + Duration::from_secs(6)));
    }

    #[test]
    fn limpa_registros_antigos_quando_cresce() {
        let mut p = Permissor::novo(Duration::from_millis(10), 1);
        let t0 = Instant::now();
        for i in 0..600 {
            assert!(p.permitir(&format!("peer-{i}"), t0));
        }
        // After the retention window the stale entries are dropped.
        assert!(p.permitir("novo", t0 + Duration::from_secs(1)));
        assert!(p.registros.len() < 600);
    }
}
