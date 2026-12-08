//! Mensagens do protocolo Bully trocadas por HTTP (corpo JSON).
//!
//!   Batimento    POST /interno/batimento    {"de":4}                   -> 204
//!   Eleicao      POST /interno/eleicao      {"de":2,"eleicao":"2-1"}   -> 200 Ok (abaixo)
//!   Coordenador  POST /interno/coordenador  {"de":4,"eleicao":"4-1"}   -> 204
//!
//! O "Ok" do Bully e a propria resposta HTTP 200 a uma Eleicao: so responde quem esta vivo
//! (e, por construcao, e maior que o remetente). A espera do Ok e o tempo-limite dessa requisicao.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mensagem {
    /// numero do no remetente
    pub de: u32,
    /// identificador da eleicao ("<no que abriu>-<sequencia>"), usado para rastrear a linha do tempo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eleicao: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RespostaOk {
    /// sempre "ok"
    pub tipo: String,
    /// quem respondeu
    pub de: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eleicao: Option<String>,
}
