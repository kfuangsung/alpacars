use super::paging::{get_all, get_latest, limit_or_max};
use crate::common::client::{base_url, RestClient};
use crate::common::enums::Sort;
use crate::data::enums::{EventContractStatus, TimeFrame};
use crate::data::models::{
    EventContractBar, EventContractContractsPage, EventContractEventsPage, EventContractQuote,
    EventContractSeriesPage, EventContractSnapshot, EventContractTrade,
};
use crate::error::AlpacaError;
use jiff::Timestamp;
use serde::Serialize;
use std::collections::HashMap;

/// The only exchange Alpaca supports for event contracts so far.
pub const KALSHI: &str = "kalshi";

/// Filters for the series list. Every filter is optional, and they combine with AND.
#[derive(Debug, Clone, Default, Serialize)]
pub struct EventContractSeriesRequest {
    pub exchanges: Vec<String>,
    pub symbols: Vec<String>,
    pub categories: Vec<String>,
    /// Series with at least one of these tags. Exact and case-sensitive.
    pub tags: Vec<String>,
    /// Page size, 1 to 5000; 100 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

/// Filters for the events list. Every filter is optional.
#[derive(Debug, Clone, Default, Serialize)]
pub struct EventContractEventsRequest {
    pub exchanges: Vec<String>,
    pub symbols: Vec<String>,
    pub series_symbols: Vec<String>,
    /// Categories of the parent series.
    pub categories: Vec<String>,
    /// `Some(true)`: only events with at least one active contract.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_open_contracts: Option<bool>,
    /// `Some(true)`: return each event's contracts with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_contracts: Option<bool>,
    /// Page size, 1 to 5000; 100 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

/// Filters for the contracts list. Every filter is optional.
#[derive(Debug, Clone, Default, Serialize)]
pub struct EventContractContractsRequest {
    pub exchanges: Vec<String>,
    pub symbols: Vec<String>,
    pub status: Vec<EventContractStatus>,
    pub event_symbols: Vec<String>,
    pub series_symbols: Vec<String>,
    pub categories: Vec<String>,
    /// Only contracts settled after this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_ts_after: Option<Timestamp>,
    /// Page size, 1 to 5000; 100 by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

/// Historical event contract bars. Build it with [`new`](Self::new), then set the optional
/// fields.
#[derive(Debug, Clone, Serialize)]
pub struct EventContractBarsRequest {
    /// At most 1000.
    pub symbols: Vec<String>,
    pub exchange: String,
    pub timeframe: TimeFrame,
    /// Inclusive.
    pub start: Timestamp,
    /// Inclusive. Defaults to now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    /// Page size; every page is fetched regardless.
    #[serde(serialize_with = "limit_or_max")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
}

impl EventContractBarsRequest {
    /// Bars from `start` until now on [`KALSHI`].
    pub fn new(
        symbols: impl IntoIterator<Item = impl Into<String>>,
        timeframe: TimeFrame,
        start: Timestamp,
    ) -> Self {
        Self {
            symbols: symbols.into_iter().map(Into::into).collect(),
            exchange: KALSHI.to_string(),
            timeframe,
            start,
            end: None,
            limit: None,
            sort: None,
        }
    }
}

/// Historical event contract quotes or trades. Build it with [`new`](Self::new), then set the
/// optional fields.
#[derive(Debug, Clone, Serialize)]
pub struct EventContractTicksRequest {
    /// At most 1000.
    pub symbols: Vec<String>,
    pub exchange: String,
    /// Inclusive.
    pub start: Timestamp,
    /// Inclusive. Defaults to now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    /// Page size; every page is fetched regardless.
    #[serde(serialize_with = "limit_or_max")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
}

impl EventContractTicksRequest {
    /// Quotes or trades from `start` until now on [`KALSHI`].
    pub fn new(symbols: impl IntoIterator<Item = impl Into<String>>, start: Timestamp) -> Self {
        Self {
            symbols: symbols.into_iter().map(Into::into).collect(),
            exchange: KALSHI.to_string(),
            start,
            end: None,
            limit: None,
            sort: None,
        }
    }
}

/// The contracts to get the latest data or snapshots of.
#[derive(Debug, Clone, Serialize)]
pub struct EventContractLatestRequest {
    /// At most 1000.
    pub symbols: Vec<String>,
    pub exchange: String,
}

impl EventContractLatestRequest {
    /// Contracts on [`KALSHI`].
    pub fn new(symbols: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            symbols: symbols.into_iter().map(Into::into).collect(),
            exchange: KALSHI.to_string(),
        }
    }
}

/// Async client for Alpaca event contract (prediction market) data: the series, events and
/// contracts, and their bars, quotes, trades and snapshots.
///
/// To trade them, see
/// [`OrderRequest::event_outcome`](crate::trading::requests::OrderRequest::event_outcome).
#[derive(Clone)]
pub struct EventContractHistoricalDataClient {
    client: RestClient,
}

impl EventContractHistoricalDataClient {
    pub fn new(api_key: &str, secret_key: &str, sandbox: bool) -> Result<Self, AlpacaError> {
        let url = if sandbox {
            base_url::DATA_SANDBOX
        } else {
            base_url::DATA
        };
        Self::new_with_url(api_key, secret_key, url)
    }

