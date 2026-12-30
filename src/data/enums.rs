use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Exchange {
    Z,
    I,
    M,
    U,
    L,
    W,
    X,
    B,
    D,
    J,
    P,
    Q,
    S,
    V,
    A,
    E,
    N,
    T,
    Y,
    C,
    H,
    K,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum DataFeed {
    Iex,
    Sip,
    #[serde(rename = "delayed_sip")]
    DelayedSip,
    Otc,
    Boats,
    Overnight,
    /// Bruce ATS, overnight and weekend US trading.
    Bruce,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Adjustment {
    Raw,
    Split,
    Dividend,
    #[serde(rename = "spin-off")]
    SpinOff,
    All,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum CryptoFeed {
    Us,
    /// Location values from the crypto market data reference (`crypto_historical_loc`).
    #[serde(rename = "us-1")]
    Us1,
    #[serde(rename = "us-2")]
    Us2,
    #[serde(rename = "eu-1")]
    Eu1,
    #[serde(rename = "bs-1")]
    Bs1,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum OptionsFeed {
    Opra,
    Indicative,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MostActivesBy {
    Volume,
    Trades,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MarketType {
    Stocks,
    Crypto,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum NewsImageSize {
    Thumb,
    Small,
    Large,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum CorporateActionsType {
    ReverseSplit,
    ForwardSplit,
    UnitSplit,
    CashDividend,
    StockDividend,
    SpinOff,
    CashMerger,
    StockMerger,
    StockAndCashMerger,
    Redemption,
    NameChange,
    WorthlessRemoval,
    RightsDistribution,
    CapitalGainsDistribution,
    PartialCall,
    Reorganization,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TimeFrameUnit {
    #[serde(rename = "Min")]
    Minute,
    #[serde(rename = "Hour")]
    Hour,
    #[serde(rename = "Day")]
    Day,
    #[serde(rename = "Week")]
    Week,
    #[serde(rename = "Month")]
    Month,
}

impl TimeFrameUnit {
    pub fn as_str(&self) -> &'static str {
        match self {
            TimeFrameUnit::Minute => "Min",
            TimeFrameUnit::Hour => "Hour",
            TimeFrameUnit::Day => "Day",
            TimeFrameUnit::Week => "Week",
            TimeFrameUnit::Month => "Month",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeFrame {
    pub amount: u32,
    pub unit: TimeFrameUnit,
}

impl TimeFrame {
    pub fn new(amount: u32, unit: TimeFrameUnit) -> Self {
        Self { amount, unit }
    }

    pub fn minute() -> Self {
        Self::new(1, TimeFrameUnit::Minute)
    }
    pub fn hour() -> Self {
        Self::new(1, TimeFrameUnit::Hour)
    }
    pub fn day() -> Self {
        Self::new(1, TimeFrameUnit::Day)
    }
    pub fn week() -> Self {
        Self::new(1, TimeFrameUnit::Week)
    }
    pub fn month() -> Self {
        Self::new(1, TimeFrameUnit::Month)
    }

    pub fn value(&self) -> String {
        format!("{}{}", self.amount, self.unit.as_str())
    }
}

impl serde::Serialize for TimeFrame {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.value())
    }
}

impl std::fmt::Display for TimeFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value())
    }
}

/// A stock trade's `u`: set only on a trade that was corrected or canceled after the fact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum StockTradeUpdate {
    /// The trade has been canceled.
    Canceled,
    /// The trade has been corrected; this record is no longer valid.
    Incorrect,
    /// This trade is the correction of an earlier, incorrect one.
    Corrected,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// A crypto trade's taker side (`tks`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TakerSide {
    #[serde(rename = "B")]
    Buy,
    #[serde(rename = "S")]
    Sell,
    /// The venue did not report the taker side (`-`).
    #[serde(rename = "-")]
    Unreported,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// How an event contract is priced and settled.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum EventContractType {
    Binary,
    Scalar,
    Multivariate,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// Lifecycle state of an event contract on its exchange.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum EventContractStatus {
    Inactive,
    Active,
    Closed,
    Settled,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// A source of non-US stock data. Each needs a subscription.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum GlobalStockFeed {
    /// London Stock Exchange, 15 minutes delayed: for historical data, `start` and `end` must
    /// be at least 15 minutes ago.
    DelayedXlon,
    /// EuroCTP, the official EU consolidated tape.
    Euroctp,
    /// Xetra.
    Xetr,
    /// Hong Kong Stock Exchange.
    Xhkg,
    /// London Stock Exchange. Without real-time access, the limit of `DelayedXlon` applies.
    Xlon,
    /// Saudi Exchange (Tadawul).
    Xsau,
}

impl GlobalStockFeed {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::DelayedXlon => "delayed_xlon",
            Self::Euroctp => "euroctp",
            Self::Xetr => "xetr",
            Self::Xhkg => "xhkg",
            Self::Xlon => "xlon",
            Self::Xsau => "xsau",
        }
    }
}

/// Kind of a [`CorporateActionEvent`](crate::data::models::CorporateActionEvent).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CorporateActionEventType {
    #[serde(rename = "capital_gains_distribution_corporateaction_event")]
    CapitalGainsDistribution,
    #[serde(rename = "cash_dividend_corporateaction_event")]
    CashDividend,
    #[serde(rename = "cash_merger_corporateaction_event")]
    CashMerger,
    #[serde(rename = "equity_partial_call_corporateaction_event")]
    EquityPartialCall,
    #[serde(rename = "forward_split_corporateaction_event")]
    ForwardSplit,
    #[serde(rename = "name_change_corporateaction_event")]
    NameChange,
    #[serde(rename = "redemption_corporateaction_event")]
    Redemption,
    #[serde(rename = "reorganization_corporateaction_event")]
    Reorganization,
    #[serde(rename = "reverse_split_corporateaction_event")]
    ReverseSplit,
    #[serde(rename = "rights_distribution_corporateaction_event")]
    RightsDistribution,
    #[serde(rename = "spin_off_corporateaction_event")]
    SpinOff,
    #[serde(rename = "stock_and_cash_merger_corporateaction_event")]
    StockAndCashMerger,
    #[serde(rename = "stock_dividend_corporateaction_event")]
    StockDividend,
    #[serde(rename = "stock_merger_corporateaction_event")]
    StockMerger,
    #[serde(rename = "unit_split_corporateaction_event")]
    UnitSplit,
    #[serde(rename = "worthless_removal_corporateaction_event")]
    WorthlessRemoval,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// What happened to the corporate action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CorporateActionEventAction {
    #[serde(rename = "insert")]
    Insert,
    #[serde(rename = "update")]
    Update,
    #[serde(rename = "delete")]
    Delete,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// Market of a corporate action, and the filter on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CorporateActionRegion {
    /// Every market. Only a filter; no event has it.
    #[serde(rename = "all")]
    All,
    #[serde(rename = "us")]
    Us,
    #[serde(rename = "non_us")]
    NonUs,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// Sub-classification of a cash dividend.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CashDividendSubType {
    #[serde(rename = "interest")]
    Interest,
    #[serde(rename = "return_of_capital")]
    ReturnOfCapital,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}

/// How the shares called in an equity partial call were allocated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LotteryType {
    #[serde(rename = "original")]
    Original,
    #[serde(rename = "supplemental")]
    Supplemental,
    /// A value this version of the crate does not recognize yet. Alpaca adds values over
    /// time; this keeps such responses parseable. Not meaningful to send in a request.
    #[serde(other)]
    Unknown,
}
