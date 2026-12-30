use crate::broker::enums::JitAssetClass;
use crate::broker::models::*;
use crate::broker::requests::*;
use crate::common::client::{base_url, RestClient};
use crate::common::events::{EventRange, EventStream};
use crate::error::AlpacaError;
use crate::trading::enums::ActivityType;
use crate::trading::models::{
    ActivityEvent, Asset, Calendar, Clock, ClosePositionResponse, MarketCalendar,
    MarketClocksResponse, Order, Position, TradeAccount, Watchlist,
};
use crate::trading::requests::{GetMarketCalendarRequest, GetMarketClocksRequest};
use futures_util::StreamExt;
use uuid::Uuid;

/// Async client for the Alpaca Broker API.
///
/// Supports both sandbox and production environments.
/// All methods are async and return `Result<T, AlpacaError>`.
#[derive(Clone)]
pub struct BrokerClient {
    client: RestClient,
}

impl BrokerClient {
    /// Create a new BrokerClient.
    ///
    /// Set `sandbox = true` for the sandbox environment.
    pub fn new(api_key: &str, secret_key: &str, sandbox: bool) -> Result<Self, AlpacaError> {
        let url = if sandbox {
            base_url::BROKER_SANDBOX
        } else {
            base_url::BROKER_PRODUCTION
        };
        Ok(Self {
            client: RestClient::new(
                Some(api_key.to_string()),
                Some(secret_key.to_string()),
                None,
                url.to_string(),
                "v1".to_string(),
                true, // basic auth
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
                "v1".to_string(),
                true, // basic auth
            )?,
        })
    }

    // ── Accounts ──────────────────────────────────────────────────────────────

    pub async fn create_account(
        &self,
        data: &CreateAccountRequest,
    ) -> Result<Account, AlpacaError> {
        self.client.post("/accounts", Some(data)).await
    }

    pub async fn get_account_by_id(&self, account_id: &Uuid) -> Result<Account, AlpacaError> {
        self.client
            .get(&format!("/accounts/{}", account_id), None::<&()>)
            .await
    }

    pub async fn update_account(
        &self,
        account_id: &Uuid,
        data: &UpdateAccountRequest,
    ) -> Result<Account, AlpacaError> {
        self.client
            .patch(&format!("/accounts/{}", account_id), Some(data))
            .await
    }

    /// Close an account (`POST /v1/accounts/{account_id}/actions/close`).
    pub async fn close_account(&self, account_id: &Uuid) -> Result<(), AlpacaError> {
        self.client
            .post_void(
                &format!("/accounts/{}/actions/close", account_id),
                None::<&()>,
            )
            .await
    }

    pub async fn list_accounts(
        &self,
        filter: Option<&ListAccountsRequest>,
    ) -> Result<Vec<Account>, AlpacaError> {
        self.client.get("/accounts", filter).await
    }

    /// Trading details (balances, buying power, configuration) for an account
    /// (`GET /v1/trading/accounts/{account_id}/account`).
    pub async fn get_trading_account(
        &self,
        account_id: &Uuid,
    ) -> Result<TradeAccount, AlpacaError> {
        self.client
            .get(
                &format!("/trading/accounts/{}/account", account_id),
                None::<&()>,
            )
            .await
    }

    // ── Agreements ────────────────────────────────────────────────────────────

    /// Sign a party-level or per-account agreement for an existing party
    /// (`POST /v1/agreements`), e.g. a `certifications_and_resolutions_statement` that was
    /// not included at party creation.
    ///
    /// Errors from this endpoint use `{error, error_description}` (e.g. `party_not_found`)
    /// rather than `{code, message}`, so they surface as [`AlpacaError::Api`] with `code: 0`
    /// and the raw response body as `message`.
    pub async fn create_agreement(
        &self,
        data: &CreateAgreementRequest,
    ) -> Result<SignedAgreement, AlpacaError> {
        self.client.post("/agreements", Some(data)).await
    }

    // ── Documents ─────────────────────────────────────────────────────────────

    pub async fn upload_documents_to_account(
        &self,
        account_id: &Uuid,
        documents: &[UploadDocumentRequest],
    ) -> Result<(), AlpacaError> {
        self.client
            .post_void(
                &format!("/accounts/{}/documents/upload", account_id),
                Some(documents),
            )
            .await
    }

    pub async fn get_trade_documents_for_account(
        &self,
        account_id: &Uuid,
        filter: Option<&GetTradeDocumentsRequest>,
    ) -> Result<Vec<TradeDocument>, AlpacaError> {
        self.client
            .get(&format!("/accounts/{}/documents", account_id), filter)
            .await
    }

    /// Download an account document's PDF (`GET /v1/accounts/{account_id}/documents/{document_id}/download`).
    ///
    /// The API answers with a redirect to a pre-signed link, which is followed; the API's
    /// `Authorization` header is not forwarded to the file host.
    pub async fn download_trade_document_for_account(
        &self,
        account_id: &Uuid,
        document_id: &Uuid,
    ) -> Result<Vec<u8>, AlpacaError> {
        self.client
            .get_bytes(
                &format!(
                    "/accounts/{}/documents/{}/download",
                    account_id, document_id
                ),
                None::<&()>,
            )
            .await
    }

