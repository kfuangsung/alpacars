use crate::data::enums::{
    CashDividendSubType, CorporateActionEventAction, CorporateActionEventType,
    CorporateActionRegion, EventContractStatus, EventContractType, LotteryType, MarketType,
    StockTradeUpdate, TakerSide,
};
use crate::trading::enums::EventOutcome;
use jiff::{civil::Date, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Deserializes a stream message's `"t"`. JSON sends an RFC 3339 string. Msgpack (the option
/// stream is msgpack only) sends the msgpack Timestamp extension, type -1, which rmp-serde
/// hands over as a newtype holding `(type, bytes)`. Strings parse exactly as `Timestamp`'s own
/// `Deserialize` does, so historical responses are unaffected.
fn deserialize_timestamp<'de, D>(d: D) -> Result<Timestamp, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{Error, SeqAccess, Visitor};
    use std::fmt;

    struct TsVisitor;

    impl<'de> Visitor<'de> for TsVisitor {
        type Value = Timestamp;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("an RFC 3339 timestamp or a msgpack Timestamp extension")
        }

        fn visit_str<E: Error>(self, s: &str) -> Result<Timestamp, E> {
            Timestamp::deserialize(serde::de::value::StrDeserializer::<E>::new(s))
        }

        fn visit_newtype_struct<D2>(self, d: D2) -> Result<Timestamp, D2::Error>
        where
            D2: serde::Deserializer<'de>,
        {
            d.deserialize_any(self)
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Timestamp, A::Error> {
            let tag: i8 = seq
                .next_element()?
                .ok_or_else(|| A::Error::invalid_length(0, &self))?;
            let bytes: ExtBytes = seq
                .next_element()?
                .ok_or_else(|| A::Error::invalid_length(1, &self))?;
            if tag != -1 {
                return Err(A::Error::custom(format!(
                    "msgpack extension type {tag} is not a timestamp"
                )));
            }
            msgpack_timestamp(&bytes.0).map_err(A::Error::custom)
        }
    }

    /// The extension's payload, whether the deserializer offers it as bytes or as a sequence.
    struct ExtBytes(Vec<u8>);

    impl<'de> Deserialize<'de> for ExtBytes {
        fn deserialize<D2: serde::Deserializer<'de>>(d: D2) -> Result<Self, D2::Error> {
            struct BytesVisitor;
            impl<'de> Visitor<'de> for BytesVisitor {
                type Value = ExtBytes;
                fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                    f.write_str("msgpack extension bytes")
                }
                fn visit_bytes<E: Error>(self, b: &[u8]) -> Result<ExtBytes, E> {
                    Ok(ExtBytes(b.to_vec()))
                }
                fn visit_byte_buf<E: Error>(self, b: Vec<u8>) -> Result<ExtBytes, E> {
                    Ok(ExtBytes(b))
                }
                fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<ExtBytes, A::Error> {
                    let mut out = Vec::new();
                    while let Some(b) = seq.next_element::<u8>()? {
                        out.push(b);
                    }
                    Ok(ExtBytes(out))
                }
            }
            d.deserialize_any(BytesVisitor)
        }
    }

    d.deserialize_any(TsVisitor)
}

/// Decodes a msgpack Timestamp extension payload: timestamp 32, 64 or 96.
fn msgpack_timestamp(b: &[u8]) -> Result<Timestamp, String> {
    let (secs, nanos): (i64, i32) = match b.len() {
        4 => (i64::from(u32::from_be_bytes(b.try_into().unwrap())), 0),
        8 => {
            let v = u64::from_be_bytes(b.try_into().unwrap());
            ((v & 0x3_ffff_ffff) as i64, (v >> 34) as i32)
        }
        12 => (
            i64::from_be_bytes(b[4..].try_into().unwrap()),
            u32::from_be_bytes(b[..4].try_into().unwrap()) as i32,
        ),
        n => return Err(format!("msgpack timestamp of {n} bytes")),
    };
    Timestamp::new(secs, nanos).map_err(|e| e.to_string())
}

