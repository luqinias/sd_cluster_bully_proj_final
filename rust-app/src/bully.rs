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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fase {
    AguardandoOk { desde: Instant },
    AguardandoCoordenador { desde: Instant },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Acao {
    Nenhuma,
    PerguntarMaiores { eleicao: String, alvos: Vec<u32> },
    AnunciarCoordenador { eleicao: String, alvos: Vec<u32> },
    EnviarBatimentos { alvos: Vec<u32> },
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

    fn vencer(&mut self, eleicao: String, motivo: &str, agora: Instant) -> Acao {
        self.lider = Some(self.id);
        self.papel = Papel::Lider;
        self.fase = None;
        self.eleicao_atual = None;
        self.contadores.vitorias += 1;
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
        if self.eleicao_atual.as_deref() != Some(eleicao)
            || !matches!(self.fase, Some(Fase::AguardandoOk { .. }))
        {
            return Acao::Nenhuma;
        }
        let respondentes: Vec<u32> = resultados.iter().filter(|r| r.1).map(|r| r.0).collect();
        if respondentes.is_empty() {
            self.vencer(eleicao.to_string(), "nenhum maior respondeu Ok", agora)
        } else {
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
            self.contestar(de, agora)
        }
    }

    pub fn receber_batimento(&mut self, de: u32, agora: Instant) -> Acao {
        self.contadores.batimentos_recebidos += 1;
        if self.lider == Some(de) {
            self.ultimo_batimento = agora;
            return Acao::Nenhuma;
        }
        if de > self.id {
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
            return;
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
                None => self.iniciar_eleicao("no iniciou sem lider conhecido", agora),
                Some(l) => {
                    let silencio = agora.duration_since(self.ultimo_batimento);
                    if silencio > self.tempos.leader_timeout {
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
        assert_eq!(n2.tique(t0 + ms(1500)), Acao::Nenhuma);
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
        let _ = n4.tique(t0);
        let acao = n4.receber_coordenador(3, Some("3-1".into()), t0);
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
        assert_eq!(n2.tique(t0 + ms(1600)), Acao::Nenhuma);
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
        n1.receber_batimento(4, t0 + ms(10));
        assert_eq!(n1.lider, Some(4));
        assert_eq!(n1.papel, Papel::Seguidor);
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
        n2.receber_batimento(3, t0);
        assert_eq!(n2.lider, Some(4));
    }
}
