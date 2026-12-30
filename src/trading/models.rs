use crate::common::de::empty_as_none;
use crate::trading::enums::*;
use jiff::{civil::Date, Timestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Asset {
    pub id: Uuid,
    #[serde(rename = "class")]
    pub asset_class: AssetClass,
    pub exchange: AssetExchange,
    pub symbol: String,
    pub name: Option<String>,
    pub status: AssetStatus,
    pub tradable: bool,
    pub marginable: bool,
    pub shortable: bool,
    pub borrow_status: Option<BorrowStatus>,
    pub fractionable: bool,
    pub min_order_size: Option<f64>,
    pub min_trade_increment: Option<f64>,
    pub price_increment: Option<f64>,
    /// Deprecated by Alpaca in favor of `margin_requirement_long` / `margin_requirement_short`.
    pub maintenance_margin_requirement: Option<f64>,
    /// Margin requirement percentage for long positions (equities only), as a decimal string.
    pub margin_requirement_long: Option<String>,
    /// Margin requirement percentage for short positions (equities only), as a decimal string.
    pub margin_requirement_short: Option<String>,
    pub attributes: Option<Vec<AssetAttribute>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UsdPositionValues {
    pub avg_entry_price: String,
    pub market_value: String,
    pub cost_basis: String,
    pub unrealized_pl: String,
    pub unrealized_plpc: String,
    pub unrealized_intraday_pl: String,
    pub unrealized_intraday_plpc: String,
    pub current_price: String,
    pub lastday_price: String,
    pub change_today: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Position {
    pub asset_id: Uuid,
    pub symbol: String,
    pub exchange: AssetExchange,
    pub asset_class: AssetClass,
    pub asset_marginable: Option<bool>,
    pub avg_entry_price: String,
    pub qty: String,
    pub side: PositionSide,
    pub market_value: Option<String>,
    pub cost_basis: String,
    pub unrealized_pl: Option<String>,
    pub unrealized_plpc: Option<String>,
    pub unrealized_intraday_pl: Option<String>,
    pub unrealized_intraday_plpc: Option<String>,
    pub current_price: Option<String>,
    pub lastday_price: Option<String>,
    pub change_today: Option<String>,
    pub swap_rate: Option<String>,
    pub avg_entry_swap_rate: Option<String>,
    pub prev_swap_rate: Option<String>,
    pub usd: Option<UsdPositionValues>,
    pub qty_available: Option<String>,
    /// The event contract outcome held; `None` for other asset classes.
    pub event_outcome: Option<EventOutcome>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TakeProfitSpec {
    pub limit_price: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct StopLossSpec {
    pub stop_price: String,
    pub limit_price: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Order {
    pub id: Uuid,
    pub client_order_id: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub submitted_at: Option<Timestamp>,
    pub filled_at: Option<Timestamp>,
    pub expired_at: Option<Timestamp>,
    /// When the order expires: the request's `expires_at` for `gtd`, otherwise set by Alpaca
    /// from the time in force and the asset's trading session.
    pub expires_at: Option<Timestamp>,
    /// Broker API: when cancellation was requested.
    pub cancel_requested_at: Option<Timestamp>,
    pub canceled_at: Option<Timestamp>,
    pub failed_at: Option<Timestamp>,
    pub replaced_at: Option<Timestamp>,
    pub replaced_by: Option<Uuid>,
    pub replaces: Option<Uuid>,
    /// `None` on the parent of a multi-leg (`mleg`) order, which the API reports as `""`.
    #[serde(default, deserialize_with = "empty_string_as_none")]
    pub asset_id: Option<Uuid>,
    pub symbol: Option<String>,
    pub asset_class: Option<AssetClass>,
    pub notional: Option<String>,
    pub qty: Option<String>,
    pub ratio_qty: Option<String>,
    pub filled_qty: Option<String>,
    pub filled_avg_price: Option<String>,
    pub order_class: OrderClass,
    pub order_type: Option<OrderType>,
    #[serde(rename = "type")]
    pub order_type_v2: Option<OrderType>,
    pub side: Option<OrderSide>,
    pub time_in_force: TimeInForce,
    pub limit_price: Option<String>,
    pub stop_price: Option<String>,
    pub status: OrderStatus,
    pub extended_hours: bool,
    pub legs: Option<Vec<Order>>,
    pub trail_percent: Option<String>,
    pub trail_price: Option<String>,
    pub hwm: Option<String>,
    pub subtag: Option<String>,
    pub source: Option<String>,
    pub position_intent: Option<PositionIntent>,
    /// Shared by every order in the same `bracket`, `oto` or `oco` order, including legs and
    /// replacements. Use it to associate legs on the trade-updates stream, where `legs` is
    /// not populated. `None` for other orders.
    pub group_id: Option<Uuid>,
    /// This order's role within its group; `None` whenever `group_id` is.
    pub group_role: Option<OrderGroupRole>,
    /// Broker API: the dollar commission charged on this order.
    pub commission: Option<String>,
    /// Broker API: how `commission` was specified.
    pub commission_type: Option<CommissionType>,
    /// Broker API, deprecated by Alpaca in favour of `commission_type: Bps`.
    pub commission_bps: Option<String>,
    /// Broker API: the order's settlement currency; `None` when it has none.
    pub settlement_currency: Option<String>,
    /// Broker API: exchange rate of an order in a local currency account.
    pub swap_rate: Option<String>,
    /// Broker API: currency conversion fee, in basis points.
    pub swap_fee_bps: Option<String>,
    /// Broker API: the order's amounts in US dollars, for a local currency account.
    pub usd: Option<serde_json::Value>,
    /// The event contract outcome traded; `None` for other asset classes.
    pub event_outcome: Option<EventOutcome>,
    /// Who initiated the order. `None` for orders created before Alpaca added the field
    /// (December 2026) and for rebalancing run orders.
    pub origin: Option<OrderOrigin>,
    /// Why Alpaca initiated the order; set only when `origin` is `Broker`.
    pub broker_reason: Option<BrokerReason>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ClosePositionResponse {
    pub order_id: Option<Uuid>,
    pub status: Option<u16>,
    pub symbol: Option<String>,
    pub body: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CancelOrderResponse {
    pub id: Uuid,
    pub status: u16,
    pub body: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortfolioHistory {
    pub timestamp: Vec<i64>,
    pub equity: Vec<Option<f64>>,
    pub profit_loss: Vec<Option<f64>>,
    pub profit_loss_pct: Vec<Option<f64>>,
    pub base_value: Option<f64>,
    pub base_value_asof: Option<String>,
    pub timeframe: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WatchlistAsset {
    pub id: Uuid,
    pub symbol: String,
    pub name: Option<String>,
    #[serde(rename = "class")]
    pub asset_class: Option<AssetClass>,
    pub exchange: Option<AssetExchange>,
    pub status: Option<AssetStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Watchlist {
    pub id: Uuid,
    pub name: String,
    pub account_id: Option<Uuid>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub assets: Option<Vec<WatchlistAsset>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Clock {
    pub timestamp: Timestamp,
    pub is_open: bool,
    pub next_open: Timestamp,
    pub next_close: Timestamp,
}

/// The state of one market, from the multi-market clock.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketClock {
    pub market: Market,
    /// The time on the clock.
    pub timestamp: Timestamp,
    pub is_market_day: bool,
    pub next_market_open: Timestamp,
    pub next_market_close: Timestamp,
    pub phase: MarketPhase,
    /// When the current phase ends.
    pub phase_until: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketClocksResponse {
    pub clocks: Vec<MarketClock>,
}

/// Market calendar for one market (`GET /v3/calendar/{market}`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketCalendar {
    pub market: Market,
    pub calendar: Vec<MarketCalendarDay>,
}

/// A market, identified by acronym, MIC and/or BIC.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Market {
    pub acronym: String,
    pub name: String,
    /// IANA timezone, e.g. `America/New_York`.
    pub timezone: String,
    pub mic: Option<String>,
    pub bic: Option<String>,
}

/// One trading day. Session times are absolute instants; overnight, pre-, post-market and lunch
/// sessions are `None` where the market has none.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MarketCalendarDay {
    pub date: Date,
    pub core_start: Timestamp,
    pub core_end: Timestamp,
    pub pre_start: Option<Timestamp>,
    pub pre_end: Option<Timestamp>,
    pub post_start: Option<Timestamp>,
    pub post_end: Option<Timestamp>,
    pub lunch_start: Option<Timestamp>,
    pub lunch_end: Option<Timestamp>,
    /// Start of the overnight session, on the previous calendar day.
    pub overnight_start: Option<Timestamp>,
    pub overnight_end: Option<Timestamp>,
    pub settlement_date: Option<Date>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Calendar {
    pub date: Date,
    pub open: String,
    pub close: String,
    pub session_open: Option<String>,
    pub session_close: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeAccount {
    pub id: Uuid,
    /// `null` for some accounts, per the Trading API reference.
    pub account_number: Option<String>,
    pub status: AccountStatus,
    pub crypto_status: Option<AccountStatus>,
    pub currency: Option<String>,
    pub buying_power: Option<String>,
    pub regt_buying_power: Option<String>,
    pub effective_buying_power: Option<String>,
    pub non_marginable_buying_power: Option<String>,
    pub options_buying_power: Option<String>,
    pub cash: Option<String>,
    pub accrued_fees: Option<String>,
    pub pending_transfer_in: Option<String>,
    pub portfolio_value: Option<String>,
    pub trading_blocked: Option<bool>,
    pub transfers_blocked: Option<bool>,
    pub account_blocked: Option<bool>,
    pub created_at: Option<Timestamp>,
    pub trade_suspended_by_user: Option<bool>,
    pub multiplier: Option<String>,
    pub shorting_enabled: Option<bool>,
    pub equity: Option<String>,
    pub last_equity: Option<String>,
    pub long_market_value: Option<String>,
    pub short_market_value: Option<String>,
    pub initial_margin: Option<String>,
    pub maintenance_margin: Option<String>,
    pub last_maintenance_margin: Option<String>,
    pub sma: Option<String>,
    pub options_approved_level: Option<i32>,
    pub options_trading_level: Option<i32>,
}

/// Also the body of `update_account_configurations`, so unlike the other models it is not
/// `#[non_exhaustive]`: callers build it, typically as `AccountConfiguration { .., ..current }`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountConfiguration {
    pub trade_confirm_email: Option<TradeConfirmationEmail>,
    pub suspend_trade: Option<bool>,
    pub no_shorting: Option<bool>,
    pub fractional_trading: Option<bool>,
    pub max_margin_multiplier: Option<String>,
    pub max_options_trading_level: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeActivity {
    pub id: String,
    pub activity_type: ActivityType,
    pub transaction_time: Option<Timestamp>,
    pub order_id: Option<Uuid>,
    pub symbol: Option<String>,
    pub side: Option<TradeActivitySide>,
    pub qty: Option<String>,
    pub price: Option<String>,
    pub cum_qty: Option<String>,
    pub leaves_qty: Option<String>,
    pub order_status: Option<OrderStatus>,
    #[serde(rename = "type")]
    pub trade_type: Option<TradeActivityType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NonTradeActivity {
    pub id: String,
    pub activity_type: ActivityType,
    pub date: Option<Date>,
    pub net_amount: Option<String>,
    pub symbol: Option<String>,
    pub qty: Option<String>,
    pub per_share_amount: Option<String>,
    pub description: Option<String>,
    pub status: Option<NonTradeActivityStatus>,
    pub currency: Option<String>,
}

/// One account activity: a fill (`activity_type: FILL`) or any other, non-trade, activity.
///
/// Deserialization picks the variant from `activity_type`. Both activity shapes have only
/// `id` and `activity_type` as required fields, so trying them in order (`#[serde(untagged)]`)
/// would classify every activity as a trade.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum AccountActivity {
    Trade(TradeActivity),
    NonTrade(NonTradeActivity),
}

impl<'de> Deserialize<'de> for AccountActivity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let value = serde_json::Value::deserialize(deserializer)?;
        let activity = if value.get("activity_type").and_then(|t| t.as_str()) == Some("FILL") {
            serde_json::from_value(value).map(AccountActivity::Trade)
        } else {
            serde_json::from_value(value).map(AccountActivity::NonTrade)
        };
        activity.map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeUpdate {
    pub event: TradeEvent,
    pub order: Order,
    pub timestamp: Option<Timestamp>,
    pub position_qty: Option<String>,
    pub price: Option<String>,
    pub qty: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CorporateActionAnnouncement {
    /// The reference marks no field required, and its own examples omit `id`.
    pub id: Option<Uuid>,
    /// One reference example spells this `corporate_actions_id`; both are accepted.
    #[serde(alias = "corporate_actions_id")]
    pub corporate_action_id: Option<String>,
    pub ca_type: Option<CorporateActionType>,
    pub ca_sub_type: Option<CorporateActionSubType>,
    pub initiating_symbol: Option<String>,
    pub initiating_original_cusip: Option<String>,
    pub target_symbol: Option<String>,
    pub target_original_cusip: Option<String>,
    pub declaration_date: Option<Date>,
    pub ex_date: Option<Date>,
    pub effective_date: Option<Date>,
    pub record_date: Option<Date>,
    pub payable_date: Option<Date>,
    pub cash: Option<String>,
    pub old_rate: Option<String>,
    pub new_rate: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionContract {
    pub id: Uuid,
    pub symbol: String,
    pub name: Option<String>,
    pub status: Option<AssetStatus>,
    pub tradable: Option<bool>,
    pub expiration_date: Option<Date>,
    pub root_symbol: Option<String>,
    pub underlying_symbol: Option<String>,
    pub underlying_asset_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub contract_type: Option<ContractType>,
    pub style: Option<ExerciseStyle>,
    pub strike_price: Option<String>,
    pub multiplier: Option<String>,
    pub size: Option<String>,
    pub open_interest: Option<String>,
    pub open_interest_date: Option<Date>,
    pub close_price: Option<String>,
    pub close_price_date: Option<Date>,
    /// Penny Program Indicator: whether the contract is eligible for penny price increments.
    pub ppind: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionContractsResponse {
    pub option_contracts: Vec<OptionContract>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Locate {
    pub id: String,
    pub symbol: String,
    pub status: LocateStatus,
    pub requested_qty: i64,
    pub located_qty: Option<i64>,
    pub located_price: Option<String>,
    pub total_fee: Option<String>,
    pub limit_price: Option<String>,
    pub all_or_none: bool,
    /// Machine-readable rejection reason, e.g. `inventory_unavailable`.
    ///
    /// Left untyped: Alpaca adds values over time (most recently
    /// `quote_unavailable` and `idempotency_key_conflict` in July 2026) and an
    /// enum without a catch-all variant would fail to deserialize on the next one.
    pub rejection_reason: Option<String>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocateQuote {
    pub symbol: String,
    pub available_qty: i64,
    pub price: Option<String>,
    pub quoted_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LocateQuoteError {
    pub symbol: String,
    /// One of `symbol_not_found`, `easy_to_borrow`, `threshold_security`,
    /// `corporate_action`, `quote_unavailable`. Left untyped for the same
    /// reason as [`Locate::rejection_reason`].
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListLocatesResponse {
    pub locates: Vec<Locate>,
    pub next_page_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListLocateQuotesResponse {
    pub quotes: Vec<LocateQuote>,
    pub errors: Option<Vec<LocateQuoteError>>,
}

/// A request to mint or redeem a tokenized asset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TokenizationRequest {
    /// Unique identifier of the tokenization request, assigned by Alpaca.
    pub tokenization_request_id: String,
    pub status: TokenizationRequestStatus,
    #[serde(rename = "type")]
    pub request_type: TokenizationRequestType,
    pub underlying_symbol: String,
    pub token_symbol: String,
    pub qty: String,
    pub created_at: Timestamp,
    pub updated_at: Option<Timestamp>,
    pub issuer: TokenizationIssuer,
    pub network: TokenizationNetwork,
    /// Authorized Participant-supplied label for this request.
    pub client_request_id: Option<String>,
    /// Alpaca account UUID of the Authorized Participant.
    pub client_account_id: Option<Uuid>,
    /// Issuer-side account identifier of the Authorized Participant.
    pub client_external_account_id: Option<String>,
    /// Unique identifier of the request set by the issuer.
    pub issuer_request_id: Option<String>,
    pub fees: Option<String>,
    /// Transaction hash of the completed request on the blockchain.
    pub tx_hash: Option<String>,
    /// State of the underlying share transfer; `None` when the request has none (for
    /// example, one rejected during validation).
    pub transfer_status: Option<TokenizationTransferStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TokenizationMintResponse {
    pub tokenization_request_id: String,
    pub status: TokenizationRequestStatus,
    pub underlying_symbol: String,
    pub token_symbol: String,
    pub qty: String,
    pub created_at: Timestamp,
    pub issuer: TokenizationIssuer,
    pub network: TokenizationNetwork,
}

/// Deserializes an optional value whose absence the API sometimes encodes as `""` (for example
/// `asset_id` on a multi-leg parent order).
fn empty_string_as_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match Option::<String>::deserialize(deserializer)? {
        None => Ok(None),
        Some(s) if s.is_empty() => Ok(None),
        Some(s) => s.parse().map(Some).map_err(serde::de::Error::custom),
    }
}

/// The instrument an [`ActivityEvent`]'s `qty` counts.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActivityEventAsset {
    /// Asset ID, or the contract ID for options. Only on trades.
    pub id: Option<Uuid>,
    pub symbol: Option<String>,
    pub cusip: Option<String>,
    /// Only on trades.
    pub isin: Option<String>,
}

/// Details of a trade [`ActivityEvent`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeActivityDetails {
    /// For options, the contract ID.
    pub asset_id: Uuid,
    pub symbol: String,
    pub side: OrderSide,
    pub execution_type: ActivityExecutionType,
    pub order_id: Uuid,
    pub order_status: OrderStatus,
    pub client_order_id: Option<String>,
    /// Total filled quantity on the order.
    pub cum_qty: String,
    /// Quantity of the order still unfilled.
    pub leaves_qty: String,
    pub commission: Option<String>,
    pub cusip: Option<String>,
    pub settlement_currency: Option<String>,
}

/// Details of an [`ActivityEvent`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ActivityEventDetails {
    Trade(Box<TradeActivityDetails>),
    /// Every other activity. The reference defines over 40 shapes, chosen by `activity_type` and
    /// `activity_subtype`, so the fields are left as JSON.
    NonTrade(serde_json::Map<String, serde_json::Value>),
}

/// An account activity: a trade, or a non-trade activity such as a dividend, fee or transfer.
/// Decimals are strings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActivityEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    /// When the event was emitted.
    pub at: Timestamp,
    /// `TRD` for a trade, otherwise a non-trade type such as `FEE`.
    pub activity_type: String,
    /// For example `ACATSOUT` or `DTCCOUT` on a transfer fee.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub activity_subtype: Option<String>,
    /// The execution ID of a trade, or the transaction ID of any other activity.
    pub ref_id: Uuid,
    /// The `ref_id` of the activity this one corrects or cancels.
    pub previous_id: Option<Uuid>,
    /// For example `executed`.
    pub status: String,
    pub executed_at: Timestamp,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub settle_date: Option<Date>,
    pub currency: String,
    pub qty: Option<String>,
    pub price: Option<String>,
    /// Positive or negative.
    pub net_amount: Option<String>,
    /// What `qty` counts. `None` when `qty` is zero or absent, and on older activities.
    pub asset: Option<ActivityEventAsset>,
    /// Exchange rate of a trade.
    pub swap_rate: Option<String>,
    /// Currency conversion fee of a trade, in basis points.
    pub swap_fee_bps: Option<String>,
    pub details: Option<ActivityEventDetails>,
}