/// Deserializes the `"c"` conditions field, which stocks send as `["A","B"]`
/// but options send as a bare string `"A"` or `" "`.
fn deserialize_conditions<'de, D>(d: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v: Option<serde_json::Value> = Option::deserialize(d)?;
    Ok(match v {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(s)) => Some(vec![s]),
        Some(serde_json::Value::Array(arr)) => Some(
            arr.into_iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect(),
        ),
        Some(other) => Some(vec![other.to_string()]),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Bar {
    /// The symbol. Streams send it as `S`; historical methods fill it from the response's
    /// map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    /// Timestamp
    #[serde(rename = "t", deserialize_with = "deserialize_timestamp")]
    pub timestamp: Timestamp,
    /// Open price
    #[serde(rename = "o")]
    pub open: f64,
    /// High price
    #[serde(rename = "h")]
    pub high: f64,
    /// Low price
    #[serde(rename = "l")]
    pub low: f64,
    /// Close price
    #[serde(rename = "c")]
    pub close: f64,
    /// Volume
    #[serde(rename = "v")]
    pub volume: f64,
    /// Volume-weighted average price
    #[serde(rename = "vw")]
    pub vwap: Option<f64>,
    /// Number of trades
    #[serde(rename = "n")]
    pub trade_count: Option<f64>,
    /// Exchange
    #[serde(rename = "x")]
    pub exchange: Option<String>,
}

/// Map of symbol → list of bars (auto-paginated)
pub type BarSet = HashMap<String, Vec<Bar>>;
/// Map of symbol → latest bar
pub type LatestBarSet = HashMap<String, Bar>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Quote {
    /// The symbol. Streams send it as `S`; historical methods fill it from the response's
    /// map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    /// Timestamp
    #[serde(rename = "t", deserialize_with = "deserialize_timestamp")]
    pub timestamp: Timestamp,
    /// Ask exchange
    #[serde(rename = "ax")]
    pub ask_exchange: Option<String>,
    /// Ask price
    #[serde(rename = "ap")]
    pub ask_price: f64,
    /// Ask size
    #[serde(rename = "as")]
    pub ask_size: f64,
    /// Bid exchange
    #[serde(rename = "bx")]
    pub bid_exchange: Option<String>,
    /// Bid price
    #[serde(rename = "bp")]
    pub bid_price: f64,
    /// Bid size
    #[serde(rename = "bs")]
    pub bid_size: f64,
    /// Conditions — stocks send an array, options send a bare string; accept both.
    #[serde(rename = "c", default, deserialize_with = "deserialize_conditions")]
    pub conditions: Option<Vec<String>>,
    /// Tape
    #[serde(rename = "z")]
    pub tape: Option<String>,
}

/// Map of symbol → list of quotes
pub type QuoteSet = HashMap<String, Vec<Quote>>;
/// Map of symbol → latest quote
pub type LatestQuoteSet = HashMap<String, Quote>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Trade {
    /// The symbol. Streams send it as `S`; historical methods fill it from the response's
    /// map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    /// Timestamp
    #[serde(rename = "t", deserialize_with = "deserialize_timestamp")]
    pub timestamp: Timestamp,
    /// Exchange
    #[serde(rename = "x")]
    pub exchange: Option<String>,
    /// Price
    #[serde(rename = "p")]
    pub price: f64,
    /// Size
    #[serde(rename = "s")]
    pub size: f64,
    /// Trade ID
    #[serde(rename = "i")]
    pub trade_id: Option<serde_json::Value>,
    /// Conditions — stocks send an array, options send a bare string; accept both.
    #[serde(rename = "c", default, deserialize_with = "deserialize_conditions")]
    pub conditions: Option<Vec<String>>,
    /// Tape
    #[serde(rename = "z")]
    pub tape: Option<String>,
    /// Stocks: set when the trade was later canceled or corrected; `None` for a valid trade.
    #[serde(rename = "u")]
    pub update: Option<StockTradeUpdate>,
    /// Crypto: whether the taker bought or sold.
    #[serde(rename = "tks")]
    pub taker_side: Option<TakerSide>,
    /// Stocks: the trade reporting facility, as its one-character SIP code (`B`, `N`, `Q`, `T`,
    /// or a space for FINRA ADF). `None` when the trade has none; historical trades have it
    /// from 2026-12-14.
    #[serde(rename = "f")]
    pub trade_reporting_facility: Option<String>,
}

/// Map of symbol → list of trades
pub type TradeSet = HashMap<String, Vec<Trade>>;
/// Map of symbol → latest trade
pub type LatestTradeSet = HashMap<String, Trade>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrderbookEntry {
    #[serde(rename = "p")]
    pub price: f64,
    #[serde(rename = "s")]
    pub size: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Orderbook {
    /// The symbol. Streams send it as `S`; historical methods fill it from the response's
    /// map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t", deserialize_with = "deserialize_timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "a")]
    pub asks: Vec<OrderbookEntry>,
    #[serde(rename = "b")]
    pub bids: Vec<OrderbookEntry>,
}

/// Map of symbol → latest orderbook
pub type LatestOrderbookSet = HashMap<String, Orderbook>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Snapshot {
    /// The symbol, filled from the response's map key.
    #[serde(default)]
    pub symbol: String,
    #[serde(rename = "latestTrade")]
    pub latest_trade: Option<Trade>,
    #[serde(rename = "latestQuote")]
    pub latest_quote: Option<Quote>,
    #[serde(rename = "minuteBar")]
    pub minute_bar: Option<Bar>,
    #[serde(rename = "dailyBar")]
    pub daily_bar: Option<Bar>,
    #[serde(rename = "prevDailyBar")]
    pub prev_daily_bar: Option<Bar>,
}

/// Map of symbol → snapshot
pub type SnapshotSet = HashMap<String, Snapshot>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionsSnapshot {
    /// The contract symbol, filled from the response's map key.
    #[serde(default)]
    pub symbol: String,
    #[serde(rename = "latestTrade")]
    pub latest_trade: Option<Trade>,
    #[serde(rename = "latestQuote")]
    pub latest_quote: Option<Quote>,
    #[serde(rename = "minuteBar")]
    pub minute_bar: Option<Bar>,
    #[serde(rename = "dailyBar")]
    pub daily_bar: Option<Bar>,
    #[serde(rename = "prevDailyBar")]
    pub prev_daily_bar: Option<Bar>,
    pub greeks: Option<OptionsGreeks>,
    #[serde(rename = "impliedVolatility")]
    pub implied_volatility: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionsGreeks {
    pub delta: Option<f64>,
    pub gamma: Option<f64>,
    pub rho: Option<f64>,
    pub theta: Option<f64>,
    pub vega: Option<f64>,
}

/// Map of symbol → options snapshot
pub type OptionsSnapshotSet = HashMap<String, OptionsSnapshot>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradingStatus {
    #[serde(rename = "t", deserialize_with = "deserialize_timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "S")]
    pub symbol: String,
    #[serde(rename = "sc")]
    pub status_code: Option<String>,
    #[serde(rename = "sm")]
    pub status_message: Option<String>,
    #[serde(rename = "rc")]
    pub reason_code: Option<String>,
    #[serde(rename = "rm")]
    pub reason_message: Option<String>,
    #[serde(rename = "z")]
    pub tape: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeCancel {
    #[serde(rename = "t", deserialize_with = "deserialize_timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "x")]
    pub exchange: Option<String>,
    #[serde(rename = "p")]
    pub price: f64,
    #[serde(rename = "s")]
    pub size: f64,
    #[serde(rename = "i")]
    pub trade_id: Option<serde_json::Value>,
    #[serde(rename = "z")]
    pub tape: Option<String>,
    #[serde(rename = "S")]
    pub symbol: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeCorrection {
    #[serde(rename = "t", deserialize_with = "deserialize_timestamp")]
    pub timestamp: Timestamp,
    #[serde(rename = "x")]
    pub exchange: Option<String>,
    #[serde(rename = "oi")]
    pub original_trade_id: Option<serde_json::Value>,
    #[serde(rename = "op")]
    pub original_price: Option<f64>,
    #[serde(rename = "os")]
    pub original_size: Option<f64>,
    #[serde(rename = "oc")]
    pub original_conditions: Option<Vec<String>>,
    #[serde(rename = "ci")]
    pub corrected_trade_id: Option<serde_json::Value>,
    #[serde(rename = "cp")]
    pub corrected_price: Option<f64>,
    #[serde(rename = "cs")]
    pub corrected_size: Option<f64>,
    #[serde(rename = "cc")]
    pub corrected_conditions: Option<Vec<String>>,
    #[serde(rename = "z")]
    pub tape: Option<String>,
    #[serde(rename = "S")]
    pub symbol: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NewsImage {
    pub size: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct News {
    pub id: u64,
    pub headline: String,
    pub author: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub url: Option<String>,
    pub images: Option<Vec<NewsImage>>,
    pub symbols: Option<Vec<String>>,
    pub source: Option<String>,
}

/// Collection of news articles
pub type NewsSet = Vec<News>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActiveStock {
    pub symbol: String,
    pub volume: Option<f64>,
    pub trade_count: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MostActives {
    pub most_actives: Vec<ActiveStock>,
    pub last_updated: Option<Timestamp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Mover {
    pub symbol: String,
    pub percent_change: Option<f64>,
    pub change: Option<f64>,
    pub price: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Movers {
    pub gainers: Vec<Mover>,
    pub losers: Vec<Mover>,
    pub market_type: Option<MarketType>,
    pub last_updated: Option<Timestamp>,
}

// Corporate action types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ForwardSplit {
    pub symbol: String,
    pub new_rate: f64,
    pub old_rate: f64,
    pub process_date: Option<Date>,
    pub ex_date: Option<Date>,
    pub record_date: Option<Date>,
    pub payable_date: Option<Date>,
    pub due_bill_redemption_date: Option<Date>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReverseSplit {
    pub symbol: String,
    pub new_symbol: Option<String>,
    pub new_rate: f64,
    pub old_rate: f64,
    pub process_date: Option<Date>,
    pub ex_date: Option<Date>,
    pub record_date: Option<Date>,
    pub payable_date: Option<Date>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UnitSplit {
    pub old_symbol: String,
    pub old_rate: f64,
    pub new_symbol: String,
    pub new_rate: f64,
    pub alternate_symbol: Option<String>,
    pub alternate_rate: Option<f64>,
    pub process_date: Option<Date>,
    pub effective_date: Option<Date>,
    pub payable_date: Option<Date>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CashDividend {
    pub symbol: String,
    pub rate: f64,
    pub special: bool,
    pub foreign: bool,
    pub process_date: Option<Date>,
    pub ex_date: Option<Date>,
    pub record_date: Option<Date>,
    pub payable_date: Option<Date>,
    pub due_bill_on_date: Option<Date>,
    pub due_bill_off_date: Option<Date>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StockDividend {
    pub symbol: String,
    /// The share ratio after the distribution: `1.05` for a 5% dividend.
    pub rate: f64,
    /// The extra shares received per share held (`rate` minus 1): `0.05` for a 5% dividend.
    pub additional_rate: Option<f64>,
    pub process_date: Option<Date>,
    pub ex_date: Option<Date>,
    pub record_date: Option<Date>,
    pub payable_date: Option<Date>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SpinOff {
    pub source_symbol: String,
    pub source_rate: f64,
    pub new_symbol: String,
    pub new_rate: f64,
    pub process_date: Option<Date>,
    pub ex_date: Option<Date>,
    pub record_date: Option<Date>,
    pub payable_date: Option<Date>,
    pub due_bill_redemption_date: Option<Date>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CorporateActionsSet {
    pub reverse_splits: Option<Vec<ReverseSplit>>,
    pub forward_splits: Option<Vec<ForwardSplit>>,
    pub unit_splits: Option<Vec<UnitSplit>>,
    pub cash_dividends: Option<Vec<CashDividend>>,
    pub stock_dividends: Option<Vec<StockDividend>>,
    pub spin_offs: Option<Vec<SpinOff>>,
    pub cash_mergers: Option<Vec<serde_json::Value>>,
    pub stock_mergers: Option<Vec<serde_json::Value>>,
    pub stock_and_cash_mergers: Option<Vec<serde_json::Value>>,
    pub redemptions: Option<Vec<serde_json::Value>>,
    pub name_changes: Option<Vec<serde_json::Value>>,
    pub worthless_removals: Option<Vec<serde_json::Value>>,
    pub rights_distributions: Option<Vec<serde_json::Value>>,
    pub capital_gains_distributions: Option<Vec<serde_json::Value>>,
    pub partial_calls: Option<Vec<serde_json::Value>>,
    pub reorganizations: Option<Vec<serde_json::Value>>,
    pub next_page_token: Option<String>,
}

// ── Event contracts ───────────────────────────────────────────────────────────

/// A series: a group of recurring event contract events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractSeries {
    pub exchange: String,
    /// Unique per exchange.
    pub symbol: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub description: Option<String>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub series_type: Option<String>,
    /// For example `weekly` or `monthly`.
    pub recurrence_label: Option<String>,
    /// Lifetime traded volume, a decimal.
    pub volume: Option<String>,
    pub updated_at: Timestamp,
}

/// An event: one or more contracts that resolve from the same real-world outcome.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractEvent {
    pub exchange: String,
    /// Unique per exchange.
    pub symbol: String,
    /// The parent series, if the event has one.
    pub series_symbol: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    /// Set only when the request has `include_contracts: Some(true)`.
    pub contracts: Option<Vec<EventContract>>,
    pub updated_at: Timestamp,
}

/// A single tradable event contract.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContract {
    pub exchange: String,
    /// Unique per exchange. Pass it to the bars, quotes, trades and snapshot methods.
    pub symbol: String,
    pub event_symbol: String,
    pub contract_type: EventContractType,
    pub status: EventContractStatus,
    /// The status as the exchange itself reports it.
    pub exchange_status: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub currency: String,
    pub open_ts: Option<Timestamp>,
    pub close_ts: Option<Timestamp>,
    /// Whether the contract may settle before the scheduled window.
    pub can_close_early: bool,
    pub expected_resolution_ts: Option<Timestamp>,
    pub latest_resolution_ts: Option<Timestamp>,
    /// `yes`, `no`, or a scalar value.
    pub result: Option<String>,
    pub settlement_ts: Option<Timestamp>,
    /// A decimal.
    pub settlement_value: Option<String>,
    pub rules_primary: Option<String>,
    pub rules_secondary: Option<String>,
    pub updated_at: Timestamp,
}

/// One page of series; pass `next_page_token` back as `page_token` for the next.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractSeriesPage {
    pub series: Vec<EventContractSeries>,
    pub next_page_token: Option<String>,
}

/// One page of events; pass `next_page_token` back as `page_token` for the next.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractEventsPage {
    pub events: Vec<EventContractEvent>,
    pub next_page_token: Option<String>,
}

/// One page of contracts; pass `next_page_token` back as `page_token` for the next.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractContractsPage {
    pub contracts: Vec<EventContract>,
    pub next_page_token: Option<String>,
}

/// An event contract bar. Prices are always the YES price; prices and volume are decimals.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractBar {
    /// The contract symbol, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    #[serde(rename = "o")]
    pub open: String,
    #[serde(rename = "h")]
    pub high: String,
    #[serde(rename = "l")]
    pub low: String,
    #[serde(rename = "c")]
    pub close: String,
    /// Number of contracts traded.
    #[serde(rename = "v")]
    pub volume: String,
    #[serde(rename = "n")]
    pub trade_count: u64,
    /// Volume-weighted average price.
    #[serde(rename = "vw")]
    pub vwap: String,
}

/// The best bid and ask for both outcomes of an event contract. Prices (between 0 and 1) and
/// sizes are decimals.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractQuote {
    /// The contract symbol, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    #[serde(rename = "x")]
    pub exchange: String,
    #[serde(rename = "ybp")]
    pub yes_bid_price: String,
    #[serde(rename = "ybs")]
    pub yes_bid_size: String,
    /// One minus the best NO bid price.
    #[serde(rename = "yap")]
    pub yes_ask_price: String,
    #[serde(rename = "yas")]
    pub yes_ask_size: String,
    #[serde(rename = "nbp")]
    pub no_bid_price: String,
    #[serde(rename = "nbs")]
    pub no_bid_size: String,
    /// One minus the best YES bid price.
    #[serde(rename = "nap")]
    pub no_ask_price: String,
    #[serde(rename = "nas")]
    pub no_ask_size: String,
}

/// An event contract trade.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractTrade {
    /// The contract symbol, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    #[serde(rename = "x")]
    pub exchange: String,
    /// The YES price, a decimal between 0 and 1, even when `taker_side` is `No`.
    #[serde(rename = "p")]
    pub price: String,
    /// Number of contracts traded, a decimal.
    #[serde(rename = "s")]
    pub size: String,
    /// The outcome side that took liquidity.
    #[serde(rename = "tks")]
    pub taker_side: EventOutcome,
}

/// An event contract's latest trade and quote, and its minute, daily and previous daily bars.
/// What is missing is `None`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EventContractSnapshot {
    /// The contract symbol, filled from the response's map key.
    #[serde(default)]
    pub symbol: String,
    #[serde(rename = "latestTrade")]
    pub latest_trade: Option<EventContractTrade>,
    #[serde(rename = "latestQuote")]
    pub latest_quote: Option<EventContractQuote>,
    #[serde(rename = "minuteBar")]
    pub minute_bar: Option<EventContractBar>,
    #[serde(rename = "dailyBar")]
    pub daily_bar: Option<EventContractBar>,
    #[serde(rename = "prevDailyBar")]
    pub prev_daily_bar: Option<EventContractBar>,
}

// ── Indices ───────────────────────────────────────────────────────────────────

/// Open, high, low and close of an index's values over an interval.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IndexBar {
    /// The index symbol, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    #[serde(rename = "o")]
    pub open: f64,
    #[serde(rename = "h")]
    pub high: f64,
    #[serde(rename = "l")]
    pub low: f64,
    #[serde(rename = "c")]
    pub close: f64,
}

/// The value of an index at a point in time.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IndexValue {
    /// The index symbol, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    #[serde(rename = "v")]
    pub value: f64,
}

// ── Global stocks ─────────────────────────────────────────────────────────────

/// A bar of a stock on a non-US exchange. Every amount is a decimal.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GlobalStockBar {
    /// `TICKER:MIC`, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    #[serde(rename = "o")]
    pub open: String,
    #[serde(rename = "h")]
    pub high: String,
    #[serde(rename = "l")]
    pub low: String,
    #[serde(rename = "c")]
    pub close: String,
    #[serde(rename = "v")]
    pub volume: String,
    /// Number of trades, an integer that Alpaca sends as a string.
    #[serde(rename = "n")]
    pub trade_count: String,
    /// Volume-weighted average price.
    #[serde(rename = "vw")]
    pub vwap: String,
}

/// The best bid and offer of a stock on a non-US exchange. Every amount is a decimal.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GlobalStockQuote {
    /// `TICKER:MIC`, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    #[serde(rename = "bp")]
    pub bid_price: String,
    #[serde(rename = "bs")]
    pub bid_size: String,
    #[serde(rename = "ap")]
    pub ask_price: String,
    #[serde(rename = "as")]
    pub ask_size: String,
}

/// A trade of a stock on a non-US exchange. Price and size are decimals.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GlobalStockTrade {
    /// `TICKER:MIC`, filled from the response's map key.
    #[serde(rename = "S", default)]
    pub symbol: String,
    #[serde(rename = "t")]
    pub timestamp: Timestamp,
    /// `None` when the venue publishes none.
    #[serde(rename = "i")]
    pub trade_id: Option<String>,
    /// MIC of the venue that executed it, which can differ from the one in `symbol`.
    #[serde(rename = "m")]
    pub venue: String,
    #[serde(rename = "p")]
    pub price: String,
    #[serde(rename = "s")]
    pub size: String,
}