    // ── CIP Data ──────────────────────────────────────────────────────────────

    pub async fn get_cip_data_for_account_by_id(
        &self,
        account_id: &Uuid,
    ) -> Result<CIPInfo, AlpacaError> {
        self.client
            .get(&format!("/accounts/{}/cip", account_id), None::<&()>)
            .await
    }

    /// Submit CIP results from your KYC provider (`POST /v1/accounts/{account_id}/cip`).
    ///
    /// The API reference documents a `200` response without specifying its body, so any body
    /// is discarded.
    pub async fn upload_cip_data_for_account_by_id(
        &self,
        account_id: &Uuid,
        data: &serde_json::Value,
    ) -> Result<(), AlpacaError> {
        self.client
            .post_void(&format!("/accounts/{}/cip", account_id), Some(data))
            .await
    }

    // ── Activities ────────────────────────────────────────────────────────────

    /// List account activities. Set `account_id` on the filter to restrict to one account;
    /// leave it unset to query across all accounts.
    pub async fn get_account_activities(
        &self,
        filter: Option<&GetAccountActivitiesRequest>,
    ) -> Result<Vec<serde_json::Value>, AlpacaError> {
        self.client.get("/accounts/activities", filter).await
    }

    /// Account activities of one type (`GET /v1/accounts/activities/{activity_type}`).
    /// `filter.activity_types` and `filter.category` do not apply to this endpoint.
    pub async fn get_account_activities_by_type(
        &self,
        activity_type: &ActivityType,
        filter: Option<&GetAccountActivitiesRequest>,
    ) -> Result<Vec<serde_json::Value>, AlpacaError> {
        let activity_type = serde_json::to_value(activity_type)?;
        self.client
            .get(
                &format!(
                    "/accounts/activities/{}",
                    activity_type.as_str().unwrap_or_default()
                ),
                filter,
            )
            .await
    }

    // ── ACH Relationships ─────────────────────────────────────────────────────

    pub async fn create_ach_relationship_for_account(
        &self,
        account_id: &Uuid,
        data: &CreateACHRelationshipRequest,
    ) -> Result<ACHRelationship, AlpacaError> {
        self.client
            .post(
                &format!("/accounts/{}/ach_relationships", account_id),
                Some(data),
            )
            .await
    }

    pub async fn get_ach_relationships_for_account(
        &self,
        account_id: &Uuid,
        filter: Option<&GetACHRelationshipsRequest>,
    ) -> Result<Vec<ACHRelationship>, AlpacaError> {
        self.client
            .get(
                &format!("/accounts/{}/ach_relationships", account_id),
                filter,
            )
            .await
    }

    pub async fn delete_ach_relationship_for_account(
        &self,
        account_id: &Uuid,
        relationship_id: &Uuid,
    ) -> Result<(), AlpacaError> {
        self.client
            .delete_void(
                &format!(
                    "/accounts/{}/ach_relationships/{}",
                    account_id, relationship_id
                ),
                None::<&()>,
            )
            .await
    }

    // ── Banks ─────────────────────────────────────────────────────────────────

    pub async fn create_bank_for_account(
        &self,
        account_id: &Uuid,
        data: &CreateBankRequest,
    ) -> Result<Bank, AlpacaError> {
        self.client
            .post(
                &format!("/accounts/{}/recipient_banks", account_id),
                Some(data),
            )
            .await
    }

    pub async fn get_banks_for_account(
        &self,
        account_id: &Uuid,
        filter: Option<&GetBanksRequest>,
    ) -> Result<Vec<Bank>, AlpacaError> {
        self.client
            .get(&format!("/accounts/{}/recipient_banks", account_id), filter)
            .await
    }

    pub async fn delete_bank_for_account(
        &self,
        account_id: &Uuid,
        bank_id: &Uuid,
    ) -> Result<(), AlpacaError> {
        self.client
            .delete_void(
                &format!("/accounts/{}/recipient_banks/{}", account_id, bank_id),
                None::<&()>,
            )
            .await
    }

    // ── Transfers ─────────────────────────────────────────────────────────────

    /// Create an ACH or wire transfer (`POST /v1/accounts/{account_id}/transfers`).
    ///
    /// Pass an `idempotency_key` (Alpaca recommends one in production) to make retries safe:
    /// retrying with the same key and an identical request returns the original transfer
    /// instead of moving money twice. Reusing the key on this account with a different request
    /// fails with 422. Keys are case-sensitive, at most 36 characters (a UUIDv4 or UUIDv7 per
    /// logical transfer) and scoped to the account; a key is only stored once a transfer is
    /// created, so a retry after a failed request is processed as a new request.
    pub async fn create_transfer_for_account(
        &self,
        account_id: &Uuid,
        data: &CreateTransferRequest,
        idempotency_key: Option<&str>,
    ) -> Result<Transfer, AlpacaError> {
        let path = format!("/accounts/{}/transfers", account_id);
        match idempotency_key {
            Some(key) => {
                self.client
                    .post_with_headers(&path, Some(data), &[("Idempotency-Key", key)])
                    .await
            }
            None => self.client.post(&path, Some(data)).await,
        }
    }

