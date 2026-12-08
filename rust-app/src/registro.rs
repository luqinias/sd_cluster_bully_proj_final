//! Registro estruturado dos eventos do protocolo.
//!
//! Cada evento vira UMA linha JSON no stdout (coletada por `docker compose logs`) e fica tambem
//! num anel em memoria (ultimos 1000), exposto em GET /registro. Os scripts montam a linha do tempo
//! das eleicoes (quem perguntou, quem respondeu, quem venceu) a partir dessas linhas.

use serde::Serialize;
use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

const CAPACIDADE: usize = 1000;

#[derive(Clone, Debug, Serialize)]
pub struct Evento {
    /// horario de parede em ISO-8601 com milissegundos (UTC)
    pub ts: String,
    /// mesmo horario em ms desde a epoca Unix (facilita calculos)
    pub ts_ms: u128,
    /// mesmo horario em microssegundos: ordena eventos de nos diferentes no mesmo milissegundo
    /// (todos os conteineres leem o relogio do mesmo host)
    pub ts_us: u128,
    pub no: u32,
    pub evento: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub de: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub para: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eleicao: Option<String>,
    /// lider conhecido pelo no logo apos o evento
    pub lider: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub detalhe: String,
}

pub struct Registro {
    no: u32,
    eventos: VecDeque<Evento>,
    /// false nos testes unitarios (nao polui a saida)
    imprimir: bool,
}

/// Campos opcionais de um evento.
#[derive(Default)]
pub struct Campos {
    pub de: Option<u32>,
    pub para: Option<u32>,
    pub eleicao: Option<String>,
    pub detalhe: String,
}

pub fn agora_us() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros()
}

pub fn agora_ms() -> u128 {
    agora_us() / 1000
}

/// Converte ms desde a epoca em "AAAA-MM-DDTHH:MM:SS.mmmZ" (algoritmo de datas civis de H. Hinnant).
pub fn iso(ms: u128) -> String {
    let secs = (ms / 1000) as i64;
    let milli = (ms % 1000) as u32;
    let dias = secs.div_euclid(86_400);
    let resto = secs.rem_euclid(86_400);
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = yoe + era * 400 + if mes <= 2 { 1 } else { 0 };
    format!(
        "{ano:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}.{milli:03}Z",
        resto / 3600,
        (resto % 3600) / 60,
        resto % 60
    )
}

impl Registro {
    pub fn novo(no: u32, imprimir: bool) -> Registro {
        Registro {
            no,
            eventos: VecDeque::with_capacity(CAPACIDADE),
            imprimir,
        }
    }

    pub fn anotar(&mut self, evento: &'static str, lider: Option<u32>, c: Campos) {
        let us = agora_us();
        let ms = us / 1000;
        let ev = Evento {
            ts: iso(ms),
            ts_ms: ms,
            ts_us: us,
            no: self.no,
            evento,
            de: c.de,
            para: c.para,
            eleicao: c.eleicao,
            lider,
            detalhe: c.detalhe,
        };
        if self.imprimir {
            if let Ok(linha) = serde_json::to_string(&ev) {
                println!("{linha}");
            }
        }
        if self.eventos.len() == CAPACIDADE {
            self.eventos.pop_front();
        }
        self.eventos.push_back(ev);
    }

    /// Ultimos `n` eventos, do mais antigo para o mais recente.
    pub fn ultimos(&self, n: usize) -> Vec<Evento> {
        let inicio = self.eventos.len().saturating_sub(n);
        self.eventos.iter().skip(inicio).cloned().collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn iso_conhecido() {
        // 2026-12-08T12:34:56.789Z
        assert_eq!(iso(1_796_733_296_789), "2026-12-08T12:34:56.789Z");
        assert_eq!(iso(0), "1970-01-01T00:00:00.000Z");
    }

    #[test]
    fn anel_limitado() {
        let mut r = Registro::novo(1, false);
        for _ in 0..(CAPACIDADE + 10) {
            r.anotar("inicio", None, Campos::default());
        }
        assert_eq!(r.ultimos(usize::MAX).len(), CAPACIDADE);
        assert_eq!(r.ultimos(5).len(), 5);
    }
}