/// A stock's latest trade and quote, and its minute, daily and previous daily bars.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct GlobalStockSnapshot {
    /// `TICKER:MIC`, filled from the response's map key.
    #[serde(default)]
    pub symbol: String,
    pub latest_trade: Option<GlobalStockTrade>,
    pub latest_quote: Option<GlobalStockQuote>,
    pub minute_bar: Option<GlobalStockBar>,
    pub daily_bar: Option<GlobalStockBar>,
    pub prev_daily_bar: Option<GlobalStockBar>,
}

/// Models whose symbol is the key of the map they arrive in rather than a field of the payload.
pub(crate) trait SetSymbol {
    fn set_symbol(&mut self, symbol: &str);
}

macro_rules! set_symbol_field {
    ($($ty:ty),+) => {
        $(impl SetSymbol for $ty {
            fn set_symbol(&mut self, symbol: &str) {
                self.symbol = symbol.to_string();
            }
        })+
    };
}
set_symbol_field!(Bar, Quote, Trade, Orderbook);
set_symbol_field!(EventContractBar, EventContractQuote, EventContractTrade);
set_symbol_field!(IndexBar, IndexValue);
set_symbol_field!(GlobalStockBar, GlobalStockQuote, GlobalStockTrade);

impl SetSymbol for GlobalStockSnapshot {
    fn set_symbol(&mut self, symbol: &str) {
        self.symbol = symbol.to_string();
        self.latest_trade.set_symbol(symbol);
        self.latest_quote.set_symbol(symbol);
        self.minute_bar.set_symbol(symbol);
        self.daily_bar.set_symbol(symbol);
        self.prev_daily_bar.set_symbol(symbol);
    }
}

