use crate::config::Config;
use crate::error::{MbcError, Result};
use reqwest::Client;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    expires_in: u64,
}

struct CachedAccessToken {
    value: String,
    expires_at: Instant,
}

pub struct MercadoBitcoinClient {
    http_client: Client,
    config: Config,
    access_token: Mutex<Option<CachedAccessToken>>,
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
            access_token: Mutex::new(None),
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

        let mut request = self.http_client.get(&url).query(query);
        if let Some(access_token) = self.access_token().await? {
            request = request.bearer_auth(access_token);
        }
        let response = request.send().await.map_err(MbcError::RequestError)?;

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

        let mut request = self.http_client.post(&url).json(body);
        if let Some(access_token) = self.access_token().await? {
            request = request.bearer_auth(access_token);
        }
        let response = request.send().await.map_err(MbcError::RequestError)?;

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

    async fn access_token(&self) -> Result<Option<String>> {
        let (Some(client_id), Some(client_secret)) =
            (&self.config.api_key, &self.config.api_secret)
        else {
            return Ok(None);
        };

        let mut cached_token = self.access_token.lock().await;
        if let Some(token) = cached_token.as_ref() {
            if token.expires_at > Instant::now() {
                return Ok(Some(token.value.clone()));
            }
        }

        let mut token_url = reqwest::Url::parse(&self.config.base_url).map_err(|error| {
            MbcError::ConfigError(format!("Invalid API base URL for OAuth: {error}"))
        })?;
        token_url.set_path("/oauth2/token");
        token_url.set_query(None);
        token_url.set_fragment(None);

        log::debug!("Requesting Mercado Bitcoin OAuth access token");
        let response = self
            .http_client
            .post(token_url)
            .form(&[
                ("grant_type", "client_credentials"),
                ("scope", "global"),
                ("client_id", client_id.as_str()),
                ("client_secret", client_secret.as_str()),
            ])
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

        let token = response
            .json::<OAuthTokenResponse>()
            .await
            .map_err(MbcError::RequestError)?;
        if token.access_token.is_empty() {
            return Err(MbcError::InvalidData(
                "OAuth response contained an empty access token".to_string(),
            ));
        }

        let expires_at = Instant::now()
            .checked_add(Duration::from_secs(token.expires_in.saturating_sub(30)))
            .ok_or_else(|| MbcError::InvalidData("OAuth token expiry is too large".to_string()))?;
        let access_token = token.access_token;
        *cached_token = Some(CachedAccessToken {
            value: access_token.clone(),
            expires_at,
        });

        Ok(Some(access_token))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, TcpStream};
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
            api_secret: None,
        })
        .unwrap();

        (client, server)
    }

    async fn read_request(stream: &mut TcpStream) -> String {
        let mut request = Vec::new();
        let mut buffer = [0; 1024];
        let mut header_end = None;
        let mut content_length = 0;

        loop {
            let read = stream.read(&mut buffer).await.unwrap();
            if read == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..read]);

            if header_end.is_none() {
                if let Some(position) = request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    let headers = String::from_utf8_lossy(&request[..position]);
                    content_length = headers
                        .lines()
                        .filter_map(|line| line.split_once(':'))
                        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                        .and_then(|(_, value)| value.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    header_end = Some(position + 4);
                }
            }

            if let Some(header_end) = header_end {
                if request.len() >= header_end + content_length {
                    break;
                }
            }
        }

        String::from_utf8_lossy(&request).into_owned()
    }

    async fn authenticated_mock_client() -> (MercadoBitcoinClient, JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();

        let server = tokio::spawn(async move {
            let mut requests = Vec::new();
            for index in 0..3 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let request = read_request(&mut stream).await;
                let body = if index == 0 {
                    r#"{"access_token":"test-access-token","expires_in":3600}"#
                } else {
                    r#"[{"pair":"BTC-BRL","high":"145","low":"143","vol":"1","last":"144","buy":"143","sell":"145","open":"143","date":1636107279}]"#
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
                requests.push(request);
            }
            requests
        });

        let client = MercadoBitcoinClient::new(Config {
            base_url: format!("http://{address}/api/v4"),
            timeout_seconds: 5,
            api_key: Some("test-client-id".to_string()),
            api_secret: Some("test-client-secret".to_string()),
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

    #[tokio::test]
    async fn api_credentials_fetch_and_cache_bearer_token() {
        let (client, server) = authenticated_mock_client().await;

        client.get_ticker("BTC-BRL").await.unwrap();
        client.get_ticker("BTC-BRL").await.unwrap();

        let requests = server.await.unwrap();
        assert!(requests[0].starts_with("POST /oauth2/token HTTP/1.1"));
        assert!(requests[0]
            .to_ascii_lowercase()
            .contains("content-type: application/x-www-form-urlencoded"));
        let token_form = requests[0].split("\r\n\r\n").nth(1).unwrap();
        assert!(token_form.contains("grant_type=client_credentials"));
        assert!(token_form.contains("scope=global"));
        assert!(token_form.contains("client_id=test-client-id"));
        assert!(token_form.contains("client_secret=test-client-secret"));

        for request in &requests[1..] {
            assert!(request.starts_with("GET /api/v4/tickers?symbols=BTC-BRL HTTP/1.1"));
            assert!(request
                .lines()
                .any(|line| line.eq_ignore_ascii_case("authorization: bearer test-access-token")));
        }
    }
}
