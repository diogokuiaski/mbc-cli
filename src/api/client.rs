use crate::config::Config;
use crate::error::{MbcError, Result};
use reqwest::Client;
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;

pub struct MercadoBitcoinClient {
    http_client: Client,
    config: Config,
}

impl MercadoBitcoinClient {
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;

        let http_client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(MbcError::RequestError)?;

        Ok(Self {
            http_client,
            config,
        })
    }

    /// Faz uma requisição GET para a API
    pub async fn get<T: DeserializeOwned>(&self, endpoint: &str) -> Result<T> {
        self.get_with_query(endpoint, &[] as &[(&str, &str)]).await
    }

    pub(crate) async fn get_with_query<T, Q>(&self, endpoint: &str, query: &Q) -> Result<T>
    where
        T: DeserializeOwned,
        Q: Serialize + ?Sized,
    {
        let url = format!("{}{}", self.config.base_url, endpoint);

        log::debug!("GET request to: {}", url);

        let response = self
            .http_client
            .get(&url)
            .query(query)
            .send()
            .await
            .map_err(MbcError::RequestError)?;

        let status = response.status();

        if !status.is_success() {
            let message = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(MbcError::ApiError {
                status_code: status.as_u16(),
                message,
            });
        }

        let data = response.json::<T>().await.map_err(MbcError::RequestError)?;

        Ok(data)
    }

    /// Faz uma requisição POST para a API
    pub async fn post<T: serde::de::DeserializeOwned, B: serde::Serialize>(
        &self,
        endpoint: &str,
        body: &B,
    ) -> Result<T> {
        let url = format!("{}{}", self.config.base_url, endpoint);

        log::debug!("POST request to: {}", url);

        let response = self
            .http_client
            .post(&url)
            .json(body)
            .send()
            .await
            .map_err(MbcError::RequestError)?;

        let status = response.status();

        if !status.is_success() {
            let message = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(MbcError::ApiError {
                status_code: status.as_u16(),
                message,
            });
        }

        let data = response.json::<T>().await.map_err(MbcError::RequestError)?;

        Ok(data)
    }

    /// Retorna a URL base da API
    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::task::JoinHandle;

    async fn mock_client(body: &'static str) -> (MercadoBitcoinClient, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();

        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 1024];

            loop {
                let read = stream.read(&mut buffer).await.unwrap();
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
                if request.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }

            let request_line = String::from_utf8_lossy(&request)
                .lines()
                .next()
                .unwrap()
                .to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).await.unwrap();
            request_line
        });

        let client = MercadoBitcoinClient::new(Config {
            base_url: format!("http://{address}"),
            timeout_seconds: 5,
            api_key: None,
        })
        .unwrap();

        (client, server)
    }

    #[tokio::test]
    async fn ticker_uses_symbols_query_and_parses_response_array() {
        let body = r#"[{"pair":"BTC-BRL","high":"145","low":"143","vol":"1","last":"144","buy":"143","sell":"145","open":"143","date":1636107279}]"#;
        let (client, server) = mock_client(body).await;

        let ticker = client.get_ticker("btc-brl").await.unwrap();

        assert_eq!(ticker.pair, "BTC-BRL");
        assert_eq!(ticker.last, "144");
        assert_eq!(
            server.await.unwrap(),
            "GET /tickers?symbols=BTC-BRL HTTP/1.1"
        );
    }

    #[tokio::test]
    async fn orderbook_parses_numeric_timestamp() {
        let body = r#"{"timestamp":1636107279.25,"bids":[["143","1"]],"asks":[["145","2"]]}"#;
        let (client, server) = mock_client(body).await;

        let orderbook = client.get_orderbook("BTC-BRL").await.unwrap();

        assert_eq!(orderbook.timestamp, 1636107279.25);
        assert_eq!(server.await.unwrap(), "GET /BTC-BRL/orderbook HTTP/1.1");
    }

    #[tokio::test]
    async fn trades_uses_tid_query_and_parses_response_array() {
        let body = r#"[{"amount":"1","date":1629989121,"price":"15000","tid":2,"type":"sell"}]"#;
        let (client, server) = mock_client(body).await;

        let trades = client.get_trades("BTC-BRL", Some(10)).await.unwrap();

        assert_eq!(trades.len(), 1);
        assert_eq!(trades[0].tid, 2);
        assert_eq!(trades[0].trade_type, "sell");
        assert_eq!(server.await.unwrap(), "GET /BTC-BRL/trades?tid=10 HTTP/1.1");
    }

    #[tokio::test]
    async fn ticker_rejects_empty_response() {
        let (client, _server) = mock_client("[]").await;

        assert!(client.get_ticker("BTC-BRL").await.is_err());
    }
}
