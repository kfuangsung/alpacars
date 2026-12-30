use crate::broker::enums::*;
pub use crate::broker::requests::{
    AccountDrip, BankExtraFields, Identification, RebalanceCondition,
};
use crate::common::de::{decimal_string, empty_as_none};
use crate::trading::enums::{AccountStatus, TradeEvent};
use crate::trading::models::Order;
use jiff::{civil::Date, Timestamp};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Contact {
    pub email_address: String,
    pub phone_number: Option<String>,
    pub street_address: Vec<String>,
    pub unit: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Identity {
    pub given_name: Option<String>,
    pub middle_name: Option<String>,
    pub family_name: Option<String>,
    pub date_of_birth: Option<Date>,
    /// The raw `tax_id` is write-only: it is never returned, only its type.
    pub tax_id_type: Option<TaxIdType>,
    pub country_of_citizenship: Option<String>,
    pub country_of_birth: Option<String>,
    pub country_of_tax_residence: Option<String>,
    pub visa_type: Option<VisaType>,
    pub visa_expiration_date: Option<Date>,
    pub date_of_departure_from_usa: Option<Date>,
    pub permanent_resident: Option<bool>,
    pub funding_source: Option<Vec<FundingSource>>,
    pub annual_income_min: Option<String>,
    pub annual_income_max: Option<String>,
    pub liquid_net_worth_min: Option<String>,
    pub liquid_net_worth_max: Option<String>,
    pub total_net_worth_min: Option<String>,
    pub total_net_worth_max: Option<String>,
    pub employer_name: Option<String>,
    pub employer_address: Option<String>,
    pub employment_position: Option<String>,
    pub employment_status: Option<EmploymentStatus>,
    /// Only `id_type` is returned. Present for natural persons only; the tax ID is one entry.
    pub identifications: Option<Vec<Identification>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Disclosures {
    pub is_control_person: bool,
    pub is_affiliated_exchange_or_finra: bool,
    pub is_politically_exposed: bool,
    pub immediate_family_exposed: bool,
    pub is_affiliated_exchange_or_iiroc: Option<bool>,
    pub context: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Agreement {
    pub agreement: AgreementType,
    pub signed_at: Option<Timestamp>,
    pub ip_address: Option<String>,
    pub revision: Option<String>,
}

/// An agreement recorded through `POST /v1/agreements`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SignedAgreement {
    pub party_id: Uuid,
    pub agreement: SignedAgreementType,
    pub signed_at: Timestamp,
    pub ip_address: String,
    /// Set for per-account agreements.
    pub account_id: Option<Uuid>,
    pub revision: Option<String>,
    pub signer_party_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TrustedContact {
    pub given_name: Option<String>,
    pub family_name: Option<String>,
    pub email_address: Option<String>,
    pub phone_number: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub street_address: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountDocument {
    pub document_type: Option<DocumentType>,
    pub document_sub_type: Option<String>,
    pub content: Option<String>,
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Account {
    pub id: Uuid,
    pub account_number: Option<String>,
    pub status: AccountStatus,
    pub crypto_status: Option<AccountStatus>,
    pub kyc_results: Option<serde_json::Value>,
    pub currency: Option<String>,
    pub last_equity: Option<String>,
    pub created_at: Option<Timestamp>,
    pub contact: Option<Contact>,
    pub identity: Option<Identity>,
    pub disclosures: Option<Disclosures>,
    pub agreements: Option<Vec<Agreement>>,
    pub documents: Option<Vec<AccountDocument>>,
    pub trusted_contact: Option<TrustedContact>,
    pub enabled_assets: Option<Vec<String>>,
    pub account_type: Option<AccountType>,
    pub trading_configurations: Option<serde_json::Value>,
    pub allow_instant_ach: Option<bool>,
    pub instant_ach_blocked: Option<bool>,
    /// Returned once dividend reinvestment has been enabled at least once.
    pub drip: Option<AccountDrip>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeDocument {
    pub id: Uuid,
    pub account_id: Option<Uuid>,
    /// The API's key is `type`; `document_type` is still accepted.
    #[serde(alias = "type")]
    pub document_type: Option<TradeDocumentType>,
    /// The API's key is `sub_type` (e.g. `1099-Comp`); `document_sub_type` is still accepted.
    #[serde(alias = "sub_type")]
    pub document_sub_type: Option<String>,
    pub name: Option<String>,
    pub date: Option<Date>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ACHRelationship {
    pub id: Uuid,
    pub account_id: Option<Uuid>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub status: ACHRelationshipStatus,
    pub account_owner_name: Option<String>,
    pub bank_account_type: Option<BankAccountType>,
    pub bank_account_number: Option<String>,
    pub bank_routing_number: Option<String>,
    pub nickname: Option<String>,
    pub processor_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Bank {
    pub id: Uuid,
    pub account_id: Option<Uuid>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub status: Option<BankStatus>,
    pub name: Option<String>,
    pub bank_code: Option<String>,
    pub bank_code_type: Option<BankCodeType>,
    pub account_number: Option<String>,
    pub extra_fields: Option<BankExtraFields>,
    pub country: Option<String>,
    pub state_province: Option<String>,
    pub postal_code: Option<String>,
    pub city: Option<String>,
    pub street_address: Option<String>,
}

/// A simulated incoming wire, returned by `simulate_incoming_wire` (sandbox only).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SimulatedIncomingWire {
    pub id: Uuid,
    pub amount: String,
    pub currency: String,
    pub status: TransferStatus,
    /// Destination account number.
    pub account_number: String,
    /// Your 4-character correspondent code.
    pub correspondent: String,
    pub wire_instructions: String,
    /// When the wire was created. The API spells this key `create_at`.
    pub create_at: Timestamp,
    /// Not populated yet: always the zero time `0001-01-01T00:00:00Z`.
    pub batch_processed_at: Timestamp,
    /// Echo of the request's `delay_until`.
    pub delay_until: Option<Timestamp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Transfer {
    pub id: Uuid,
    pub account_id: Option<Uuid>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub relationship_id: Option<Uuid>,
    pub bank_id: Option<Uuid>,
    pub r#type: Option<TransferType>,
    pub status: Option<TransferStatus>,
    pub amount: Option<String>,
    pub direction: Option<TransferDirection>,
    pub reason: Option<String>,
    pub hold_until: Option<Timestamp>,
    pub additional_information: Option<String>,
    /// Wire transfers only.
    pub requested_amount: Option<String>,
    pub fee: Option<String>,
    /// Wire transfers only.
    pub fee_payment_method: Option<FeePaymentMethod>,
    pub instant_amount: Option<String>,
    /// IRA accounts only.
    pub ira: Option<TransferIraDetails>,
}

/// IRA distribution details of a transfer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransferIraDetails {
    pub distribution_reason: Option<String>,
    pub tax_year: Option<String>,
    pub fed_withholding_pct: Option<String>,
    pub fed_withholding_amount: Option<String>,
    pub state_withholding_pct: Option<String>,
    pub state_withholding_amount: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Journal {
    pub id: Uuid,
    pub to_account: Option<Uuid>,
    pub from_account: Option<Uuid>,
    pub entry_type: Option<JournalEntryType>,
    pub symbol: Option<String>,
    pub qty: Option<String>,
    pub price: Option<String>,
    pub status: Option<JournalStatus>,
    pub settle_date: Option<Date>,
    pub system_date: Option<Date>,
    pub net_amount: Option<String>,
    pub description: Option<String>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BatchJournalEntry {
    pub to_account: Uuid,
    pub amount: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BatchJournalResponse {
    pub journals: Vec<Journal>,
}

/// One allocation in a portfolio or run, as returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PortfolioWeight {
    #[serde(rename = "type")]
    pub weight_type: WeightType,
    /// `None` for a cash weight.
    pub symbol: Option<String>,
    pub percent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Portfolio {
    pub id: Uuid,
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<PortfolioStatus>,
    pub cooldown_days: Option<u32>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub weights: Option<Vec<PortfolioWeight>>,
    /// Conditions that trigger an automatic rebalance; empty when there are none.
    #[serde(default)]
    pub rebalance_conditions: Vec<RebalanceCondition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Subscription {
    pub id: Uuid,
    pub account_id: Option<Uuid>,
    pub portfolio_id: Option<Uuid>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub last_rebalanced_at: Option<Timestamp>,
    /// `None` for subscriptions created before trade markers existed; their orders stay
    /// unmarked.
    pub trade_marker: Option<TradeMarker>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RebalancingRun {
    pub id: Uuid,
    pub account_id: Option<Uuid>,
    /// `None` for a manual (one-off) run, which carries its own `weights`.
    pub portfolio_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub run_type: Option<RunType>,
    pub initiated_from: Option<RunInitiatedFrom>,
    pub status: Option<RunStatus>,
    pub reason: Option<String>,
    pub weights: Option<Vec<PortfolioWeight>>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub canceled_at: Option<Timestamp>,
    pub orders: Option<Vec<Order>>,
    pub failed_orders: Option<Vec<serde_json::Value>>,
    pub skipped_orders: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ListRunsResponse {
    pub runs: Vec<RebalancingRun>,
    /// Offset to pass as the next request's `page_token`; `None` when there are no more runs.
    /// Set only when the page is full.
    pub next_page_token: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CIPInfo {
    pub id: Uuid,
    pub account_id: Option<Uuid>,
    pub provider_name: Option<Vec<String>>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    pub kyc: Option<serde_json::Value>,
    pub document: Option<serde_json::Value>,
    pub photo: Option<serde_json::Value>,
    pub identity: Option<serde_json::Value>,
    pub watchlist: Option<serde_json::Value>,
}

pub use crate::trading::models::{
    AccountActivity, Asset, Calendar, Clock, ClosePositionResponse, NonTradeActivity,
    OptionContract, Position, TokenizationMintResponse, TokenizationRequest, TradeAccount,
    TradeActivity, Watchlist,
};
pub use crate::trading::requests::{
    GetAssetsRequest, GetCalendarRequest, GetTokenizationRequestsRequest, TokenizationMintRequest,
};

// ── ACATS (Beta) ─────────────────────────────────────────────────────────────

/// An incoming or outgoing ACATS transfer. May include transfers not initiated through the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcatsTransfer {
    pub acats_id: Uuid,
    pub account_id: Uuid,
    pub account_number: String,
    pub account_name: Option<String>,
    pub account_type: Option<AcatsAccountType>,
    pub contra_account_number: String,
    pub contra_broker_number: String,
    pub contra_broker_name: Option<String>,
    pub contra_broker_type: Option<AcatsContraBrokerType>,
    pub transfer_type: AcatsDtccTransferType,
    pub direction: AcatsTransferDirection,
    pub status: AcatsStatusDetails,
    pub rejection_details: Option<AcatsRejectionDetails>,
    /// Decimal string.
    pub total_transfer_value: Option<String>,
    /// DTCC transfer identifier; empty until the transfer is acknowledged.
    pub transfer_identifier: Option<String>,
    pub original_transfer_identifier: Option<String>,
    pub ip_address: Option<String>,
    pub created_at: Timestamp,
    pub settlement_date: Option<Timestamp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcatsStatusDetails {
    pub transfer_status: Option<AcatsTransferStatus>,
    pub dtcc_status: Option<AcatsDtccStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcatsRejectionDetails {
    pub rejection_reason: Option<AcatsRejectionReason>,
    pub rejection_message: Option<String>,
}

/// One page of ACATS transfers. Pass `page_token_next` back as `page_token` for the next page.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcatsListTransfersResponse {
    pub transfers: Vec<AcatsTransfer>,
    pub page_token_next: Option<String>,
    pub page_token_previous: Option<String>,
    pub pending_transfers: Option<i32>,
}

/// Returned (HTTP 202) when an incoming transfer is accepted for processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcatsInitiateTransferResponse {
    pub acats_id: Uuid,
}

/// One asset on an ACATS transfer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcatsAsset {
    pub asset_class: AcatsAssetClass,
    pub asset_description: String,
    pub status: AcatsAssetStatus,
    pub position: AcatsPosition,
    pub symbol: Option<String>,
    pub cusip: Option<String>,
    /// Deprecated by Alpaca (removed 2027-02-04); use `symbol` or `cusip`.
    pub isin: Option<String>,
    /// Decimal string.
    pub qty: Option<String>,
    /// Decimal string.
    pub amount: Option<String>,
    pub currency_code: Option<String>,
    pub rejection_message: Option<String>,
}

/// A valid contra party, from the latest ACATS Participant Master File.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AcatsContraBroker {
    pub name: String,
    /// DTCC participant number.
    pub number: String,
    #[serde(rename = "type")]
    pub broker_type: AcatsContraBrokerType,
}

/// A correspondent's just-in-time (JIT) daily net buying limit and what is using it. Amounts
/// are decimals.
///
/// For equities, read `currencies`: Alpaca keeps the top-level amounts only for backward
/// compatibility. For crypto, the top-level amounts are the limit.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JitDailyTradingLimit {
    pub correspondent: String,
    /// Buying stops once `in_use_limit` reaches this.
    pub daily_net_limit: String,
    /// What counts against the limit now: `executed_buys` - `executed_sells` + `open_buys`,
    /// plus `cash_held` when present. Resets at 8 PM ET.
    pub in_use_limit: String,
    pub executed_buys: String,
    pub executed_sells: String,
    pub open_buys: String,
    /// For information: does not reduce `in_use_limit` until executed.
    pub open_sells: String,
    /// Reserved for cash-secured puts. `None` for correspondents without US options.
    pub cash_held: Option<String>,
    /// One entry per configured currency, sorted by code. `None` for crypto.
    pub currencies: Option<Vec<JitCurrencyLimit>>,
}

/// The JIT daily limit for one asset currency, in that currency. Amounts are decimals.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JitCurrencyLimit {
    pub currency: String,
    /// Buying in this currency stops once `in_use_limit` reaches this; `"0"` is a limit of zero.
    pub daily_net_limit: String,
    /// What counts against the limit now: `executed_buys` - `executed_sells` + `open_buys`,
    /// plus `cash_held` when present. Resets at 8 PM ET.
    pub in_use_limit: String,
    pub executed_buys: String,
    pub executed_sells: String,
    pub open_buys: String,
    /// For information: does not reduce `in_use_limit` until executed.
    pub open_sells: String,
    /// Reserved for cash-secured puts. `None` for correspondents without US options.
    pub cash_held: Option<String>,
}

/// An instant funding or JIT settlement.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Settlement {
    pub id: Uuid,
    pub status: SettlementStatus,
    /// A decimal.
    pub total_amount: String,
    /// Instant funding only: the interest accrued on the settled transfers, a decimal.
    pub interest_amount: Option<String>,
    /// JIT only.
    pub currency: Option<String>,
    pub asset_class: Option<JitAssetClass>,
    pub source_account_number: Option<String>,
    pub additional_info: Option<String>,
    /// Why the settlement failed.
    pub reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub completed_at: Option<Timestamp>,
}

/// Settlements, newest first. `next_page_token` is set only when the request had a `limit` and
/// more remain.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SettlementsResponse {
    pub settlements: Vec<Settlement>,
    pub next_page_token: Option<String>,
}

/// A change to an account's cash interest program.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountCashInterestEvent {
    pub currency: Option<String>,
    pub status_from: Option<String>,
    pub status_to: Option<String>,
    pub apr_tier_name_from: Option<String>,
    pub apr_tier_name_to: Option<String>,
}

/// A change to an account's fully paid securities lending (FPSL) in one market.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountFpslMarketEvent {
    pub status_from: Option<String>,
    pub status_to: Option<String>,
    pub tier_from: Option<String>,
    pub tier_to: Option<String>,
}

/// A change to an account's fully paid securities lending (FPSL).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountFpslEvent {
    #[serde(rename = "US")]
    pub us: Option<AccountFpslMarketEvent>,
}

/// A change to an account's approved options level.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OptionsApprovalEvent {
    pub approved_level_from: Option<u32>,
    pub approved_level_to: Option<u32>,
}

/// Result of an account's KYC checks. The keys of the maps are reason identifiers such as
/// `IDENTITY_VERIFICATION`; Alpaca sends an empty object as each value.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KycResults {
    #[serde(default, deserialize_with = "empty_as_none")]
    pub summary: Option<KycSummary>,
    pub accept: Option<BTreeMap<String, serde_json::Value>>,
    pub indeterminate: Option<BTreeMap<String, serde_json::Value>>,
    pub reject: Option<BTreeMap<String, serde_json::Value>>,
    pub additional_information: Option<String>,
}

/// The old and new value of an account setting.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdminConfigurationChange {
    /// `None` when the setting had its default value.
    #[serde(default, deserialize_with = "decimal_string")]
    pub from: Option<String>,
    #[serde(default, deserialize_with = "decimal_string")]
    pub to: Option<String>,
}

/// Why an account may only close positions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RestrictToLiquidationReasons {
    pub ach_return: Option<bool>,
    pub position_to_equity_ratio: Option<bool>,
    pub unspecified: Option<bool>,
}

