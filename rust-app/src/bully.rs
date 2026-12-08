//! Algoritmo de eleicao de lider Bully (Garcia-Molina, 1982), escrito pela equipe.
//!
//! Este modulo e uma MAQUINA DE ESTADOS PURA: nao faz rede nem dorme. Cada metodo recebe um
//! estimulo (mensagem recebida, passagem do tempo, resultado da espera do Ok), atualiza o estado
//! do no e devolve uma `Acao` dizendo o que precisa ser enviado. Quem chama (main.rs) segura o
//! Mutex so durante a chamada e faz os envios HTTP DEPOIS de soltar a trava.
//!
//! Regras (iguais ao exemplo main.rs da aula, agora com um processo por conteiner):
//!   1. O lider envia Batimento a todos a cada HEARTBEAT_MS.
//!   2. Seguidor sem batimento por mais de LEADER_TIMEOUT_MS suspeita do lider e abre eleicao.
//!   3. Abrir eleicao = enviar Eleicao so aos nos de numero MAIOR e esperar Ok por OK_WAIT_MS.
//!   4. Nenhum Ok: o no se declara lider e envia Coordenador a todos.
//!   5. Recebeu Eleicao de um menor: responde Ok e abre a propria eleicao (se ainda nao abriu).
//!   6. Recebeu Ok mas nenhum Coordenador em COORD_WAIT_MS: reabre a eleicao.
//!   7. Recebeu Coordenador de um maior: adota-o como lider.
//!   8. Ao iniciar (ou reiniciar), o no abre eleicao: se for o maior vivo, retoma a lideranca.
//!
//! Regras de convergencia (contestacao), para curar dois lideres apos particao:
//!
//!   9. Coordenador ou Batimento de um no MENOR que eu: abro eleicao (o maior vivo deve vencer).
//!  10. Batimento de um no MAIOR que o lider que conheco: adoto o maior.

use crate::registro::{Campos, Registro};
use serde::Serialize;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Papel {
    Lider,
    Seguidor,
    Candidato,
}

/// Em que ponto da eleicao o no candidato esta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fase {
    /// mandou Eleicao aos maiores e espera as respostas (Ok) ate OK_WAIT_MS
    AguardandoOk { desde: Instant },
    /// algum maior respondeu Ok: espera o Coordenador dele ate COORD_WAIT_MS
    AguardandoCoordenador { desde: Instant },
}

