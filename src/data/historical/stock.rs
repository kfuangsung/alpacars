use crate::common::client::{base_url, RestClient, DATA_V2_MAX_LIMIT};
use crate::common::enums::Sort;
use crate::data::enums::{Adjustment, DataFeed, TimeFrame};
use crate::data::models::*;
use crate::error::AlpacaError;
use jiff::Timestamp;
use reqwest::header::HeaderValue;
use serde::Serialize;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Default)]
struct BarsParams {
    pub symbols: String,
    pub timeframe: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adjustment: Option<Vec<Adjustment>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<DataFeed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asof: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
struct QuotesParams {
    pub symbols: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<DataFeed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
struct TradesParams {
    pub symbols: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<DataFeed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
struct LatestParams {
    pub symbols: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<DataFeed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
struct SnapshotParams {
    pub symbols: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed: Option<DataFeed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

// ── Request types ─────────────────────────────────────────────────────────────

/// Request parameters for fetching stock bar data.
#[derive(Debug, Clone, Default)]
pub struct StockBarsRequest {
    pub symbols: Vec<String>,
    pub timeframe: Option<TimeFrame>,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
    pub limit: Option<u32>,
    /// Corporate-action adjustments to apply, sent comma-separated (for example `split` and
    /// `spin-off` together). The API defaults to `raw`.
    pub adjustment: Option<Vec<Adjustment>>,
    pub feed: Option<DataFeed>,
    pub currency: Option<String>,
    pub sort: Option<Sort>,
    pub asof: Option<String>,
}

/// Request parameters for fetching stock quote data.
#[derive(Debug, Clone, Default)]
pub struct StockQuotesRequest {
    pub symbols: Vec<String>,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
    pub limit: Option<u32>,
    pub feed: Option<DataFeed>,
    pub currency: Option<String>,
    pub sort: Option<Sort>,
}

/// Request parameters for fetching stock trade data.
#[derive(Debug, Clone, Default)]
pub struct StockTradesRequest {
    pub symbols: Vec<String>,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
    pub limit: Option<u32>,
    pub feed: Option<DataFeed>,
    pub currency: Option<String>,
    pub sort: Option<Sort>,
}

/// Request parameters for fetching latest stock data.
#[derive(Debug, Clone, Default)]
pub struct StockLatestRequest {
    pub symbols: Vec<String>,
    pub feed: Option<DataFeed>,
    pub currency: Option<String>,
}

/// Request parameters for stock snapshots.
#[derive(Debug, Clone, Default)]
pub struct StockSnapshotRequest {
    pub symbols: Vec<String>,
    pub feed: Option<DataFeed>,
    pub currency: Option<String>,
}

// ── Pagination response types ─────────────────────────────────────────────────

#[derive(serde::Deserialize)]
struct PagedBars {
    bars: Option<HashMap<String, Vec<Bar>>>,
    next_page_token: Option<String>,
}

#[derive(serde::Deserialize)]
struct PagedQuotes {
    quotes: Option<HashMap<String, Vec<Quote>>>,
    next_page_token: Option<String>,
}

#[derive(serde::Deserialize)]
struct PagedTrades {
    trades: Option<HashMap<String, Vec<Trade>>>,
    next_page_token: Option<String>,
}

#[derive(serde::Deserialize)]
struct LatestBarsResp {
    bars: Option<HashMap<String, Bar>>,
}

#[derive(serde::Deserialize)]
struct LatestQuotesResp {
    quotes: Option<HashMap<String, Quote>>,
}

#[derive(serde::Deserialize)]
struct LatestTradesResp {
    trades: Option<HashMap<String, Trade>>,
}

#[derive(serde::Deserialize)]
struct SnapshotsResp {
    snapshots: Option<HashMap<String, Snapshot>>,
    // Sometimes the API returns the map directly
    #[serde(flatten)]
    direct: Option<HashMap<String, Snapshot>>,
}

// ── Client ────────────────────────────────────────────────────────────────────

/// Async client for Alpaca historical stock market data.
#[derive(Clone)]
pub struct StockHistoricalDataClient {
    client: RestClient,
}

impl StockHistoricalDataClient {
    /// Create a new client with API key authentication.
    pub fn new(
        api_key: Option<&str>,
        secret_key: Option<&str>,
        sandbox: bool,
    ) -> Result<Self, AlpacaError> {
        let url = if sandbox {
            base_url::DATA_SANDBOX
        } else {
            base_url::DATA
        };
        Ok(Self {
            client: RestClient::new(
                api_key.map(str::to_string),
                secret_key.map(str::to_string),
                None,
                url.to_string(),
                "v2".to_string(),
                false,
            )?,
        })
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
                "v2".to_string(),
                false,
            )?,
        })
    }