/// Changes to the settings Alpaca or the broker puts on an account. Only what changed is set, and
/// a flag holds its new value.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdminConfigurationsEvent {
    pub allow_instant_ach: Option<bool>,
    pub disable_algodash_access: Option<bool>,
    pub disable_api_key: Option<bool>,
    pub disable_crypto: Option<bool>,
    pub disable_day_trading: Option<bool>,
    pub disable_fractional: Option<bool>,
    pub disable_shorting: Option<bool>,
    pub incoming_transfers_blocked: Option<bool>,
    pub outgoing_transfers_blocked: Option<bool>,
    pub acct_daily_transfer_limit: Option<AdminConfigurationChange>,
    pub max_margin_multiplier: Option<AdminConfigurationChange>,
    pub max_options_trading_level: Option<AdminConfigurationChange>,
    pub restrict_to_liquidation_reasons: Option<RestrictToLiquidationReasons>,
}

/// A change to an account. Only the parts that changed are set.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccountStatusEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_ulid: String,
    /// Kept by Alpaca for backward compatibility and not sent to new partners; use `event_ulid`.
    pub event_id: Option<u64>,
    pub at: Timestamp,
    pub account_id: Uuid,
    pub account_number: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub status_from: Option<AccountStatus>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub status_to: Option<AccountStatus>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub crypto_status_from: Option<AccountStatus>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub crypto_status_to: Option<AccountStatus>,
    pub reason: Option<String>,
    /// The account was blocked (`true`) or unblocked (`false`).
    pub account_blocked: Option<bool>,
    /// Trading was blocked (`true`) or allowed again (`false`).
    pub trading_blocked: Option<bool>,
    pub kyc_results: Option<KycResults>,
    pub options: Option<OptionsApprovalEvent>,
    pub cash_interest: Option<AccountCashInterestEvent>,
    pub fpsl: Option<AccountFpslEvent>,
    pub admin_configurations: Option<AdminConfigurationsEvent>,
}

