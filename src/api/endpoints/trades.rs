use crate::api::client::MercadoBitcoinClient;
use crate::api::models::Trade;
use crate::error::Result;

impl MercadoBitcoinClient {
    /// Obtém transações recentes de uma criptomoeda
    /// # Argumentos
    /// * `symbol` - Par de negociação (ex: BTC-BRL, ETH-BRL)
    /// * `tid` - ID da transação para filtro (opcional)
    ///
    /// # Exemplos
    /// ```
    /// let trades = client.get_trades("BTC-BRL", None).await?;
    /// for trade in trades {
    ///     println!("Trade: {} {} a {}", trade.amount, trade.trade_type, trade.price);
    /// }
    /// ```
    pub async fn get_trades(&self, symbol: &str, tid: Option<u64>) -> Result<Vec<Trade>> {
        let symbol = super::normalize_symbol(symbol)?;
        let endpoint = format!("/{symbol}/trades");
        let query = tid
            .map(|tid| vec![("tid", tid.to_string())])
            .unwrap_or_default();

        log::info!("Buscando transações para: {}", symbol);
        self.get_with_query(&endpoint, &query).await
    }

    /// Obtém transações recentes para Bitcoin (BTC)
    pub async fn get_btc_trades(&self) -> Result<Vec<Trade>> {
        self.get_trades("BTC-BRL", None).await
    }

    /// Obtém transações recentes para Ethereum (ETH)
    pub async fn get_eth_trades(&self) -> Result<Vec<Trade>> {
        self.get_trades("ETH-BRL", None).await
    }
}
