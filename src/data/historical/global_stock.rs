use super::paging::{get_all, get_latest, limit_or_max};
use crate::common::client::{base_url, RestClient};
use crate::common::enums::Sort;
use crate::data::enums::{GlobalStockFeed, TimeFrame};
use crate::data::models::{
    GlobalStockBar, GlobalStockQuote, GlobalStockSnapshot, GlobalStockTrade,
};
use crate::error::AlpacaError;
use jiff::Timestamp;
use serde::Serialize;
use std::collections::HashMap;

/// Historical bars from a non-US exchange. Build it with [`new`](Self::new), then set the
/// optional fields.
#[derive(Debug, Clone, Serialize)]
pub struct GlobalStockBarsRequest {
    /// `TICKER:MIC`, the MIC being that of the primary market, for example `VOD:XLON`. At most
    /// 1000.
    pub symbols: Vec<String>,
    pub timeframe: TimeFrame,
    /// Inclusive.
    pub start: Timestamp,
    /// Inclusive. Defaults to now, or 15 minutes ago for delayed data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    /// 1 to 10000; every page is fetched regardless.
    #[serde(serialize_with = "limit_or_max")]
    pub page_size: Option<u32>,
}

impl GlobalStockBarsRequest {
    pub fn new(
        symbols: impl IntoIterator<Item = impl Into<String>>,
        timeframe: TimeFrame,
        start: Timestamp,
    ) -> Self {
        Self {
            symbols: symbols.into_iter().map(Into::into).collect(),
            timeframe,
            start,
            end: None,
            sort: None,
            page_size: None,
        }
    }
}

/// Historical quotes or trades from a non-US exchange. Build it with [`new`](Self::new), then
/// set the optional fields.
#[derive(Debug, Clone, Serialize)]
pub struct GlobalStockTicksRequest {
    /// `TICKER:MIC`, the MIC being that of the primary market, for example `VOD:XLON`. At most
    /// 1000.
    pub symbols: Vec<String>,
    /// Inclusive.
    pub start: Timestamp,
    /// Inclusive. Defaults to now, or 15 minutes ago for delayed data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    /// 1 to 10000; every page is fetched regardless.
    #[serde(serialize_with = "limit_or_max")]
    pub page_size: Option<u32>,
}

impl GlobalStockTicksRequest {
    pub fn new(symbols: impl IntoIterator<Item = impl Into<String>>, start: Timestamp) -> Self {
        Self {
            symbols: symbols.into_iter().map(Into::into).collect(),
            start,
            end: None,
            sort: None,
            page_size: None,
        }
    }
}

/// The stocks to get the latest data or snapshots of.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GlobalStockLatestRequest {
    /// `TICKER:MIC`, for example `VOD:XLON`. At most 1000.
    pub symbols: Vec<String>,
}

/// Async client for stocks on non-US exchanges (Alpaca's `/v3/stocks/{feed}` endpoints). For US
/// stocks, use [`StockHistoricalDataClient`](super::StockHistoricalDataClient).
///
/// Every feed needs a subscription. Prices are in the stock's quotation currency, bars are not
/// adjusted for splits or dividends, and trades include prints that were later canceled or
/// corrected.
#[derive(Clone)]
pub struct GlobalStockHistoricalDataClient {
    client: RestClient,
}

impl GlobalStockHistoricalDataClient {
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
                "v3".to_string(),
                false,
            )?,
        })
    }

    fn path(feed: GlobalStockFeed, endpoint: &str) -> String {
        format!("/stocks/{}/{endpoint}", feed.as_str())
    }

    /// Historical bars by symbol (auto-paginated).
    pub async fn get_bars(
        &self,
        feed: GlobalStockFeed,
        req: &GlobalStockBarsRequest,
    ) -> Result<HashMap<String, Vec<GlobalStockBar>>, AlpacaError> {
        get_all(&self.client, &Self::path(feed, "bars"), req).await
    }

    /// Historical quotes by symbol (auto-paginated).
    pub async fn get_quotes(
        &self,
        feed: GlobalStockFeed,
        req: &GlobalStockTicksRequest,
    ) -> Result<HashMap<String, Vec<GlobalStockQuote>>, AlpacaError> {
        get_all(&self.client, &Self::path(feed, "quotes"), req).await
    }

    /// Historical trades by symbol (auto-paginated).
    pub async fn get_trades(
        &self,
        feed: GlobalStockFeed,
        req: &GlobalStockTicksRequest,
    ) -> Result<HashMap<String, Vec<GlobalStockTrade>>, AlpacaError> {
        get_all(&self.client, &Self::path(feed, "trades"), req).await
    }

    /// The latest minute bar of each stock.
    pub async fn get_latest_bars(
        &self,
        feed: GlobalStockFeed,
        req: &GlobalStockLatestRequest,
    ) -> Result<HashMap<String, GlobalStockBar>, AlpacaError> {
        get_latest(&self.client, &Self::path(feed, "latest/bars"), req).await
    }

    /// The latest quote of each stock.
    pub async fn get_latest_quotes(
        &self,
        feed: GlobalStockFeed,
        req: &GlobalStockLatestRequest,
    ) -> Result<HashMap<String, GlobalStockQuote>, AlpacaError> {
        get_latest(&self.client, &Self::path(feed, "latest/quotes"), req).await
    }

    /// The latest trade of each stock.
    pub async fn get_latest_trades(
        &self,
        feed: GlobalStockFeed,
        req: &GlobalStockLatestRequest,
    ) -> Result<HashMap<String, GlobalStockTrade>, AlpacaError> {
        get_latest(&self.client, &Self::path(feed, "latest/trades"), req).await
    }

    /// The latest trade and quote, and the minute, daily and previous daily bars, of each
    /// stock.
    pub async fn get_snapshots(
        &self,
        feed: GlobalStockFeed,
        req: &GlobalStockLatestRequest,
    ) -> Result<HashMap<String, GlobalStockSnapshot>, AlpacaError> {
        get_latest(&self.client, &Self::path(feed, "snapshots"), req).await
    }
}