    /// Create a client pointed at a custom base URL (for testing / mocking).
    #[doc(hidden)]
    pub fn new_with_url(
        api_key: &str,
        secret_key: &str,
        base_url: &str,
    ) -> Result<Self, AlpacaError> {
        Ok(Self {
            client: RestClient::new(
                Some(api_key.to_string()),
                Some(secret_key.to_string()),
                None,
                base_url.to_string(),
                "v1".to_string(),
                false,
            )?,
        })
    }

    /// One page of series.
    pub async fn get_event_contract_series(
        &self,
        filter: Option<&EventContractSeriesRequest>,
    ) -> Result<EventContractSeriesPage, AlpacaError> {
        self.client.get("/event_contracts/series", filter).await
    }

    /// One page of events.
    pub async fn get_event_contract_events(
        &self,
        filter: Option<&EventContractEventsRequest>,
    ) -> Result<EventContractEventsPage, AlpacaError> {
        self.client.get("/event_contracts/events", filter).await
    }

    /// One page of contracts.
    pub async fn get_event_contracts(
        &self,
        filter: Option<&EventContractContractsRequest>,
    ) -> Result<EventContractContractsPage, AlpacaError> {
        self.client.get("/event_contracts/contracts", filter).await
    }

    /// Every series category, with the tags used in it. An empty `exchanges` means all of them.
    pub async fn get_event_contract_categories(
        &self,
        exchanges: &[&str],
    ) -> Result<HashMap<String, Vec<String>>, AlpacaError> {
        #[derive(Serialize)]
        struct Params<'a> {
            exchanges: &'a [&'a str],
        }
        self.client
            .get("/event_contracts/categories", Some(&Params { exchanges }))
            .await
    }

    /// Historical bars by contract (auto-paginated).
    pub async fn get_event_contract_bars(
        &self,
        req: &EventContractBarsRequest,
    ) -> Result<HashMap<String, Vec<EventContractBar>>, AlpacaError> {
        get_all(&self.client, "/event_contracts/bars", req).await
    }

    /// Historical quotes by contract (auto-paginated).
    pub async fn get_event_contract_quotes(
        &self,
        req: &EventContractTicksRequest,
    ) -> Result<HashMap<String, Vec<EventContractQuote>>, AlpacaError> {
        get_all(&self.client, "/event_contracts/quotes", req).await
    }

    /// Historical trades by contract (auto-paginated).
    pub async fn get_event_contract_trades(
        &self,
        req: &EventContractTicksRequest,
    ) -> Result<HashMap<String, Vec<EventContractTrade>>, AlpacaError> {
        get_all(&self.client, "/event_contracts/trades", req).await
    }

    /// The latest bar of each contract.
    pub async fn get_event_contract_latest_bars(
        &self,
        req: &EventContractLatestRequest,
    ) -> Result<HashMap<String, EventContractBar>, AlpacaError> {
        get_latest(&self.client, "/event_contracts/latest/bars", req).await
    }

    /// The latest quote of each contract.
    pub async fn get_event_contract_latest_quotes(
        &self,
        req: &EventContractLatestRequest,
    ) -> Result<HashMap<String, EventContractQuote>, AlpacaError> {
        get_latest(&self.client, "/event_contracts/latest/quotes", req).await
    }

    /// The latest trade of each contract.
    pub async fn get_event_contract_latest_trades(
        &self,
        req: &EventContractLatestRequest,
    ) -> Result<HashMap<String, EventContractTrade>, AlpacaError> {
        get_latest(&self.client, "/event_contracts/latest/trades", req).await
    }

    /// The latest trade and quote, and the minute, daily and previous daily bars, of each
    /// contract.
    pub async fn get_event_contract_snapshots(
        &self,
        req: &EventContractLatestRequest,
    ) -> Result<HashMap<String, EventContractSnapshot>, AlpacaError> {
        get_latest(&self.client, "/event_contracts/snapshots", req).await
    }
}
