//! No do cluster com eleicao de lider Bully.
//!
//! Cada no e UM PROCESSO em seu proprio conteiner (rust-1 .. rust-N). Os nos nao compartilham
//! memoria nem arquivos: conversam apenas por HTTP na rede interna do Compose, pelo nome do servico.
//!
//! Rotas publicas (via Nginx):
//!   GET  /health                 200 enquanto o processo esta vivo
//!   GET  /estado                 JSON: lider conhecido, eleicao em curso, papel, contadores
//!   GET  /registro?limite=N      ultimos N eventos do protocolo (JSON)
//!   GET  /                       texto com o id do no e as rotas
//! Rotas internas do protocolo (bloqueadas no Nginx; so a rede interna as alcanca):
//!   POST /interno/batimento      Batimento do lider
//!   POST /interno/eleicao        Eleicao; a resposta 200 e o "Ok" do Bully
//!   POST /interno/coordenador    Coordenador (anuncio do novo lider)
//!
//! Concorrencia: o estado do no fica em `Mutex<EstadoNo>` dentro de um `Arc`. Handlers HTTP e o
//! laco de supervisao travam o Mutex por um instante, chamam a maquina de estados (bully.rs), que
//! devolve uma `Acao`, soltam a trava e so entao fazem os envios HTTP em tarefas separadas. A trava
//! nunca atravessa um `.await`, entao nao ha deadlock nem estado lido pela metade.
//!
//! Modos de linha de comando (usados pelo Docker e pelos scripts):
//!   bully-node --healthcheck     GET 127.0.0.1:$PORT/health; sai com 0 (ok) ou 1 (falha)
//!   bully-node --estado          imprime GET 127.0.0.1:$PORT/estado (util com o no isolado)

mod bully;
mod config;
mod mensagens;
mod registro;

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use bully::{Acao, EstadoNo, Tempos};
use config::Config;
use mensagens::{Mensagem, RespostaOk};
use serde::Deserialize;
use std::{
    io::{Read, Write},
    net::TcpStream,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::task::JoinSet;

/// Periodo do laco de supervisao (verifica tempos-limite e envia batimentos).
const TIQUE: Duration = Duration::from_millis(50);

struct App {
    cfg: Config,
    /// Estado do no: SEMPRE acessado com a trava, e nunca atravessando um .await.
    estado: Mutex<EstadoNo>,
    http: reqwest::Client,
}

type Compartilhado = Arc<App>;

impl App {
    fn url(&self, par: u32, rota: &str) -> Option<String> {
        self.cfg
            .pares
            .get(&par)
            .map(|end| format!("http://{end}{rota}"))
    }

    /// Executa fora da trava o que a maquina de estados decidiu.
    fn executar(self: &Arc<Self>, acao: Acao) {
        match acao {
            Acao::Nenhuma => {}
            Acao::EnviarBatimentos { alvos } => {
                for p in alvos {
                    let app = Arc::clone(self);
                    tokio::spawn(async move { app.enviar_batimento(p).await });
                }
            }
            Acao::PerguntarMaiores { eleicao, alvos } => {
                let app = Arc::clone(self);
                tokio::spawn(async move { app.perguntar_maiores(eleicao, alvos).await });
            }
            Acao::AnunciarCoordenador { eleicao, alvos } => {
                for p in alvos {
                    let app = Arc::clone(self);
                    let eleicao = eleicao.clone();
                    tokio::spawn(async move { app.enviar_coordenador(eleicao, p).await });
                }
            }
        }
    }

    async fn post(
        &self,
        par: u32,
        rota: &str,
        msg: &Mensagem,
        limite: Duration,
    ) -> Result<reqwest::Response, String> {
        let url = self
            .url(par, rota)
            .ok_or_else(|| format!("par {par} desconhecido"))?;
        self.http
            .post(url)
            .timeout(limite)
            .json(msg)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    format!("tempo-limite de {} ms", limite.as_millis())
                } else if e.is_connect() {
                    "falha de conexao (no parado ou isolado)".to_string()
                } else {
                    format!("erro: {e}")
                }
            })
    }

    async fn enviar_batimento(&self, par: u32) {
        let msg = Mensagem {
            de: self.cfg.id,
            eleicao: None,
        };
        // Falhas de batimento nao sao registradas: quem detecta a falha e o RECEPTOR, pelo silencio.
        let _ = self
            .post(
                par,
                "/interno/batimento",
                &msg,
                self.cfg.heartbeat.max(Duration::from_millis(200)),
            )
            .await;
    }

    /// Envia Eleicao a todos os maiores em paralelo e espera o Ok de cada um ate OK_WAIT_MS.
    async fn perguntar_maiores(self: Arc<Self>, eleicao: String, alvos: Vec<u32>) {
        let mut tarefas = JoinSet::new();
        for p in alvos {
            let app = Arc::clone(&self);
            let msg = Mensagem {
                de: self.cfg.id,
                eleicao: Some(eleicao.clone()),
            };
            tarefas.spawn(async move {
                let r = app.post(p, "/interno/eleicao", &msg, app.cfg.ok_wait).await;
                match r {
                    Ok(resp) if resp.status() == StatusCode::OK => {
                        match resp.json::<RespostaOk>().await {
                            Ok(ok) if ok.tipo == "ok" => (p, true, String::new()),
                            _ => (p, false, "resposta invalida".to_string()),
                        }
                    }
                    Ok(resp) => (p, false, format!("status {}", resp.status().as_u16())),
                    Err(e) => (p, false, e),
                }
            });
        }
        let mut resultados = Vec::new();
        while let Some(r) = tarefas.join_next().await {
            if let Ok(r) = r {
                resultados.push(r);
            }
        }
        resultados.sort_by_key(|r| r.0);
        let acao = {
            let mut st = self.estado.lock().unwrap();
            st.concluir_espera_ok(&eleicao, &resultados, Instant::now())
        };
        self.executar(acao);
    }

    async fn enviar_coordenador(&self, eleicao: String, par: u32) {
        let msg = Mensagem {
            de: self.cfg.id,
            eleicao: Some(eleicao.clone()),
        };
        let r = self
            .post(par, "/interno/coordenador", &msg, self.cfg.ok_wait)
            .await;
        let (entregue, det) = match r {
            Ok(resp) if resp.status().is_success() => (true, String::new()),
            Ok(resp) => (false, format!("status {}", resp.status().as_u16())),
            Err(e) => (false, e),
        };
        self.estado
            .lock()
            .unwrap()
            .anotar_coordenador_enviado(&eleicao, par, entregue, &det);
    }
}

