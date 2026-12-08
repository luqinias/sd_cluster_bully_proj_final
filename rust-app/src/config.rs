//! Configuracao do no, lida de variaveis de ambiente (nada e fixo no codigo).
//!
//!   NODE_ID            numero deste no (prioridade no Bully: maior vence)       obrigatorio
//!   PEERS              demais nos: "2=rust-2:8080,3=rust-3:8080,..."            obrigatorio
//!   PORT               porta HTTP interna                                        8080
//!   HEARTBEAT_MS       intervalo entre batimentos enviados pelo lider            250
//!   LEADER_TIMEOUT_MS  silencio do lider que dispara a suspeita de falha         900
//!   OK_WAIT_MS         espera pelo Ok dos nos maiores apos enviar Eleicao        400
//!   COORD_WAIT_MS      espera pelo Coordenador apos receber um Ok                1500
//!   STARTUP_DELAY_MS   espera antes da primeira eleicao (servidor HTTP no ar)    500

use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Config {
    pub id: u32,
    pub porta: u16,
    /// id do par -> "host:porta" (nome do servico na rede do Compose)
    pub pares: BTreeMap<u32, String>,
    pub heartbeat: Duration,
    pub leader_timeout: Duration,
    pub ok_wait: Duration,
    pub coord_wait: Duration,
    pub startup_delay: Duration,
}

fn env_ms(nome: &str, padrao: u64) -> Result<Duration, String> {
    match std::env::var(nome) {
        Ok(v) if !v.trim().is_empty() => v
            .trim()
            .parse::<u64>()
            .map(Duration::from_millis)
            .map_err(|_| format!("{nome} invalido: '{v}' (esperado inteiro em ms)")),
        _ => Ok(Duration::from_millis(padrao)),
    }
}

/// Interpreta PEERS no formato "id=host:porta" separado por virgulas.
pub fn parse_pares(texto: &str, proprio: u32) -> Result<BTreeMap<u32, String>, String> {
    let mut pares = BTreeMap::new();
    for item in texto.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (id, end) = item
            .split_once('=')
            .ok_or_else(|| format!("PEERS: item '{item}' sem '=' (use id=host:porta)"))?;
        let id: u32 = id
            .trim()
            .parse()
            .map_err(|_| format!("PEERS: id invalido em '{item}'"))?;
        if id == proprio {
            return Err(format!("PEERS nao pode conter o proprio no ({id})"));
        }
        if pares.insert(id, end.trim().to_string()).is_some() {
            return Err(format!("PEERS: id {id} repetido"));
        }
    }
    if pares.is_empty() {
        return Err("PEERS vazio: o no precisa conhecer os demais".into());
    }
    Ok(pares)
}

impl Config {
    pub fn do_ambiente() -> Result<Config, String> {
        let id: u32 = std::env::var("NODE_ID")
            .map_err(|_| "NODE_ID ausente".to_string())?
            .trim()
            .parse()
            .map_err(|_| "NODE_ID invalido (esperado inteiro)".to_string())?;
        let pares = parse_pares(&std::env::var("PEERS").unwrap_or_default(), id)?;
        let porta = std::env::var("PORT")
            .ok()
            .and_then(|p| p.trim().parse().ok())
            .unwrap_or(8080);
        Ok(Config {
            id,
            porta,
            pares,
            heartbeat: env_ms("HEARTBEAT_MS", 250)?,
            leader_timeout: env_ms("LEADER_TIMEOUT_MS", 900)?,
            ok_wait: env_ms("OK_WAIT_MS", 400)?,
            coord_wait: env_ms("COORD_WAIT_MS", 1500)?,
            startup_delay: env_ms("STARTUP_DELAY_MS", 500)?,
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_pares_validos() {
        let p = parse_pares("1=rust-1:8080, 3=rust-3:8080", 2).unwrap();
        assert_eq!(p.len(), 2);
        assert_eq!(p[&3], "rust-3:8080");
    }

    #[test]
    fn rejeita_proprio_id() {
        assert!(parse_pares("2=rust-2:8080", 2).is_err());
    }

    #[test]
    fn rejeita_vazio_e_malformado() {
        assert!(parse_pares("", 1).is_err());
        assert!(parse_pares("rust-2:8080", 1).is_err());
    }
}