/// A non-trading activity such as a journal, fee, dividend or interest payment.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NonTradingActivityEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_ulid: String,
    /// Kept by Alpaca for backward compatibility and not sent to new partners; use `event_ulid`.
    pub event_id: Option<u64>,
    pub at: Timestamp,
    pub id: Uuid,
    pub account_id: Uuid,
    /// For example `JNLC`, `FEE`, `INT` or `DIVNRA`.
    pub entry_type: String,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub status: Option<NonTradingActivityStatus>,
    /// Empty when there is none.
    pub description: String,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub symbol: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub cusip: Option<String>,
    /// Decimal string; `0` for cash.
    #[serde(default, deserialize_with = "decimal_string")]
    pub qty: Option<String>,
    #[serde(default, deserialize_with = "decimal_string")]
    pub price: Option<String>,
    #[serde(default, deserialize_with = "decimal_string")]
    pub per_share_amount: Option<String>,
    /// Decimal string; `0` when it does not apply.
    #[serde(default, deserialize_with = "decimal_string")]
    pub net_amount: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub settle_date: Option<Date>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub system_date: Option<Date>,
}

/// A change of a journal's status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JournalStatusEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    pub at: Timestamp,
    pub journal_id: Uuid,
    pub entry_type: JournalEntryType,
    /// `None` on a journal's first event.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub status_from: Option<JournalStatus>,
    pub status_to: JournalStatus,
    pub description: Option<String>,
    pub idempotency_key: Option<Uuid>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub idempotency_key_type: Option<IdempotencyKeyType>,
    /// Why a journal submitted in a batch failed.
    pub batch_error_message: Option<String>,
}