impl SetSymbol for EventContractSnapshot {
    fn set_symbol(&mut self, symbol: &str) {
        self.symbol = symbol.to_string();
        self.latest_trade.set_symbol(symbol);
        self.latest_quote.set_symbol(symbol);
        self.minute_bar.set_symbol(symbol);
        self.daily_bar.set_symbol(symbol);
        self.prev_daily_bar.set_symbol(symbol);
    }
}

impl SetSymbol for Snapshot {
    fn set_symbol(&mut self, symbol: &str) {
        self.symbol = symbol.to_string();
        self.latest_trade.set_symbol(symbol);
        self.latest_quote.set_symbol(symbol);
        self.minute_bar.set_symbol(symbol);
        self.daily_bar.set_symbol(symbol);
        self.prev_daily_bar.set_symbol(symbol);
    }
}

impl SetSymbol for OptionsSnapshot {
    fn set_symbol(&mut self, symbol: &str) {
        self.symbol = symbol.to_string();
        self.latest_trade.set_symbol(symbol);
        self.latest_quote.set_symbol(symbol);
        self.minute_bar.set_symbol(symbol);
        self.daily_bar.set_symbol(symbol);
        self.prev_daily_bar.set_symbol(symbol);
    }
}

impl<T: SetSymbol> SetSymbol for Option<T> {
    fn set_symbol(&mut self, symbol: &str) {
        if let Some(v) = self {
            v.set_symbol(symbol);
        }
    }
}

