#![allow(dead_code)]

use alpacars::broker::client::BrokerClient;
use alpacars::data::historical::corporate_actions::CorporateActionsClient;
use alpacars::data::historical::crypto::CryptoHistoricalDataClient;
use alpacars::data::historical::event_contract::EventContractHistoricalDataClient;
use alpacars::data::historical::global_stock::GlobalStockHistoricalDataClient;
use alpacars::data::historical::index::IndexHistoricalDataClient;
use alpacars::data::historical::news::NewsClient;
use alpacars::data::historical::option::OptionHistoricalDataClient;
use alpacars::data::historical::screener::ScreenerClient;
use alpacars::data::historical::stock::StockHistoricalDataClient;
use alpacars::trading::client::TradingClient;

pub fn trading_client(base_url: &str) -> TradingClient {
    TradingClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn broker_client(base_url: &str) -> BrokerClient {
    BrokerClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn stock_client(base_url: &str) -> StockHistoricalDataClient {
    StockHistoricalDataClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn corporate_actions_client(base_url: &str) -> CorporateActionsClient {
    CorporateActionsClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn crypto_client(base_url: &str) -> CryptoHistoricalDataClient {
    CryptoHistoricalDataClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn news_client(base_url: &str) -> NewsClient {
    NewsClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn screener_client(base_url: &str) -> ScreenerClient {
    ScreenerClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn option_client(base_url: &str) -> OptionHistoricalDataClient {
    OptionHistoricalDataClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn event_contract_client(base_url: &str) -> EventContractHistoricalDataClient {
    EventContractHistoricalDataClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn global_stock_client(base_url: &str) -> GlobalStockHistoricalDataClient {
    GlobalStockHistoricalDataClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

pub fn index_client(base_url: &str) -> IndexHistoricalDataClient {
    IndexHistoricalDataClient::new_with_url("test-key", "test-secret", base_url).unwrap()
}

/// The path and the query, sorted by key, of every request the server got.
pub async fn requests(server: &wiremock::MockServer) -> Vec<(String, Vec<(String, String)>)> {
    let received = server.received_requests().await.unwrap();
    received
        .iter()
        .map(|r| {
            assert_eq!(r.method.as_str(), "GET");
            let mut query: Vec<_> = r.url.query_pairs().into_owned().collect();
            query.sort();
            (r.url.path().to_string(), query)
        })
        .collect()
}

pub fn pairs(query: &[(&str, &str)]) -> Vec<(String, String)> {
    query
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}