/// A change of a journal's status, from the v1 stream. [`JournalStatusEvent`] replaces it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LegacyJournalStatusEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_ulid: String,
    /// Kept by Alpaca for backward compatibility and not sent to new partners; use `event_ulid`.
    pub event_id: Option<u64>,
    pub at: Timestamp,
    pub journal_id: Uuid,
    pub entry_type: JournalEntryType,
    /// `None` on a journal's first event.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub status_from: Option<JournalStatus>,
    pub status_to: JournalStatus,
}

/// A change of a transfer's status.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransferStatusEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_ulid: String,
    /// Kept by Alpaca for backward compatibility and not sent to new partners; use `event_ulid`.
    pub event_id: Option<u64>,
    pub at: Timestamp,
    pub account_id: Uuid,
    pub transfer_id: Uuid,
    /// `None` on a transfer's first event.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub status_from: Option<TransferStatus>,
    pub status_to: TransferStatus,
}

/// A change of the status of a transfer, bank or funding wallet. The statuses depend on
/// `entity_type`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FundingStatusEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    pub at: Timestamp,
    pub account_id: Uuid,
    pub correspondent: String,
    pub entity_type: FundingEntityType,
    pub entity_id: Uuid,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub status_from: Option<String>,
    pub status_to: String,
    /// For example why a bank was rejected.
    pub reason: Option<String>,
}