// ----------------------------------------------------------------- rotas publicas

async fn health() -> &'static str {
    "ok\n"
}

async fn raiz(State(app): State<Compartilhado>) -> String {
    format!(
        "no {} (Bully). Rotas: GET /health, GET /estado, GET /registro?limite=N\n",
        app.cfg.id
    )
}

async fn estado_rota(State(app): State<Compartilhado>) -> Response {
    let st = app.estado.lock().unwrap();
    let agora = Instant::now();
    let corpo = serde_json::json!({
        "id": st.id,
        "lider": st.lider,
        "eleicao_em_curso": st.em_eleicao(),
        "papel": st.papel,
        "eleicao_atual": st.eleicao_atual,
        "ms_desde_ultimo_batimento": agora.duration_since(st.ultimo_batimento).as_millis() as u64,
        "uptime_ms": agora.duration_since(st.iniciado).as_millis() as u64,
        "ts_ms": registro::agora_ms() as u64,
        "contadores": st.contadores,
        "config": {
            "heartbeat_ms": app.cfg.heartbeat.as_millis() as u64,
            "leader_timeout_ms": app.cfg.leader_timeout.as_millis() as u64,
            "ok_wait_ms": app.cfg.ok_wait.as_millis() as u64,
            "coord_wait_ms": app.cfg.coord_wait.as_millis() as u64,
            "pares": st.pares,
        }
    });
    let mut resp = Json(corpo).into_response();
    resp.headers_mut().insert("x-node-id", st.id.into());
    resp
}

#[derive(Deserialize)]
struct ParamRegistro {
    limite: Option<usize>,
}

async fn registro_rota(
    State(app): State<Compartilhado>,
    Query(q): Query<ParamRegistro>,
) -> Response {
    let n = q.limite.unwrap_or(100).min(1000);
    let st = app.estado.lock().unwrap();
    Json(serde_json::json!({ "id": st.id, "eventos": st.registro.ultimos(n) })).into_response()
}

// ----------------------------------------------------------------- rotas internas

async fn interno_batimento(
    State(app): State<Compartilhado>,
    Json(m): Json<Mensagem>,
) -> StatusCode {
    let acao = app
        .estado
        .lock()
        .unwrap()
        .receber_batimento(m.de, Instant::now());
    app.executar(acao);
    StatusCode::NO_CONTENT
}