    /// Identify the end user these requests are made for, with an `End-User-Id` header on
    /// every request, so Alpaca can report market data usage per end user. For Broker API
    /// partners; it plays no part in authentication. Use one client per end user (clones are
    /// cheap: they share the connection pool).
    pub fn with_end_user_id(mut self, end_user_id: Uuid) -> Self {
        let value = HeaderValue::from_str(&end_user_id.hyphenated().to_string())
            .expect("a hyphenated UUID is a valid header value");
        self.client.set_default_header("End-User-Id", value);
        self
    }

    fn symbols_str(symbols: &[String]) -> String {
        symbols.join(",")
    }

    /// Fetch historical bars (auto-paginated).
    pub async fn get_stock_bars(&self, req: &StockBarsRequest) -> Result<BarSet, AlpacaError> {
        let mut result: BarSet = HashMap::new();
        let mut cursor = None;
        let mut seen = std::collections::HashSet::new();
        loop {
            let page = self.get_stock_bars_page(req, cursor.as_deref()).await?;
            for (sym, items) in page.data {
                result.entry(sym).or_default().extend(items);
            }
            let Some(next) = page.next_page_token else {
                return Ok(result);
            };
            if !seen.insert(next.clone()) {
                return Err(AlpacaError::RepeatedCursor);
            }
            cursor = Some(next);
        }
    }

    /// Read one page of bars. Resume with the returned token and the same request.
    pub async fn get_stock_bars_page(
        &self,
        req: &StockBarsRequest,
        cursor: Option<&str>,
    ) -> Result<super::Page<BarSet>, AlpacaError> {
        let tf = req.timeframe.clone().unwrap_or_else(TimeFrame::day).value();
        let params = BarsParams {
            symbols: Self::symbols_str(&req.symbols),
            timeframe: tf,
            start: req.start,
            end: req.end,
            limit: Some(req.limit.unwrap_or(DATA_V2_MAX_LIMIT)),
            adjustment: req.adjustment.clone(),
            feed: req.feed.clone(),
            currency: req.currency.clone(),
            sort: req.sort.clone(),
            asof: req.asof.clone(),
            page_token: cursor.map(str::to_owned),
        };

        let resp: PagedBars = self.client.get("/stocks/bars", Some(&params)).await?;
        super::Page::new(
            with_symbols(resp.bars.unwrap_or_default()),
            resp.next_page_token,
            cursor,
        )
    }

    /// Fetch historical quotes (auto-paginated).
    pub async fn get_stock_quotes(
        &self,
        req: &StockQuotesRequest,
    ) -> Result<QuoteSet, AlpacaError> {
        let mut result: QuoteSet = HashMap::new();
        let mut cursor = None;
        let mut seen = std::collections::HashSet::new();
        loop {
            let page = self.get_stock_quotes_page(req, cursor.as_deref()).await?;
            for (sym, items) in page.data {
                result.entry(sym).or_default().extend(items);
            }
            let Some(next) = page.next_page_token else {
                return Ok(result);
            };
            if !seen.insert(next.clone()) {
                return Err(AlpacaError::RepeatedCursor);
            }
            cursor = Some(next);
        }
    }

    /// Read one page of quotes. Resume with the returned token and the same request.
    pub async fn get_stock_quotes_page(
        &self,
        req: &StockQuotesRequest,
        cursor: Option<&str>,
    ) -> Result<super::Page<QuoteSet>, AlpacaError> {
        let params = QuotesParams {
            symbols: Self::symbols_str(&req.symbols),
            start: req.start,
            end: req.end,
            limit: Some(req.limit.unwrap_or(DATA_V2_MAX_LIMIT)),
            feed: req.feed.clone(),
            currency: req.currency.clone(),
            sort: req.sort.clone(),
            page_token: cursor.map(str::to_owned),
        };

        let resp: PagedQuotes = self.client.get("/stocks/quotes", Some(&params)).await?;
        super::Page::new(
            with_symbols(resp.quotes.unwrap_or_default()),
            resp.next_page_token,
            cursor,
        )
    }