    /// Simulate an incoming wire (`POST /v1/testing/incoming_wires`), to fund an account in
    /// **sandbox** without a real sending bank. Production returns 403.
    ///
    /// `wire_instructions` names the destination with an FFC string,
    /// `FFC <correspondent>-<account_number>`. The wire is created `QUEUED` and processed on
    /// a later worker run.
    pub async fn simulate_incoming_wire(
        &self,
        data: &CreateSimulatedIncomingWireRequest,
    ) -> Result<SimulatedIncomingWire, AlpacaError> {
        self.client
            .post("/testing/incoming_wires", Some(data))
            .await
    }

    pub async fn get_transfers_for_account(
        &self,
        account_id: &Uuid,
        filter: Option<&GetTransfersRequest>,
    ) -> Result<Vec<Transfer>, AlpacaError> {
        self.client
            .get(&format!("/accounts/{}/transfers", account_id), filter)
            .await
    }

    pub async fn cancel_transfer_for_account(
        &self,
        account_id: &Uuid,
        transfer_id: &Uuid,
    ) -> Result<(), AlpacaError> {
        self.client
            .delete_void(
                &format!("/accounts/{}/transfers/{}", account_id, transfer_id),
                None::<&()>,
            )
            .await
    }

    // ── Instant Funding & JIT ─────────────────────────────────────────────────

    /// The correspondent's just-in-time (JIT) daily trading limit and its real-time usage.
    /// Equities and options share one limit; crypto has its own. `None` means `UsEquity`.
    pub async fn get_jit_daily_trading_limit(
        &self,
        asset_class: Option<JitAssetClass>,
    ) -> Result<JitDailyTradingLimit, AlpacaError> {
        #[derive(serde::Serialize)]
        struct Params {
            asset_class: Option<JitAssetClass>,
        }
        self.client
            .get("/transfers/jit/limits", Some(&Params { asset_class }))
            .await
    }

    /// The correspondent's JIT settlements.
    pub async fn get_jit_settlements(
        &self,
        filter: Option<&ListSettlementsRequest>,
    ) -> Result<SettlementsResponse, AlpacaError> {
        self.client.get("/jit/settlements", filter).await
    }

    /// The correspondent's instant funding settlements.
    pub async fn get_instant_funding_settlements(
        &self,
        filter: Option<&ListSettlementsRequest>,
    ) -> Result<SettlementsResponse, AlpacaError> {
        self.client
            .get("/instant_funding/settlements", filter)
            .await
    }

    // ── Positions (per account) ───────────────────────────────────────────────

    pub async fn get_all_positions_for_account(
        &self,
        account_id: &Uuid,
    ) -> Result<Vec<Position>, AlpacaError> {
        self.client
            .get(
                &format!("/trading/accounts/{}/positions", account_id),
                None::<&()>,
            )
            .await
    }

    pub async fn get_open_position_for_account(
        &self,
        account_id: &Uuid,
        symbol_or_asset_id: &str,
    ) -> Result<Position, AlpacaError> {
        self.client
            .get(
                &format!(
                    "/trading/accounts/{}/positions/{}",
                    account_id, symbol_or_asset_id
                ),
                None::<&()>,
            )
            .await
    }

    pub async fn close_all_positions_for_account(
        &self,
        account_id: &Uuid,
        cancel_orders: Option<bool>,
    ) -> Result<Vec<ClosePositionResponse>, AlpacaError> {
        #[derive(serde::Serialize)]
        struct Params {
            #[serde(skip_serializing_if = "Option::is_none")]
            cancel_orders: Option<bool>,
        }
        self.client
            .delete(
                &format!("/trading/accounts/{}/positions", account_id),
                Some(&Params { cancel_orders }),
            )
            .await
    }

    pub async fn close_position_for_account(
        &self,
        account_id: &Uuid,
        symbol_or_asset_id: &str,
        close_options: Option<&ClosePositionRequest>,
    ) -> Result<Order, AlpacaError> {
        // qty / percentage are query parameters; a DELETE body is ignored by the API.
        self.client
            .delete(
                &format!(
                    "/trading/accounts/{}/positions/{}",
                    account_id, symbol_or_asset_id
                ),
                close_options,
            )
            .await
    }

    // ── Orders (per account) ──────────────────────────────────────────────────

    pub async fn submit_order_for_account(
        &self,
        account_id: &Uuid,
        order: &OrderRequest,
    ) -> Result<Order, AlpacaError> {
        self.client
            .post(
                &format!("/trading/accounts/{}/orders", account_id),
                Some(order),
            )
            .await
    }

