use super::paging::{get_all, get_latest, limit_or_max};
use crate::common::client::{base_url, RestClient};
use crate::common::enums::Sort;
use crate::data::enums::TimeFrame;
use crate::data::models::{IndexBar, IndexValue};
use crate::error::AlpacaError;
use jiff::Timestamp;
use serde::Serialize;
use std::collections::HashMap;

/// Historical index bars. Build it with [`new`](Self::new), then set the optional fields.
#[derive(Debug, Clone, Serialize)]
pub struct IndexBarsRequest {
    /// For example `SPX` or `VIX`.
    pub symbols: Vec<String>,
    pub timeframe: TimeFrame,
    /// Inclusive. Defaults to the beginning of the current day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Timestamp>,
    /// Inclusive. Defaults to now, or 15 minutes ago without real-time access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    /// Page size; every page is fetched regardless.
    #[serde(serialize_with = "limit_or_max")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
}

impl IndexBarsRequest {
    pub fn new(symbols: impl IntoIterator<Item = impl Into<String>>, timeframe: TimeFrame) -> Self {
        Self {
            symbols: symbols.into_iter().map(Into::into).collect(),
            timeframe,
            start: None,
            end: None,
            limit: None,
            sort: None,
        }
    }
}

/// Historical index values.
#[derive(Debug, Clone, Default, Serialize)]
pub struct IndexValuesRequest {
    /// For example `SPX` or `VIX`.
    pub symbols: Vec<String>,
    /// Inclusive. Defaults to the beginning of the current day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Timestamp>,
    /// Inclusive. Defaults to now, or 15 minutes ago without real-time access.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    /// Page size; every page is fetched regardless.
    #[serde(serialize_with = "limit_or_max")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
}

/// The indices to get the latest bars or values of.
#[derive(Debug, Clone, Default, Serialize)]
pub struct IndexLatestRequest {
    pub symbols: Vec<String>,
}

/// Async client for Alpaca index market data (in beta at Alpaca).
///
/// Each index needs its own subscription; asking for one yours does not cover fails with 403.
#[derive(Clone)]
pub struct IndexHistoricalDataClient {
    client: RestClient,
}

impl IndexHistoricalDataClient {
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
                "v1beta1".to_string(),
                false,
            )?,
        })
    }

    /// Historical bars by index (auto-paginated).
    pub async fn get_index_bars(
        &self,
        req: &IndexBarsRequest,
    ) -> Result<HashMap<String, Vec<IndexBar>>, AlpacaError> {
        get_all(&self.client, "/indices/bars", req).await
    }

    /// Historical values by index (auto-paginated).
    pub async fn get_index_values(
        &self,
        req: &IndexValuesRequest,
    ) -> Result<HashMap<String, Vec<IndexValue>>, AlpacaError> {
        get_all(&self.client, "/indices/values", req).await
    }

    /// The latest minute bar of each index.
    pub async fn get_index_latest_bars(
        &self,
        req: &IndexLatestRequest,
    ) -> Result<HashMap<String, IndexBar>, AlpacaError> {
        get_latest(&self.client, "/indices/latest/bars", req).await
    }

    /// The latest value of each index.
    pub async fn get_index_latest_values(
        &self,
        req: &IndexLatestRequest,
    ) -> Result<HashMap<String, IndexValue>, AlpacaError> {
        get_latest(&self.client, "/indices/latest/values", req).await
    }
}
