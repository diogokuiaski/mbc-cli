use serde::{Deserialize, Serialize};

/// Modelo para resposta de ticker
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickerResponse {
    pub pair: String,
    pub high: String,
    pub low: String,
    pub vol: String,
    pub last: String,
    pub buy: String,
    pub sell: String,
    pub open: String,
    pub date: u64,
}

/// Modelo para informações de ordebook
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBook {
    pub timestamp: f64,
    pub bids: Vec<[String; 2]>,
    pub asks: Vec<[String; 2]>,
}

/// Modelo para transações
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub tid: u64,
    pub date: u64,
    #[serde(rename = "type")]
    pub trade_type: String,
    pub price: String,
    pub amount: String,
}

/// Modelo genérico de erro da API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorResponse {
    pub error: String,
    pub code: Option<String>,
}