/// One leg's execution in a multi-leg options [`TradeUpdateEvent`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeUpdateEventLeg {
    pub order_id: Option<Uuid>,
    pub execution_id: Option<Uuid>,
    pub symbol: Option<String>,
    pub qty: Option<String>,
    pub price: Option<String>,
    pub timestamp: Option<Timestamp>,
    /// Negative on a bust. A later event can list the same execution again, so key commissions by
    /// `execution_id` rather than adding them up.
    pub commission: Option<String>,
}

/// An order event of any account.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TradeUpdateEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    /// When the event was emitted.
    pub at: Timestamp,
    pub event: TradeEvent,
    pub account_id: Uuid,
    pub order: Order,
    /// Depends on `event`: for example the time of the fill.
    pub timestamp: Option<Timestamp>,
    /// `None` on multi-leg options.
    pub execution_id: Option<Uuid>,
    /// The execution a `TradeBust` or `TradeCorrect` applies to.
    pub previous_execution_id: Option<Uuid>,
    /// Shares in this execution; can be negative on a bust.
    pub qty: Option<String>,
    pub price: Option<String>,
    /// The position after a fill, negative when short.
    pub position_qty: Option<String>,
    /// The position in each leg after a multi-leg options fill, by contract symbol.
    pub position_qtys: Option<HashMap<String, String>>,
    /// The executions of a multi-leg options fill.
    pub legs: Option<Vec<TradeUpdateEventLeg>>,
    pub settle_date: Option<Date>,
    pub swap_rate: Option<String>,
    /// Why the event occurred, when a reason applies: for example `CORPORATE_ACTION`.
    pub reason: Option<String>,
}

