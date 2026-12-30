use crate::api::client::MercadoBitcoinClient;
use crate::api::models::TickerResponse;
use crate::error::{MbcError, Result};

impl MercadoBitcoinClient {
    /// Obtém informações de ticker de uma criptomoeda
    ///
    /// # Exemplos
    /// ```
    /// let ticker = client.get_ticker("BTC-BRL").await?;
    /// println!("Preço BTC: {}", ticker.last);
    /// ```
    pub async fn get_ticker(&self, symbol: &str) -> Result<TickerResponse> {
        let symbol = super::normalize_symbol(symbol)?;
        log::info!("Buscando ticker para: {}", symbol);

        let tickers: Vec<TickerResponse> = self
            .get_with_query("/tickers", &[("symbols", symbol.as_str())])
            .await?;

        tickers
            .into_iter()
            .next()
            .ok_or_else(|| MbcError::InvalidData(format!("No ticker returned for symbol {symbol}")))
    }

    /// Obtém ticker para Bitcoin (BTC)
    pub async fn get_btc_ticker(&self) -> Result<TickerResponse> {
        self.get_ticker("BTC-BRL").await
    }

    /// Obtém ticker para Ethereum (ETH)
    pub async fn get_eth_ticker(&self) -> Result<TickerResponse> {
        self.get_ticker("ETH-BRL").await
    }
}