    /// Fetch historical trades (auto-paginated).
    pub async fn get_stock_trades(
        &self,
        req: &StockTradesRequest,
    ) -> Result<TradeSet, AlpacaError> {
        let mut result: TradeSet = HashMap::new();
        let mut cursor = None;
        let mut seen = std::collections::HashSet::new();
        loop {
            let page = self.get_stock_trades_page(req, cursor.as_deref()).await?;
            for (sym, items) in page.data {
                result.entry(sym).or_default().extend(items);
            }
            let Some(next) = page.next_page_token else {
                return Ok(result);
            };
            if !seen.insert(next.clone()) {
                return Err(AlpacaError::RepeatedCursor);
            }
            cursor = Some(next);
        }
    }

    /// Read one page of trades. Resume with the returned token and the same request.
    pub async fn get_stock_trades_page(
        &self,
        req: &StockTradesRequest,
        cursor: Option<&str>,
    ) -> Result<super::Page<TradeSet>, AlpacaError> {
        let params = TradesParams {
            symbols: Self::symbols_str(&req.symbols),
            start: req.start,
            end: req.end,
            limit: Some(req.limit.unwrap_or(DATA_V2_MAX_LIMIT)),
            feed: req.feed.clone(),
            currency: req.currency.clone(),
            sort: req.sort.clone(),
            page_token: cursor.map(str::to_owned),
        };

        let resp: PagedTrades = self.client.get("/stocks/trades", Some(&params)).await?;
        super::Page::new(
            with_symbols(resp.trades.unwrap_or_default()),
            resp.next_page_token,
            cursor,
        )
    }

    /// Fetch the latest trade for each requested symbol.
    pub async fn get_stock_latest_trade(
        &self,
        req: &StockLatestRequest,
    ) -> Result<LatestTradeSet, AlpacaError> {
        let params = LatestParams {
            symbols: Self::symbols_str(&req.symbols),
            feed: req.feed.clone(),
            currency: req.currency.clone(),
        };
        let resp: LatestTradesResp = self
            .client
            .get("/stocks/trades/latest", Some(&params))
            .await?;
        Ok(with_symbols(resp.trades.unwrap_or_default()))
    }

    /// Fetch the latest quote for each requested symbol.
    pub async fn get_stock_latest_quote(
        &self,
        req: &StockLatestRequest,
    ) -> Result<LatestQuoteSet, AlpacaError> {
        let params = LatestParams {
            symbols: Self::symbols_str(&req.symbols),
            feed: req.feed.clone(),
            currency: req.currency.clone(),
        };
        let resp: LatestQuotesResp = self
            .client
            .get("/stocks/quotes/latest", Some(&params))
            .await?;
        Ok(with_symbols(resp.quotes.unwrap_or_default()))
    }

    /// Fetch the latest bar for each requested symbol.
    pub async fn get_stock_latest_bar(
        &self,
        req: &StockLatestRequest,
    ) -> Result<LatestBarSet, AlpacaError> {
        let params = LatestParams {
            symbols: Self::symbols_str(&req.symbols),
            feed: req.feed.clone(),
            currency: req.currency.clone(),
        };
        let resp: LatestBarsResp = self
            .client
            .get("/stocks/bars/latest", Some(&params))
            .await?;
        Ok(with_symbols(resp.bars.unwrap_or_default()))
    }

    /// The exchange codes used in a feed's trades and quotes, mapped to exchange names. `None`
    /// means `sip`. Feeds can use one code for different venues, so pass the feed the data
    /// came from.
    pub async fn get_stock_exchange_codes(
        &self,
        feed: Option<DataFeed>,
    ) -> Result<HashMap<String, String>, AlpacaError> {
        #[derive(Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            feed: Option<DataFeed>,
        }
        self.client
            .get("/stocks/meta/exchanges", Some(&Params { feed }))
            .await
    }

    /// Fetch snapshots for multiple symbols.
    pub async fn get_stock_snapshot(
        &self,
        req: &StockSnapshotRequest,
    ) -> Result<SnapshotSet, AlpacaError> {
        let params = SnapshotParams {
            symbols: Self::symbols_str(&req.symbols),
            feed: req.feed.clone(),
            currency: req.currency.clone(),
        };
        let resp: SnapshotsResp = self.client.get("/stocks/snapshots", Some(&params)).await?;
        Ok(with_symbols(
            resp.snapshots.or(resp.direct).unwrap_or_default(),
        ))
    }
}