    pub async fn get_orders_for_account(
        &self,
        account_id: &Uuid,
        filter: Option<&GetOrdersForAccountRequest>,
    ) -> Result<Vec<Order>, AlpacaError> {
        self.client
            .get(&format!("/trading/accounts/{}/orders", account_id), filter)
            .await
    }

    pub async fn get_order_for_account_by_id(
        &self,
        account_id: &Uuid,
        order_id: &Uuid,
    ) -> Result<Order, AlpacaError> {
        self.client
            .get(
                &format!("/trading/accounts/{}/orders/{}", account_id, order_id),
                None::<&()>,
            )
            .await
    }

    /// Look up an order by the `client_order_id` you assigned
    /// (`GET /v1/trading/accounts/{account_id}/orders:by_client_order_id`).
    pub async fn get_order_for_account_by_client_order_id(
        &self,
        account_id: &Uuid,
        client_order_id: &str,
    ) -> Result<Order, AlpacaError> {
        #[derive(serde::Serialize)]
        struct Params<'a> {
            client_order_id: &'a str,
        }
        self.client
            .get(
                &format!("/trading/accounts/{}/orders:by_client_order_id", account_id),
                Some(&Params { client_order_id }),
            )
            .await
    }

    /// Estimate a notional order without placing it
    /// (`POST /v1/trading/accounts/{account_id}/orders/estimation`).
    pub async fn estimate_order_for_account(
        &self,
        account_id: &Uuid,
        data: &EstimateOrderRequest,
    ) -> Result<Order, AlpacaError> {
        self.client
            .post(
                &format!("/trading/accounts/{}/orders/estimation", account_id),
                Some(data),
            )
            .await
    }

    pub async fn replace_order_for_account_by_id(
        &self,
        account_id: &Uuid,
        order_id: &Uuid,
        data: &ReplaceOrderRequest,
    ) -> Result<Order, AlpacaError> {
        self.client
            .patch(
                &format!("/trading/accounts/{}/orders/{}", account_id, order_id),
                Some(data),
            )
            .await
    }

    pub async fn cancel_orders_for_account(
        &self,
        account_id: &Uuid,
    ) -> Result<Vec<serde_json::Value>, AlpacaError> {
        self.client
            .delete(
                &format!("/trading/accounts/{}/orders", account_id),
                None::<&()>,
            )
            .await
    }

    pub async fn cancel_order_for_account_by_id(
        &self,
        account_id: &Uuid,
        order_id: &Uuid,
    ) -> Result<(), AlpacaError> {
        self.client
            .delete_void(
                &format!("/trading/accounts/{}/orders/{}", account_id, order_id),
                None::<&()>,
            )
            .await
    }

    // ── Journals ──────────────────────────────────────────────────────────────

    pub async fn create_journal(
        &self,
        data: &CreateJournalRequest,
    ) -> Result<Journal, AlpacaError> {
        self.client.post("/journals", Some(data)).await
    }

    pub async fn create_batch_journal(
        &self,
        data: &CreateBatchJournalRequest,
    ) -> Result<Vec<Journal>, AlpacaError> {
        self.client.post("/journals/batch", Some(data)).await
    }

    pub async fn create_reverse_batch_journal(
        &self,
        data: &CreateReverseBatchJournalRequest,
    ) -> Result<Vec<Journal>, AlpacaError> {
        self.client
            .post("/journals/reverse_batch", Some(data))
            .await
    }

    pub async fn get_journals(
        &self,
        filter: Option<&GetJournalsRequest>,
    ) -> Result<Vec<Journal>, AlpacaError> {
        self.client.get("/journals", filter).await
    }

    pub async fn get_journal_by_id(&self, journal_id: &Uuid) -> Result<Journal, AlpacaError> {
        self.client
            .get(&format!("/journals/{}", journal_id), None::<&()>)
            .await
    }

    /// Cancel a journal that is still `pending` or `queued`. An executed journal cannot be
    /// canceled; reverse it with a mirror journal instead.
    pub async fn cancel_journal_by_id(&self, journal_id: &Uuid) -> Result<(), AlpacaError> {
        self.client
            .delete_void(&format!("/journals/{}", journal_id), None::<&()>)
            .await
    }

    // ── Assets ────────────────────────────────────────────────────────────────

    pub async fn get_all_assets(
        &self,
        filter: Option<&GetAssetsRequest>,
    ) -> Result<Vec<Asset>, AlpacaError> {
        self.client.get("/assets", filter).await
    }

    pub async fn get_asset(&self, symbol_or_asset_id: &str) -> Result<Asset, AlpacaError> {
        self.client
            .get(&format!("/assets/{}", symbol_or_asset_id), None::<&()>)
            .await
    }

    // ── Clock & Calendar ──────────────────────────────────────────────────────

    pub async fn get_clock(&self) -> Result<Clock, AlpacaError> {
        self.client.get("/clock", None::<&()>).await
    }

    pub async fn get_calendar(
        &self,
        filters: Option<&GetCalendarRequest>,
    ) -> Result<Vec<Calendar>, AlpacaError> {
        self.client.get("/calendar", filters).await
    }

    /// Trading calendar for a market (`GET /v2/calendar/{market}`), with every session.
    /// `market` is a MIC, BIC or acronym such as `XNYS`, `LSE` or `XWBO`; see the Broker API
    /// reference for the full list.
    pub async fn get_market_calendar(
        &self,
        market: &str,
        filter: Option<&GetMarketCalendarRequest>,
    ) -> Result<MarketCalendar, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get(&format!("/calendar/{market}"), filter)
            .await
    }

    /// The clock of several markets (`GET /v2/clock`): the phase each is in, and when it next
    /// opens and closes.
    pub async fn get_market_clocks(
        &self,
        filter: Option<&GetMarketClocksRequest>,
    ) -> Result<MarketClocksResponse, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get("/clock", filter)
            .await
    }

    // ── Watchlists (per account) ──────────────────────────────────────────────

    pub async fn get_watchlists_for_account(
        &self,
        account_id: &Uuid,
    ) -> Result<Vec<Watchlist>, AlpacaError> {
        self.client
            .get(
                &format!("/trading/accounts/{}/watchlists", account_id),
                None::<&()>,
            )
            .await
    }

    pub async fn get_watchlist_for_account_by_id(
        &self,
        account_id: &Uuid,
        watchlist_id: &Uuid,
    ) -> Result<Watchlist, AlpacaError> {
        self.client
            .get(
                &format!(
                    "/trading/accounts/{}/watchlists/{}",
                    account_id, watchlist_id
                ),
                None::<&()>,
            )
            .await
    }

    pub async fn create_watchlist_for_account(
        &self,
        account_id: &Uuid,
        data: &CreateWatchlistRequest,
    ) -> Result<Watchlist, AlpacaError> {
        self.client
            .post(
                &format!("/trading/accounts/{}/watchlists", account_id),
                Some(data),
            )
            .await
    }

    /// Replaces the watchlist's name and symbols.
    pub async fn update_watchlist_for_account_by_id(
        &self,
        account_id: &Uuid,
        watchlist_id: &Uuid,
        data: &UpdateWatchlistRequest,
    ) -> Result<Watchlist, AlpacaError> {
        self.client
            .put(
                &format!(
                    "/trading/accounts/{}/watchlists/{}",
                    account_id, watchlist_id
                ),
                Some(data),
            )
            .await
    }

    pub async fn delete_watchlist_from_account_by_id(
        &self,
        account_id: &Uuid,
        watchlist_id: &Uuid,
    ) -> Result<(), AlpacaError> {
        self.client
            .delete_void(
                &format!(
                    "/trading/accounts/{}/watchlists/{}",
                    account_id, watchlist_id
                ),
                None::<&()>,
            )
            .await
    }

    // ── Portfolios (Rebalancing) ──────────────────────────────────────────────

    pub async fn create_portfolio(
        &self,
        data: &CreatePortfolioRequest,
    ) -> Result<Portfolio, AlpacaError> {
        self.client
            .post("/rebalancing/portfolios", Some(data))
            .await
    }

    pub async fn get_all_portfolios(
        &self,
        filter: Option<&GetPortfoliosRequest>,
    ) -> Result<Vec<Portfolio>, AlpacaError> {
        self.client.get("/rebalancing/portfolios", filter).await
    }

    pub async fn get_portfolio_by_id(&self, portfolio_id: &Uuid) -> Result<Portfolio, AlpacaError> {
        self.client
            .get(
                &format!("/rebalancing/portfolios/{}", portfolio_id),
                None::<&()>,
            )
            .await
    }

    pub async fn update_portfolio_by_id(
        &self,
        portfolio_id: &Uuid,
        data: &UpdatePortfolioRequest,
    ) -> Result<Portfolio, AlpacaError> {
        self.client
            .patch(
                &format!("/rebalancing/portfolios/{}", portfolio_id),
                Some(data),
            )
            .await
    }

    /// Archive (soft-delete) a portfolio.
    ///
    /// Only permitted when the portfolio has no active subscriptions. Archived
    /// portfolios are hidden from default list responses and cannot be used for
    /// new subscriptions, but may still be referenced as weights in other
    /// portfolios.
    pub async fn archive_portfolio_by_id(&self, portfolio_id: &Uuid) -> Result<(), AlpacaError> {
        self.client
            .delete_void(
                &format!("/rebalancing/portfolios/{}", portfolio_id),
                None::<&()>,
            )
            .await
    }

    // ── Subscriptions ─────────────────────────────────────────────────────────

    pub async fn create_subscription(
        &self,
        data: &CreateSubscriptionRequest,
    ) -> Result<Subscription, AlpacaError> {
        self.client
            .post("/rebalancing/subscriptions", Some(data))
            .await
    }

    /// List subscriptions (`GET /v1/rebalancing/subscriptions`), following `next_page_token`
    /// until every page has been fetched.
    pub async fn get_all_subscriptions(
        &self,
        filter: Option<&GetSubscriptionsRequest>,
    ) -> Result<Vec<Subscription>, AlpacaError> {
        #[derive(serde::Serialize)]
        struct Params<'a> {
            #[serde(flatten)]
            filter: Option<&'a GetSubscriptionsRequest>,
            /// An integer offset, unlike most Broker pagination tokens.
            #[serde(skip_serializing_if = "Option::is_none")]
            page_token: Option<u32>,
        }
        #[derive(serde::Deserialize)]
        struct Page {
            subscriptions: Option<Vec<Subscription>>,
            next_page_token: Option<u32>,
        }

        let mut params = Params {
            filter,
            page_token: None,
        };
        let mut result = Vec::new();
        loop {
            let page: Page = self
                .client
                .get("/rebalancing/subscriptions", Some(&params))
                .await?;
            result.extend(page.subscriptions.unwrap_or_default());
            match page.next_page_token {
                Some(offset) => params.page_token = Some(offset),
                None => break,
            }
        }
        Ok(result)
    }

    pub async fn get_subscription_by_id(
        &self,
        subscription_id: &Uuid,
    ) -> Result<Subscription, AlpacaError> {
        self.client
            .get(
                &format!("/rebalancing/subscriptions/{}", subscription_id),
                None::<&()>,
            )
            .await
    }

    pub async fn unsubscribe_account(&self, subscription_id: &Uuid) -> Result<(), AlpacaError> {
        self.client
            .delete_void(
                &format!("/rebalancing/subscriptions/{}", subscription_id),
                None::<&()>,
            )
            .await
    }

    // ── Rebalancing Runs ──────────────────────────────────────────────────────

    pub async fn create_manual_run(
        &self,
        data: &CreateRunRequest,
    ) -> Result<RebalancingRun, AlpacaError> {
        self.client.post("/rebalancing/runs", Some(data)).await
    }

    /// List rebalancing runs (`GET /v1/rebalancing/runs`): one page. When the page is full,
    /// pass its `next_page_token` back as `page_token` for the next one.
    pub async fn get_all_runs(
        &self,
        filter: Option<&GetRunsRequest>,
    ) -> Result<ListRunsResponse, AlpacaError> {
        self.client.get("/rebalancing/runs", filter).await
    }

    pub async fn get_run_by_id(&self, run_id: &Uuid) -> Result<RebalancingRun, AlpacaError> {
        self.client
            .get(&format!("/rebalancing/runs/{}", run_id), None::<&()>)
            .await
    }

    pub async fn cancel_run_by_id(&self, run_id: &Uuid) -> Result<(), AlpacaError> {
        self.client
            .delete_void(&format!("/rebalancing/runs/{}", run_id), None::<&()>)
            .await
    }

    // ── Options ───────────────────────────────────────────────────────────────

    pub async fn exercise_options_position_for_account_by_id(
        &self,
        account_id: &Uuid,
        symbol_or_contract_id: &str,
    ) -> Result<(), AlpacaError> {
        self.client
            .post_void(
                &format!(
                    "/trading/accounts/{}/positions/{}/exercise",
                    account_id, symbol_or_contract_id
                ),
                None::<&()>,
            )
            .await
    }

    /// Submit a do-not-exercise instruction for an account's option position, preventing
    /// automatic exercise at expiry
    /// (`POST /v1/trading/accounts/{account_id}/positions/{symbol_or_contract_id}/do-not-exercise`).
    pub async fn do_not_exercise_options_position_for_account(
        &self,
        account_id: &Uuid,
        symbol_or_contract_id: &str,
    ) -> Result<(), AlpacaError> {
        self.client
            .post_void(
                &format!(
                    "/trading/accounts/{}/positions/{}/do-not-exercise",
                    account_id, symbol_or_contract_id
                ),
                None::<&()>,
            )
            .await
    }

    // ── Tokenization ──────────────────────────────────────────────────────────

    /// Convert an account's underlying equity securities into a tokenized asset.
    ///
    /// With an `idempotency_key`, retries carrying the same key and an identical body return
    /// the original request instead of minting twice; the same key with a different body is
    /// rejected with 422. Use a fresh UUIDv4 or UUIDv7 per logical request — Alpaca is moving
    /// to a 36-character maximum.
    pub async fn mint_tokenized_asset_for_account(
        &self,
        account_id: &Uuid,
        data: &TokenizationMintRequest,
        idempotency_key: Option<&str>,
    ) -> Result<TokenizationMintResponse, AlpacaError> {
        let path = format!("/accounts/{}/tokenization/mint", account_id);
        match idempotency_key {
            Some(key) => {
                self.client
                    .post_with_headers(&path, Some(data), &[("Idempotency-Key", key)])
                    .await
            }
            None => self.client.post(&path, Some(data)).await,
        }
    }

    pub async fn get_tokenization_requests_for_account(
        &self,
        account_id: &Uuid,
        filter: Option<&GetTokenizationRequestsRequest>,
    ) -> Result<Vec<TokenizationRequest>, AlpacaError> {
        self.client
            .get(
                &format!("/accounts/{}/tokenization/requests", account_id),
                filter,
            )
            .await
    }

    pub async fn get_tokenization_request_for_account(
        &self,
        account_id: &Uuid,
        tokenization_request_id: &str,
    ) -> Result<TokenizationRequest, AlpacaError> {
        self.client
            .get(
                &format!(
                    "/accounts/{}/tokenization/requests/{}",
                    account_id, tokenization_request_id
                ),
                None::<&()>,
            )
            .await
    }

    /// Look up a tokenization request by the `client_request_id` supplied at mint time.
    ///
    /// When several requests share a `client_request_id`, the most recently created wins.
    pub async fn get_tokenization_request_for_account_by_client_request_id(
        &self,
        account_id: &Uuid,
        client_request_id: &str,
    ) -> Result<TokenizationRequest, AlpacaError> {
        #[derive(serde::Serialize)]
        struct Params<'a> {
            client_request_id: &'a str,
        }
        self.client
            .get(
                &format!(
                    "/accounts/{}/tokenization/requests:by_client_request_id",
                    account_id
                ),
                Some(&Params { client_request_id }),
            )
            .await
    }

    /// Look up a tokenization request by the issuer-assigned `issuer_request_id`.
    ///
    /// Broker API only; the Trading API has no equivalent.
    pub async fn get_tokenization_request_for_account_by_issuer_request_id(
        &self,
        account_id: &Uuid,
        issuer_request_id: &str,
    ) -> Result<TokenizationRequest, AlpacaError> {
        #[derive(serde::Serialize)]
        struct Params<'a> {
            issuer_request_id: &'a str,
        }
        self.client
            .get(
                &format!(
                    "/accounts/{}/tokenization/requests:by_issuer_request_id",
                    account_id
                ),
                Some(&Params { issuer_request_id }),
            )
            .await
    }

    // ── ACATS (Beta) ──────────────────────────────────────────────────────────
    //
    // Served under /v1beta1/acats. These endpoints are in Beta at Alpaca and may change.

    fn acats(&self) -> RestClient {
        self.client.with_api_version("v1beta1")
    }

    /// Initiate an incoming ACATS transfer into `account_id` (Beta). Full and partial transfers
    /// of US equities and cash are supported. Alpaca answers with HTTP 202; the transfer can
    /// take some time to appear in the list endpoints.
    pub async fn initiate_acats_transfer(
        &self,
        account_id: &Uuid,
        data: &AcatsInitiateTransferRequest,
    ) -> Result<AcatsInitiateTransferResponse, AlpacaError> {
        self.acats()
            .post(&format!("/acats/{}", account_id), Some(data))
            .await
    }

    /// List incoming and outgoing ACATS transfers across all accounts (Beta), one page at a
    /// time. The list may include transfers not initiated through the API.
    pub async fn list_acats_transfers(
        &self,
        filter: Option<&ListAcatsTransfersRequest>,
    ) -> Result<AcatsListTransfersResponse, AlpacaError> {
        self.acats().get("/acats", filter).await
    }

    /// List ACATS transfers where `account_id` was one of the parties (Beta), one page at a
    /// time.
    pub async fn list_acats_transfers_for_account(
        &self,
        account_id: &Uuid,
        filter: Option<&ListAcatsTransfersForAccountRequest>,
    ) -> Result<AcatsListTransfersResponse, AlpacaError> {
        self.acats()
            .get(&format!("/acats/{}", account_id), filter)
            .await
    }

    /// Get one ACATS transfer (Beta).
    pub async fn get_acats_transfer(
        &self,
        account_id: &Uuid,
        acats_id: &Uuid,
    ) -> Result<AcatsTransfer, AlpacaError> {
        self.acats()
            .get(&format!("/acats/{}/{}", account_id, acats_id), None::<&()>)
            .await
    }

    /// List the assets on an ACATS transfer (Beta). Only available for partial transfers, and
    /// for transfers where the deliverer has already responded with its asset list; the list
    /// can change as the transfer is updated.
    pub async fn list_acats_transfer_assets(
        &self,
        account_id: &Uuid,
        acats_id: &Uuid,
    ) -> Result<Vec<AcatsAsset>, AlpacaError> {
        self.acats()
            .get(
                &format!("/acats/{}/{}/assets", account_id, acats_id),
                None::<&()>,
            )
            .await
    }

    /// List valid contra brokers and banks from the latest ACATS Participant Master File
    /// (Beta).
    pub async fn list_acats_contra_brokers(&self) -> Result<Vec<AcatsContraBroker>, AlpacaError> {
        #[derive(serde::Deserialize)]
        struct Wrapper {
            brokers: Option<Vec<AcatsContraBroker>>,
        }
        let resp: Wrapper = self
            .acats()
            .get("/acats/contrabrokers", None::<&()>)
            .await?;
        Ok(resp.brokers.unwrap_or_default())
    }

    // ── Event streams (SSE) ───────────────────────────────────────────────────
    //
    // The v1 streams take the ULID ends of an `EventRange` as `since_ulid`/`until_ulid`; their
    // `since_id`/`until_id` are the integer IDs Alpaca removes on 2027-02-15.

    /// Stream account changes: status, KYC results, blocks and settings
    /// (`GET /v1/events/accounts/status`).
    pub async fn get_account_status_events(
        &self,
        filter: Option<&AccountStatusEventsRequest>,
    ) -> Result<EventStream<AccountStatusEvent>, AlpacaError> {
        self.client
            .get_events("/events/accounts/status", v1_event_query(filter)?.as_ref())
            .await
    }

    /// Stream non-trading activities (`GET /v1/events/nta`).
    pub async fn get_non_trading_activity_events(
        &self,
        filter: Option<&NonTradingActivityEventsRequest>,
    ) -> Result<EventStream<NonTradingActivityEvent>, AlpacaError> {
        self.client
            .get_events("/events/nta", v1_event_query(filter)?.as_ref())
            .await
    }

    /// Stream transfer status changes (`GET /v1/events/transfers/status`). Alpaca marks this stream
    /// as legacy; [`Self::get_funding_status_events`] also covers banks and funding wallets.
    pub async fn get_transfer_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<TransferStatusEvent>, AlpacaError> {
        self.client
            .get_events("/events/transfers/status", v1_event_query(range)?.as_ref())
            .await
    }

    /// Stream journal status changes from the v1 stream (`GET /v1/events/journals/status`), which
    /// Alpaca marks as legacy. Prefer [`Self::get_journal_events`].
    pub async fn get_legacy_journal_events(
        &self,
        filter: Option<&JournalEventsRequest>,
    ) -> Result<EventStream<LegacyJournalStatusEvent>, AlpacaError> {
        self.client
            .get_events("/events/journals/status", v1_event_query(filter)?.as_ref())
            .await
    }

    /// Stream journal status changes (`GET /v2/events/journals/status`).
    pub async fn get_journal_events(
        &self,
        filter: Option<&JournalEventsRequest>,
    ) -> Result<EventStream<JournalStatusEvent>, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get_events("/events/journals/status", filter)
            .await
    }

    /// Stream status changes of transfers, banks and funding wallets
    /// (`GET /v2/events/funding/status`).
    pub async fn get_funding_status_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<FundingStatusEvent>, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get_events("/events/funding/status", range)
            .await
    }

    /// Stream order events of every account (`GET /v2/events/trades`).
    pub async fn get_trade_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<TradeUpdateEvent>, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get_events("/events/trades", range)
            .await
    }

    /// Stream actions Alpaca staff and systems take (`GET /v2/events/admin-actions`).
    pub async fn get_admin_action_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<AdminActionEvent>, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get_events("/events/admin-actions", range)
            .await
    }

    /// Stream IPO offerings and allocations (`GET /v2/events/ipos`).
    pub async fn get_ipo_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<IpoEvent>, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get_events("/events/ipos", range)
            .await
    }

    /// Stream changes to rebalancing portfolios and runs (`GET /v2/events/rebalancer`).
    pub async fn get_rebalancer_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<RebalancerEvent>, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get_events("/events/rebalancer", range)
            .await
    }

    /// Stream notices that end-of-day balances and positions are ready (`GET /v2/events/system`).
    pub async fn get_system_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<SystemEvent>, AlpacaError> {
        self.client
            .with_api_version("v2")
            .get_events("/events/system", range)
            .await
    }

    /// Stream activities of every account (`GET /v2beta1/events/activities`).
    pub async fn get_account_activity_events(
        &self,
        range: Option<&EventRange>,
    ) -> Result<EventStream<ActivityEvent>, AlpacaError> {
        self.client
            .with_api_version("v2beta1")
            .get_events("/events/activities", range)
            .await
    }

    /// Fetch one activity event again by its ULID
    /// (`GET /v2beta1/accounts/{account_id}/events/activities/{event_id}`).
    pub async fn get_account_activity_event(
        &self,
        account_id: &Uuid,
        event_id: &str,
    ) -> Result<ActivityEvent, AlpacaError> {
        let mut events = self
            .client
            .with_api_version("v2beta1")
            .get_events(
                &format!("/accounts/{account_id}/events/activities/{event_id}"),
                None::<&()>,
            )
            .await?;
        events.next().await.unwrap_or_else(|| {
            Err(AlpacaError::Stream {
                code: 0,
                msg: "the response held no event".to_string(),
            })
        })
    }
}

/// The query of a v1 event stream, with the ends of its `EventRange` under their v1 names.
fn v1_event_query<Q: serde::Serialize>(
    filter: Option<&Q>,
) -> Result<Option<serde_json::Value>, AlpacaError> {
    let mut query = filter.map(serde_json::to_value).transpose()?;
    if let Some(query) = query.as_mut().and_then(|q| q.as_object_mut()) {
        for (from, to) in [("since_id", "since_ulid"), ("until_id", "until_ulid")] {
            if let Some(value) = query.remove(from) {
                query.insert(to.to_string(), value);
            }
        }
    }
    Ok(query)
}