/// O que a camada de rede deve fazer depois de uma transicao.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acao {
    Nenhuma,
    /// enviar Eleicao a `alvos` (todos maiores) e, ao fim, chamar `concluir_espera_ok`
    PerguntarMaiores {
        eleicao: String,
        alvos: Vec<u32>,
    },
    /// enviar Coordenador a `alvos` (todos os demais)
    AnunciarCoordenador {
        eleicao: String,
        alvos: Vec<u32>,
    },
    /// enviar Batimento a `alvos` (todos os demais)
    EnviarBatimentos {
        alvos: Vec<u32>,
    },
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Contadores {
    pub batimentos_enviados: u64,
    pub batimentos_recebidos: u64,
    pub eleicoes_iniciadas: u64,
    pub eleicoes_recebidas: u64,
    pub oks_enviados: u64,
    pub oks_recebidos: u64,
    pub coordenadores_enviados: u64,
    pub coordenadores_recebidos: u64,
    pub vitorias: u64,
    pub suspeitas: u64,
    pub contestacoes: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct Tempos {
    pub heartbeat: Duration,
    pub leader_timeout: Duration,
    pub ok_wait: Duration,
    pub coord_wait: Duration,
}

pub struct EstadoNo {
    pub id: u32,
    /// numeros dos demais nos (ordenados)
    pub pares: Vec<u32>,
    pub tempos: Tempos,
    pub lider: Option<u32>,
    pub papel: Papel,
    pub fase: Option<Fase>,
    pub eleicao_atual: Option<String>,
    pub seq_eleicao: u64,
    pub ultimo_batimento: Instant,
    pub ultimo_batimento_enviado: Instant,
    pub iniciado: Instant,
    pub contadores: Contadores,
    pub registro: Registro,
}

impl EstadoNo {
    pub fn novo(
        id: u32,
        mut pares: Vec<u32>,
        tempos: Tempos,
        imprimir_log: bool,
        agora: Instant,
    ) -> Self {
        pares.sort_unstable();
        let mut st = EstadoNo {
            id,
            pares,
            tempos,
            lider: None,
            papel: Papel::Seguidor,
            fase: None,
            eleicao_atual: None,
            seq_eleicao: 0,
            ultimo_batimento: agora,
            ultimo_batimento_enviado: agora,
            iniciado: agora,
            contadores: Contadores::default(),
            registro: Registro::novo(id, imprimir_log),
        };
        let detalhe = format!(
            "pares={:?} heartbeat_ms={} leader_timeout_ms={} ok_wait_ms={} coord_wait_ms={}",
            st.pares,
            tempos.heartbeat.as_millis(),
            tempos.leader_timeout.as_millis(),
            tempos.ok_wait.as_millis(),
            tempos.coord_wait.as_millis()
        );
        st.anotar(
            "inicio",
            Campos {
                detalhe,
                ..Default::default()
            },
        );
        st
    }

    pub fn em_eleicao(&self) -> bool {
        self.fase.is_some()
    }

    fn anotar(&mut self, evento: &'static str, c: Campos) {
        let lider = self.lider;
        self.registro.anotar(evento, lider, c);
    }

    fn maiores(&self) -> Vec<u32> {
        self.pares
            .iter()
            .copied()
            .filter(|&p| p > self.id)
            .collect()
    }

    /// Regra 3: abre uma eleicao (se ainda nao houver uma em curso neste no).
    pub fn iniciar_eleicao(&mut self, motivo: &str, agora: Instant) -> Acao {
        if self.em_eleicao() {
            return Acao::Nenhuma;
        }
        self.seq_eleicao += 1;
        let eleicao = format!("{}-{}", self.id, self.seq_eleicao);
        self.eleicao_atual = Some(eleicao.clone());
        self.papel = Papel::Candidato;
        self.fase = Some(Fase::AguardandoOk { desde: agora });
        self.contadores.eleicoes_iniciadas += 1;
        let alvos = self.maiores();
        self.anotar(
            "eleicao_inicio",
            Campos {
                eleicao: Some(eleicao.clone()),
                detalhe: format!("motivo={motivo}; pergunta aos maiores {alvos:?}"),
                ..Default::default()
            },
        );
        if alvos.is_empty() {
            // Sou o maior numero do cluster: nao ha a quem perguntar, venci.
            return self.vencer(eleicao, "nao ha nos maiores", agora);
        }
        for &p in &alvos {
            self.anotar(
                "eleicao_enviada",
                Campos {
                    para: Some(p),
                    eleicao: Some(eleicao.clone()),
                    ..Default::default()
                },
            );
        }
        Acao::PerguntarMaiores { eleicao, alvos }
    }

    /// Regra 4: o no se declara lider e anuncia Coordenador a todos.
    fn vencer(&mut self, eleicao: String, motivo: &str, agora: Instant) -> Acao {
        self.lider = Some(self.id);
        self.papel = Papel::Lider;
        self.fase = None;
        self.eleicao_atual = None;
        self.contadores.vitorias += 1;
        // forca o primeiro batimento no proximo tique
        self.ultimo_batimento_enviado = agora.checked_sub(self.tempos.heartbeat).unwrap_or(agora);
        self.anotar(
            "vitoria",
            Campos {
                eleicao: Some(eleicao.clone()),
                detalhe: motivo.to_string(),
                ..Default::default()
            },
        );
        Acao::AnunciarCoordenador {
            eleicao,
            alvos: self.pares.clone(),
        }
    }

    /// Resultado da espera do Ok: lista (par, Ok recebido?, detalhe do erro).
    pub fn concluir_espera_ok(
        &mut self,
        eleicao: &str,
        resultados: &[(u32, bool, String)],
        agora: Instant,
    ) -> Acao {
        for (p, ok, det) in resultados {
            if *ok {
                self.contadores.oks_recebidos += 1;
                self.anotar(
                    "ok_recebido",
                    Campos {
                        de: Some(*p),
                        eleicao: Some(eleicao.to_string()),
                        ..Default::default()
                    },
                );
            } else {
                self.anotar(
                    "sem_resposta",
                    Campos {
                        de: Some(*p),
                        eleicao: Some(eleicao.to_string()),
                        detalhe: det.clone(),
                        ..Default::default()
                    },
                );
            }
        }
        // A eleicao pode ter sido encerrada enquanto esperavamos (chegou um Coordenador).
        if self.eleicao_atual.as_deref() != Some(eleicao)
            || !matches!(self.fase, Some(Fase::AguardandoOk { .. }))
        {
            return Acao::Nenhuma;
        }
        let respondentes: Vec<u32> = resultados.iter().filter(|r| r.1).map(|r| r.0).collect();
        if respondentes.is_empty() {
            self.vencer(eleicao.to_string(), "nenhum maior respondeu Ok", agora)
        } else {
            // Regra 6 (parte 1): um maior esta vivo; desisto e espero o Coordenador dele.
            self.fase = Some(Fase::AguardandoCoordenador { desde: agora });
            self.anotar(
                "aguarda_coordenador",
                Campos {
                    eleicao: Some(eleicao.to_string()),
                    detalhe: format!("Ok de {respondentes:?}"),
                    ..Default::default()
                },
            );
            Acao::Nenhuma
        }
    }

    /// Regra 5: recebi Eleicao. Devolve (responder Ok?, acao seguinte).
    pub fn receber_eleicao(
        &mut self,
        de: u32,
        eleicao: Option<String>,
        agora: Instant,
    ) -> (bool, Acao) {
        self.contadores.eleicoes_recebidas += 1;
        self.anotar(
            "eleicao_recebida",
            Campos {
                de: Some(de),
                eleicao: eleicao.clone(),
                ..Default::default()
            },
        );
        if de >= self.id {
            // So os maiores recebem Eleicao; isto indica configuracao errada de PEERS.
            self.anotar(
                "eleicao_ignorada",
                Campos {
                    de: Some(de),
                    eleicao,
                    detalhe: "remetente nao e menor".into(),
                    ..Default::default()
                },
            );
            return (false, Acao::Nenhuma);
        }
        self.contadores.oks_enviados += 1;
        self.anotar(
            "ok_enviado",
            Campos {
                para: Some(de),
                eleicao,
                ..Default::default()
            },
        );
        let acao = self.iniciar_eleicao(&format!("recebeu Eleicao do no {de}"), agora);
        (true, acao)
    }

    /// Regras 7 e 9: recebi Coordenador.
    pub fn receber_coordenador(
        &mut self,
        de: u32,
        eleicao: Option<String>,
        agora: Instant,
    ) -> Acao {
        self.contadores.coordenadores_recebidos += 1;
        self.anotar(
            "coordenador_recebido",
            Campos {
                de: Some(de),
                eleicao: eleicao.clone(),
                ..Default::default()
            },
        );
        if de > self.id {
            self.adotar_lider(de, agora, "Coordenador");
            Acao::Nenhuma
        } else {
            // Um menor se declarou lider, mas eu estou vivo e sou maior: contesto.
            self.contestar(de, agora)
        }
    }

    /// Regras 1, 9 e 10: recebi Batimento.
    pub fn receber_batimento(&mut self, de: u32, agora: Instant) -> Acao {
        self.contadores.batimentos_recebidos += 1;
        if self.lider == Some(de) {
            self.ultimo_batimento = agora;
            return Acao::Nenhuma;
        }
        if de > self.id {
            // Lider desconhecido e maior que eu. Adoto se for maior que o lider que conheco
            // (ou se nao conheco nenhum / eu era o lider). Se conheco um lider ainda maior,
            // ignoro: o maior vai se impor sobre este por esta mesma regra.
            let lider_silencioso =
                agora.duration_since(self.ultimo_batimento) > self.tempos.leader_timeout;
            let adota = match self.lider {
                None => true,
                Some(l) => l == self.id || de > l || self.em_eleicao() || lider_silencioso,
            };
            if adota {
                self.adotar_lider(de, agora, "Batimento");
            }
            Acao::Nenhuma
        } else {
            self.contestar(de, agora)
        }
    }

    fn adotar_lider(&mut self, novo: u32, agora: Instant, via: &str) {
        let anterior = self.lider;
        self.lider = Some(novo);
        self.papel = Papel::Seguidor;
        let eleicao = self.eleicao_atual.take();
        let estava_em_eleicao = self.fase.take().is_some();
        self.ultimo_batimento = agora;
        if anterior == Some(novo) && !estava_em_eleicao {
            return; // confirmacao do lider que ja conhecia: nada muda, nada a registrar
        }
        self.anotar(
            "lider_adotado",
            Campos {
                de: Some(novo),
                eleicao,
                detalhe: format!("via {via}; anterior={anterior:?}"),
                ..Default::default()
            },
        );
    }

    fn contestar(&mut self, menor: u32, agora: Instant) -> Acao {
        if self.em_eleicao() {
            return Acao::Nenhuma;
        }
        self.contadores.contestacoes += 1;
        self.anotar(
            "contestacao",
            Campos {
                de: Some(menor),
                detalhe: format!(
                    "no {menor} se apresenta como lider, mas {} e maior e esta vivo",
                    self.id
                ),
                ..Default::default()
            },
        );
        self.iniciar_eleicao(&format!("contesta lideranca do no {menor}"), agora)
    }

    /// Chamado pelo laco de supervisao (a cada ~50 ms). Regras 1, 2, 6 e 8.
    pub fn tique(&mut self, agora: Instant) -> Acao {
        match (self.papel, self.fase) {
            (Papel::Lider, _) => {
                if agora.duration_since(self.ultimo_batimento_enviado) >= self.tempos.heartbeat {
                    self.ultimo_batimento_enviado = agora;
                    self.contadores.batimentos_enviados += self.pares.len() as u64;
                    Acao::EnviarBatimentos {
                        alvos: self.pares.clone(),
                    }
                } else {
                    Acao::Nenhuma
                }
            }
            (_, Some(Fase::AguardandoCoordenador { desde })) => {
                if agora.duration_since(desde) > self.tempos.coord_wait {
                    // Regra 6 (parte 2): o maior que respondeu Ok sumiu antes de se anunciar.
                    let eleicao = self.eleicao_atual.take();
                    self.fase = None;
                    self.anotar(
                        "reinicio_eleicao",
                        Campos {
                            eleicao,
                            detalhe: format!(
                                "nenhum Coordenador em {} ms apos o Ok",
                                self.tempos.coord_wait.as_millis()
                            ),
                            ..Default::default()
                        },
                    );
                    self.iniciar_eleicao("Coordenador nao chegou", agora)
                } else {
                    Acao::Nenhuma
                }
            }
            (_, Some(Fase::AguardandoOk { desde })) => {
                // Salvaguarda: a tarefa de envio sempre conclui em ~OK_WAIT_MS; se algo der muito
                // errado (tarefa perdida), nao deixa o no preso em eleicao para sempre.
                let limite = self.tempos.ok_wait * 3 + Duration::from_millis(1000);
                if agora.duration_since(desde) > limite {
                    let eleicao = self.eleicao_atual.take();
                    self.fase = None;
                    self.anotar(
                        "reinicio_eleicao",
                        Campos {
                            eleicao,
                            detalhe: "espera do Ok expirou".into(),
                            ..Default::default()
                        },
                    );
                    self.iniciar_eleicao("espera do Ok expirou", agora)
                } else {
                    Acao::Nenhuma
                }
            }
            (_, None) => match self.lider {
                // Regra 8: no recem-iniciado (ou que perdeu o lider) abre eleicao.
                None => self.iniciar_eleicao("no iniciou sem lider conhecido", agora),
                Some(l) => {
                    let silencio = agora.duration_since(self.ultimo_batimento);
                    if silencio > self.tempos.leader_timeout {
                        // Regra 2: silencio NAO prova falha; e uma suspeita (deteccao por timeout).
                        self.contadores.suspeitas += 1;
                        self.anotar(
                            "suspeita",
                            Campos {
                                de: Some(l),
                                detalhe: format!(
                                    "lider {l} em silencio por {} ms",
                                    silencio.as_millis()
                                ),
                                ..Default::default()
                            },
                        );
                        self.iniciar_eleicao(&format!("suspeita de falha do lider {l}"), agora)
                    } else {
                        Acao::Nenhuma
                    }
                }
            },
        }
    }

    /// Registra o envio de Coordenador a cada alvo (chamado pela camada de rede).
    pub fn anotar_coordenador_enviado(
        &mut self,
        eleicao: &str,
        para: u32,
        entregue: bool,
        det: &str,
    ) {
        if entregue {
            self.contadores.coordenadores_enviados += 1;
        }
        self.anotar(
            if entregue {
                "coordenador_enviado"
            } else {
                "coordenador_nao_entregue"
            },
            Campos {
                para: Some(para),
                eleicao: Some(eleicao.to_string()),
                detalhe: det.to_string(),
                ..Default::default()
            },
        );
    }

    pub fn anotar_encerramento(&mut self) {
        self.anotar(
            "encerramento",
            Campos {
                detalhe: "sinal de parada recebido".into(),
                ..Default::default()
            },
        );
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tempos() -> Tempos {
        Tempos {
            heartbeat: Duration::from_millis(250),
            leader_timeout: Duration::from_millis(900),
            ok_wait: Duration::from_millis(400),
            coord_wait: Duration::from_millis(1500),
        }
    }

    fn no(id: u32, agora: Instant) -> EstadoNo {
        let pares = (1..=4).filter(|&p| p != id).collect();
        EstadoNo::novo(id, pares, tempos(), false, agora)
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn no_recem_iniciado_abre_eleicao_aos_maiores() {
        let t0 = Instant::now();
        let mut n2 = no(2, t0);
        match n2.tique(t0) {
            Acao::PerguntarMaiores { alvos, eleicao } => {
                assert_eq!(alvos, vec![3, 4]);
                assert_eq!(eleicao, "2-1");
            }
            a => panic!("acao inesperada {a:?}"),
        }
        assert!(n2.em_eleicao());
        assert_eq!(n2.papel, Papel::Candidato);
    }

    #[test]
    fn maior_vence_sem_perguntar() {
        let t0 = Instant::now();
        let mut n4 = no(4, t0);
        assert_eq!(
            n4.tique(t0),
            Acao::AnunciarCoordenador {
                eleicao: "4-1".into(),
                alvos: vec![1, 2, 3]
            }
        );
        assert_eq!(n4.lider, Some(4));
        assert_eq!(n4.papel, Papel::Lider);
    }

    #[test]
    fn sem_ok_vira_lider() {
        let t0 = Instant::now();
        let mut n3 = no(3, t0);
        let _ = n3.tique(t0);
        let acao = n3.concluir_espera_ok("3-1", &[(4, false, "timeout".into())], t0 + ms(400));
        assert_eq!(
            acao,
            Acao::AnunciarCoordenador {
                eleicao: "3-1".into(),
                alvos: vec![1, 2, 4]
            }
        );
        assert_eq!(n3.lider, Some(3));
    }

    #[test]
    fn com_ok_aguarda_coordenador_e_reinicia_se_nao_vier() {
        let t0 = Instant::now();
        let mut n2 = no(2, t0);
        let _ = n2.tique(t0);
        let a = n2.concluir_espera_ok(
            "2-1",
            &[(3, true, String::new()), (4, false, "x".into())],
            t0 + ms(400),
        );
        assert_eq!(a, Acao::Nenhuma);
        assert!(matches!(n2.fase, Some(Fase::AguardandoCoordenador { .. })));
        // antes do prazo: nada
        assert_eq!(n2.tique(t0 + ms(1500)), Acao::Nenhuma);
        // depois do prazo: nova eleicao 2-2
        match n2.tique(t0 + ms(2000)) {
            Acao::PerguntarMaiores { eleicao, .. } => assert_eq!(eleicao, "2-2"),
            a => panic!("acao inesperada {a:?}"),
        }
    }

    #[test]
    fn eleicao_de_menor_gera_ok_e_eleicao_propria() {
        let t0 = Instant::now();
        let mut n3 = no(3, t0);
        let (ok, acao) = n3.receber_eleicao(1, Some("1-1".into()), t0);
        assert!(ok);
        assert_eq!(
            acao,
            Acao::PerguntarMaiores {
                eleicao: "3-1".into(),
                alvos: vec![4]
            }
        );
        // segunda Eleicao durante a mesma disputa: responde Ok mas nao abre outra
        let (ok2, acao2) = n3.receber_eleicao(2, Some("2-1".into()), t0);
        assert!(ok2);
        assert_eq!(acao2, Acao::Nenhuma);
    }

    #[test]
    fn eleicao_de_maior_e_recusada() {
        let t0 = Instant::now();
        let mut n2 = no(2, t0);
        let (ok, _) = n2.receber_eleicao(3, None, t0);
        assert!(!ok);
    }

    #[test]
    fn coordenador_de_maior_e_adotado_e_encerra_eleicao() {
        let t0 = Instant::now();
        let mut n1 = no(1, t0);
        let _ = n1.tique(t0);
        assert!(n1.em_eleicao());
        assert_eq!(
            n1.receber_coordenador(4, Some("4-1".into()), t0),
            Acao::Nenhuma
        );
        assert_eq!(n1.lider, Some(4));
        assert!(!n1.em_eleicao());
        assert_eq!(n1.papel, Papel::Seguidor);
        // resultado atrasado da espera do Ok nao muda nada
        assert_eq!(
            n1.concluir_espera_ok("1-1", &[], t0 + ms(400)),
            Acao::Nenhuma
        );
        assert_eq!(n1.lider, Some(4));
    }

    #[test]
    fn coordenador_de_menor_e_contestado() {
        let t0 = Instant::now();
        let mut n4 = no(4, t0);
        let _ = n4.tique(t0); // 4 vira lider
        let acao = n4.receber_coordenador(3, Some("3-1".into()), t0);
        // 4 e o maior: contesta e vence de imediato
        assert_eq!(
            acao,
            Acao::AnunciarCoordenador {
                eleicao: "4-2".into(),
                alvos: vec![1, 2, 3]
            }
        );
        assert_eq!(n4.lider, Some(4));
    }

    #[test]
    fn silencio_do_lider_gera_suspeita_e_eleicao() {
        let t0 = Instant::now();
        let mut n2 = no(2, t0);
        n2.receber_coordenador(4, None, t0);
        assert_eq!(n2.tique(t0 + ms(800)), Acao::Nenhuma);
        n2.receber_batimento(4, t0 + ms(800));
        assert_eq!(n2.tique(t0 + ms(1600)), Acao::Nenhuma); // 800 ms de silencio < 900
        match n2.tique(t0 + ms(1750)) {
            Acao::PerguntarMaiores { alvos, .. } => assert_eq!(alvos, vec![3, 4]),
            a => panic!("acao inesperada {a:?}"),
        }
        assert_eq!(n2.contadores.suspeitas, 1);
    }

    #[test]
    fn lider_envia_batimentos_periodicos() {
        let t0 = Instant::now();
        let mut n4 = no(4, t0);
        let _ = n4.tique(t0);
        assert_eq!(
            n4.tique(t0 + ms(1)),
            Acao::EnviarBatimentos {
                alvos: vec![1, 2, 3]
            }
        );
        assert_eq!(n4.tique(t0 + ms(100)), Acao::Nenhuma);
        assert_eq!(
            n4.tique(t0 + ms(260)),
            Acao::EnviarBatimentos {
                alvos: vec![1, 2, 3]
            }
        );
    }

    #[test]
    fn apos_particao_converge_para_o_maior() {
        // 1 ficou isolado e se declarou lider; 4 seguiu lider dos demais.
        let t0 = Instant::now();
        let mut n1 = no(1, t0);
        let _ = n1.tique(t0);
        let _ = n1.concluir_espera_ok(
            "1-1",
            &[
                (2, false, "".into()),
                (3, false, "".into()),
                (4, false, "".into()),
            ],
            t0,
        );
        assert_eq!(n1.lider, Some(1));
        // rede volta: 1 recebe batimento do 4 -> adota 4
        n1.receber_batimento(4, t0 + ms(10));
        assert_eq!(n1.lider, Some(4));
        assert_eq!(n1.papel, Papel::Seguidor);
        // e o 4, ao receber batimento do 1 (menor), contesta e reafirma a lideranca
        let mut n4 = no(4, t0);
        let _ = n4.tique(t0);
        assert!(matches!(
            n4.receber_batimento(1, t0),
            Acao::AnunciarCoordenador { .. }
        ));
    }

    #[test]
    fn batimento_de_maior_que_lider_atual_e_adotado() {
        let t0 = Instant::now();
        let mut n2 = no(2, t0);
        n2.receber_coordenador(3, None, t0);
        n2.receber_batimento(4, t0);
        assert_eq!(n2.lider, Some(4));
        // batimento de 3 (menor que o lider 4, maior que eu) e ignorado
        n2.receber_batimento(3, t0);
        assert_eq!(n2.lider, Some(4));
    }
}