async fn interno_eleicao(State(app): State<Compartilhado>, Json(m): Json<Mensagem>) -> Response {
    let (responde_ok, acao) =
        app.estado
            .lock()
            .unwrap()
            .receber_eleicao(m.de, m.eleicao.clone(), Instant::now());
    app.executar(acao);
    if responde_ok {
        Json(RespostaOk {
            tipo: "ok".into(),
            de: app.cfg.id,
            eleicao: m.eleicao,
        })
        .into_response()
    } else {
        (
            StatusCode::CONFLICT,
            "Eleicao so deve ser enviada a nos maiores\n",
        )
            .into_response()
    }
}

async fn interno_coordenador(
    State(app): State<Compartilhado>,
    Json(m): Json<Mensagem>,
) -> StatusCode {
    let acao = app
        .estado
        .lock()
        .unwrap()
        .receber_coordenador(m.de, m.eleicao, Instant::now());
    app.executar(acao);
    StatusCode::NO_CONTENT
}

// ----------------------------------------------------------------- laco de supervisao

async fn supervisao(app: Compartilhado) {
    tokio::time::sleep(app.cfg.startup_delay).await;
    let mut intervalo = tokio::time::interval(TIQUE);
    intervalo.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        intervalo.tick().await;
        let acao = app.estado.lock().unwrap().tique(Instant::now());
        app.executar(acao);
    }
}

// ----------------------------------------------------------------- modos de linha de comando

fn get_local(rota: &str) -> Result<(u16, String), String> {
    let porta = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(8080);
    let mut s = TcpStream::connect(("127.0.0.1", porta)).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_secs(2))).ok();
    write!(
        s,
        "GET {rota} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .map_err(|e| e.to_string())?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).map_err(|e| e.to_string())?;
    let status = buf
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    let corpo = buf
        .split_once("\r\n\r\n")
        .map(|(_, c)| c.to_string())
        .unwrap_or_default();
    Ok((status, corpo))
}

async fn sinal_de_parada() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--healthcheck") {
        let ok = matches!(get_local("/health"), Ok((200, _)));
        std::process::exit(if ok { 0 } else { 1 });
    }
    if args.iter().any(|a| a == "--estado") {
        match get_local("/estado") {
            Ok((_, corpo)) => {
                println!("{corpo}");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("erro: {e}");
                std::process::exit(1);
            }
        }
    }

    let cfg = match Config::do_ambiente() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("configuracao invalida: {e}");
            std::process::exit(2);
        }
    };
    let tempos = Tempos {
        heartbeat: cfg.heartbeat,
        leader_timeout: cfg.leader_timeout,
        ok_wait: cfg.ok_wait,
        coord_wait: cfg.coord_wait,
    };
    let estado = EstadoNo::novo(
        cfg.id,
        cfg.pares.keys().copied().collect(),
        tempos,
        true,
        Instant::now(),
    );
    let http = reqwest::Client::builder()
        .connect_timeout(cfg.ok_wait)
        .pool_idle_timeout(Duration::from_secs(5))
        .build()
        .expect("cliente HTTP");
    let porta = cfg.porta;
    let app: Compartilhado = Arc::new(App {
        cfg,
        estado: Mutex::new(estado),
        http,
    });

    let rotas = Router::new()
        .route("/", get(raiz))
        .route("/health", get(health))
        .route("/estado", get(estado_rota))
        .route("/registro", get(registro_rota))
        .route("/interno/batimento", post(interno_batimento))
        .route("/interno/eleicao", post(interno_eleicao))
        .route("/interno/coordenador", post(interno_coordenador))
        .with_state(Arc::clone(&app));

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", porta))
        .await
        .unwrap_or_else(|e| panic!("nao foi possivel abrir a porta {porta}: {e}"));

    tokio::spawn(supervisao(Arc::clone(&app)));

    // Ao receber SIGTERM/SIGINT (docker stop), registra e encerra na hora: sem isso, o processo
    // PID 1 do conteiner ignoraria o sinal e o docker esperaria 10 s para mata-lo.
    tokio::select! {
        r = axum::serve(listener, rotas) => {
            if let Err(e) = r { eprintln!("servidor HTTP encerrou com erro: {e}"); }
        }
        _ = sinal_de_parada() => {
            app.estado.lock().unwrap().anotar_encerramento();
        }
    }
    std::process::exit(0);
}