/// The ACATS transfer an admin action is about.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdminActionAcatsStatusDetails {
    pub transfer_direction: AdminActionAcatsTransferDirection,
    pub transfer_type: AdminActionAcatsTransferType,
    pub transfer_status: String,
    pub dtcc_status: Option<String>,
    pub dtcc_reject_reason: Option<String>,
    pub rejection_message: Option<String>,
    pub broker_name: Option<String>,
    pub broker_number: Option<String>,
}

/// Details of an [`AdminActionEvent`]. Which fields are set depends on its `action_type`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdminActionContext {
    /// Liquidation.
    pub symbol: Option<String>,
    /// Liquidation.
    pub requested_qty: Option<String>,
    /// Liquidation.
    pub available_qty: Option<String>,
    /// Liquidation.
    pub reason: Option<String>,
    /// Liquidation.
    pub error: Option<String>,
    /// Transaction cancel.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub transaction_id: Option<Uuid>,
    /// Transaction cancel.
    pub external_id: Option<String>,
    /// Transaction cancel.
    pub entry_type: Option<String>,
    /// ACATS status.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub acats_id: Option<Uuid>,
    /// ACATS status.
    pub transfer_identifier: Option<String>,
    /// ACATS status.
    pub status_details: Option<AdminActionAcatsStatusDetails>,
    /// Any other field, such as those of a note.
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