impl<T: SetSymbol> SetSymbol for Vec<T> {
    fn set_symbol(&mut self, symbol: &str) {
        for v in self {
            v.set_symbol(symbol);
        }
    }
}

/// Sets each value's symbol from its key in a symbol-keyed response map.
pub(crate) fn with_symbols<V: SetSymbol>(mut map: HashMap<String, V>) -> HashMap<String, V> {
    for (symbol, v) in map.iter_mut() {
        v.set_symbol(symbol);
    }
    map
}

/// A security handed out in a reorganization: `new_rate` shares for every `source_rate` held.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CorporateActionStockMovement {
    pub symbol: String,
    pub cusip: String,
    pub isin: Option<String>,
    pub new_rate: String,
    pub source_rate: String,
}

/// The corporate action a [`CorporateActionEvent`] is about. One type holds the fields of every
/// kind; which are set depends on `event_type`. Rates and prices are decimal strings, unlike the
/// numbers `get_corporate_actions` returns.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CorporateActionEventDetails {
    /// ID of the corporate action, the same across its events.
    pub id: Uuid,
    pub process_date: Date,
    pub currency: Option<String>,
    pub symbol: Option<String>,
    pub cusip: Option<String>,
    pub isin: Option<String>,
    pub ex_date: Option<Date>,
    pub record_date: Option<Date>,
    pub payable_date: Option<Date>,
    pub effective_date: Option<Date>,
    /// Rights distributions.
    pub expiration_date: Option<Date>,
    pub due_bill_on_date: Option<Date>,
    pub due_bill_off_date: Option<Date>,
    pub due_bill_redemption_date: Option<Date>,
    pub rate: Option<String>,
    /// Stock dividends: `0.05` for a 5% dividend, where `rate` is `1.05`.
    pub additional_rate: Option<String>,
    /// Cash paid per share, in mergers and reorganizations that also pay stock.
    pub cash_rate: Option<String>,
    /// Capital gains distributions.
    pub long_term_rate: Option<String>,
    /// Capital gains distributions.
    pub short_term_rate: Option<String>,
    /// Cash dividends: outside the regular schedule.
    pub special: Option<bool>,
    /// Cash dividends: the issuer is not US-based.
    pub foreign: Option<bool>,
    /// Cash dividends.
    pub sub_type: Option<CashDividendSubType>,
    /// Before a split or name change.
    pub old_symbol: Option<String>,
    pub old_cusip: Option<String>,
    pub old_isin: Option<String>,
    pub old_rate: Option<String>,
    /// After a split or name change, or the security handed out.
    pub new_symbol: Option<String>,
    pub new_cusip: Option<String>,
    pub new_isin: Option<String>,
    pub new_rate: Option<String>,
    /// The security a spin-off or right comes from.
    pub source_symbol: Option<String>,
    pub source_cusip: Option<String>,
    pub source_isin: Option<String>,
    pub source_rate: Option<String>,
    /// The company being bought.
    pub acquiree_symbol: Option<String>,
    pub acquiree_cusip: Option<String>,
    pub acquiree_isin: Option<String>,
    pub acquiree_rate: Option<String>,
    /// The surviving company.
    pub acquirer_symbol: Option<String>,
    pub acquirer_cusip: Option<String>,
    pub acquirer_isin: Option<String>,
    pub acquirer_rate: Option<String>,
    /// The second security a unit splits into.
    pub alternate_symbol: Option<String>,
    pub alternate_cusip: Option<String>,
    pub alternate_isin: Option<String>,
    pub alternate_rate: Option<String>,
    /// Reorganizations: the securities handed out.
    pub stock_movements: Option<Vec<CorporateActionStockMovement>>,
    /// Equity partial calls: paid per called share.
    pub price: Option<String>,
    /// Equity partial calls.
    pub dividend_rate: Option<String>,
    /// Equity partial calls.
    pub lottery_type: Option<LotteryType>,
    /// Equity partial calls.
    pub lottery_date: Option<Date>,
    /// Equity partial calls.
    pub results_publication_date: Option<Date>,
}

/// A corporate action that was added, changed or removed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CorporateActionEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    /// When the event was emitted.
    pub at: Timestamp,
    pub action: CorporateActionEventAction,
    pub event_type: CorporateActionEventType,
    pub region: CorporateActionRegion,
    #[serde(rename = "ca")]
    pub corporate_action: Box<CorporateActionEventDetails>,
}
