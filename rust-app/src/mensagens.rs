use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mensagem {
    pub de: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eleicao: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RespostaOk {
    pub tipo: String,
    pub de: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eleicao: Option<String>,
}
