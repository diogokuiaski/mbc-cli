use crate::api::client::MercadoBitcoinClient;
use crate::api::models::OrderBook;
use crate::error::Result;

impl MercadoBitcoinClient {
    /// Obtém o orderbook (livro de ofertas) de uma criptomoeda
    ///
    /// # Exemplos
    /// ```
    /// let orderbook = client.get_orderbook("BTC-BRL").await?;
    /// println!("Maiores ofertas de compra: {:?}", orderbook.bids);
    /// ```
    pub async fn get_orderbook(&self, symbol: &str) -> Result<OrderBook> {
        let symbol = super::normalize_symbol(symbol)?;
        let endpoint = format!("/{symbol}/orderbook");
        log::info!("Buscando orderbook para: {}", symbol);
        self.get(&endpoint).await
    }

    /// Obtém orderbook para Bitcoin (BTC)
    pub async fn get_btc_orderbook(&self) -> Result<OrderBook> {
        self.get_orderbook("BTC-BRL").await
    }

    /// Obtém orderbook para Ethereum (ETH)
    pub async fn get_eth_orderbook(&self) -> Result<OrderBook> {
        self.get_orderbook("ETH-BRL").await
    }
}