/// An action Alpaca staff or systems took, such as a liquidation or a note.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AdminActionEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    pub at: Timestamp,
    #[serde(rename = "type")]
    pub action_type: AdminActionType,
    pub category: AdminActionCategory,
    pub correspondent: String,
    pub belongs_to_kind: AdminActionBelongsToKind,
    /// ID of what the action was taken on.
    pub belongs_to_id_reference: String,
    pub created_by_kind: AdminActionCreatedByKind,
    /// ID of who took the action.
    pub created_by_id_reference: String,
    pub note: String,
    pub visibility: AdminActionVisibility,
    /// The event this one replaces.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub replaces_event_id: Option<String>,
    pub context: Option<AdminActionContext>,
}

/// Details of an [`IpoEvent`]. Which fields are set depends on its `verb`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IpoEventPayload {
    /// Offering and update.
    pub name: Option<String>,
    /// Offering and update.
    pub ticker_symbol: Option<String>,
    /// Offering and update.
    pub min_price: Option<String>,
    /// Offering and update.
    pub max_price: Option<String>,
    /// Offering and update.
    pub available_to_order: Option<String>,
    /// Offering and update.
    pub source: Option<String>,
    /// Prospectus, 60-minute mail and allocation.
    pub subject: Option<String>,
    /// Prospectus.
    pub prospectus_url: Option<String>,
    /// 60-minute mail: when the window closes.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub sixty_minute_expiration_time: Option<Timestamp>,
    /// Allocation.
    pub cusip_id: Option<String>,
    /// Allocation.
    pub final_price: Option<String>,
    /// Allocation.
    pub allocated_shares: Option<String>,
    /// Allocation.
    pub allocated_amount: Option<String>,
    /// Any field not listed here.
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

/// A step in an IPO offering.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct IpoEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    /// When the event was emitted.
    pub at: Timestamp,
    /// When Alpaca received it.
    pub received_at: Timestamp,
    pub verb: IpoEventVerb,
    pub offering_reference: String,
    /// Only on an `Allocation`.
    pub account_id: Option<Uuid>,
    /// Only on an `Allocation`.
    pub correspondent: Option<String>,
    /// `None` on an `OfferingCancellation`.
    pub payload: Option<IpoEventPayload>,
}

/// A change to a rebalancing portfolio or run.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RebalancerEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    pub at: Timestamp,
    pub event_type: RebalancerEventType,
    /// Set on `PortfolioStatusChanged`.
    pub portfolio: Option<Portfolio>,
    /// Set on `RunCreated` and `RunStatusChanged`.
    pub run: Option<RebalancingRun>,
}

/// Notice that one of Alpaca's daily processes finished.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SystemEvent {
    /// ULID. Sorts by time; pass it to `EventRange::after` to resume.
    pub event_id: String,
    pub at: Timestamp,
    #[serde(rename = "type")]
    pub event_type: SystemEventType,
    /// The day the event is about.
    pub system_date: Date,
    pub description: String,
}
