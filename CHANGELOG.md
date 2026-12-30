# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `TradingClient::submit_order_once` requires a caller-supplied client order ID and reports ambiguous outcomes through `SubmissionUnknown`. `fixed_order_value` validates decimal increments without floating-point rounding.
- Single-page access for stock bars, trades, quotes and news supports checkpointed downloads.
- Optional WebSocket monitoring, timestamped market data, bounded queue configuration and opt-in reconnects for trade updates.

### Changed

- HTTPS and WebSockets now default to Rustls. Linux builds no longer require target OpenSSL libraries. AWS-LC still needs a C toolchain. WebSockets use bundled WebPKI roots. For the previous platform TLS behavior, set `default-features = false, features = ["native-tls"]`.
- Only GET requests retry HTTP 429 and 504. Writes no longer follow redirects or retry automatically. Only Basic-auth GET requests follow redirects, including broker document downloads.
- Market data reconnect policies now cover transient startup failures. Streams check subscription acknowledgments before reporting readiness.
- Stock bar, trade, quote and news collectors report repeated page tokens instead of looping indefinitely.

## [0.12.1] - 2026-12-30

Alpaca's event streams (Server-Sent Events). Tested against the reference's examples and schemas, not yet against the live API with credentials.

### Added
- `EventStream<T>`: a `futures_util::Stream` of typed events. `EventRange` picks live events only, a replay that continues live, or a fixed range. Dropped-event and server-error notices arrive as `AlpacaError::Stream` with code 0. It does not reconnect; resume with `EventRange::after(event_id)`.
- `TradingClient::get_account_activity_events`: trades and non-trade activities as they happen.
- `CorporateActionsClient::get_corporate_action_events`, filtered by kind and region, and `CorporateActionsClient::new_sandbox`. Alpaca documents the stream, but its production server still answered 404 on 2026-12-30.
- `BrokerClient` streams: `get_account_status_events`, `get_non_trading_activity_events`, `get_transfer_events`, `get_journal_events`, `get_legacy_journal_events`, `get_funding_status_events`, `get_trade_events`, `get_admin_action_events`, `get_ipo_events`, `get_rebalancer_events`, `get_system_events` and `get_account_activity_events`.
- `BrokerClient::get_account_activity_event`: one activity event by its ID.
- `TradeEvent::TradeBust` and `TradeCorrect`.
- `Order.cancel_requested_at`, `swap_rate`, `swap_fee_bps` and `usd`, which the Broker API sends.
- `examples/event_stream.rs`.

### Deprecated
- `GetEventsRequest`, which no method ever took. Use `EventRange`.

## [0.12.0] - 2026-12-30

Synced with Alpaca's changelog through 2026-12-23: event contract, index and non-US stock data, and who initiated an order. Migrating:
- `GetTokenizationRequestsRequest` struct literals need `limit: None` (or `..Default::default()`).
- `StockDataStream` with `DataFeed::Boats` or `DataFeed::Overnight` now streams that feed; it used to stream IEX.

### Fixed
- **`StockDataStream` silently streamed IEX when asked for `DataFeed::Boats` or `DataFeed::Overnight`.** They now connect to `v1beta1/boats` and `v1beta1/overnight`. `DataFeed::Unknown` is refused by the server instead of streaming IEX.

### Added
- `EventContractHistoricalDataClient`: event contract (prediction market) series, events, contracts and categories; historical bars, quotes and trades (auto-paginated); latest bars, quotes and trades; and snapshots.
- `IndexHistoricalDataClient`: historical (auto-paginated) and latest index bars and values. In beta at Alpaca, and each index needs its own subscription.
- `GlobalStockHistoricalDataClient`: bars, quotes, trades (auto-paginated), latest data and snapshots of stocks on non-US exchanges (`/v3/stocks/{feed}`), with every `GlobalStockFeed`, including the new `DelayedXlon`.
- `get_market_clocks` on `TradingClient` and `BrokerClient`, and `BrokerClient::get_market_calendar`: the phase, sessions and holidays of markets worldwide.
- `Order.origin` (`OrderOrigin`: `Client`, `Partner`, `Broker`) and `Order.broker_reason` (`BrokerReason`: `OptionsExpiration`, `MarginCall`, `Manual`), which tell apart the orders Alpaca itself initiated. Also on order legs and trade updates.
- `BrokerClient::get_jit_daily_trading_limit`: the just-in-time (JIT) daily limit and its usage, per currency.
- `BrokerClient::get_jit_settlements` and `get_instant_funding_settlements`, with status filters and paging.
- `DataFeed::Bruce` (Bruce ATS, overnight and weekend trading), for historical and latest data and `StockDataStream`.
- `StockHistoricalDataClient::get_stock_exchange_codes`, with an optional feed: feeds can use one code for different venues.
- `Trade.trade_reporting_facility` on stock trades.
- `StockDividend.additional_rate`: `0.05` for a 5% dividend, where `rate` is `1.05`.
- `GetTokenizationRequestsRequest.limit` (1 to 500, 50 by default).
- `TokenizationNetwork::Ink`, `Monad`, `Optimism` and `Xlayer`.
- `TaxIdType::CzeRc`, `GrcDss`, `LieNic`, `NldNic`, `SvkRc` and `SvnEmso`.

### Changed
- **Breaking:** `GetTokenizationRequestsRequest` gains `limit`; a struct literal without `..Default::default()` needs it added.

## [0.11.0] - 2026-12-10

**No market data stream could receive data in 0.10.0 or earlier**: Alpaca's servers refused every connection. This release fixes the wire format, makes stream failures visible, and adds reconnects and a `Stream` interface. The handler methods (`subscribe_trades`, …) and `run()` are unchanged. Migrating:
- `match` on `AlpacaError` needs a `_` arm; it is `#[non_exhaustive]` and gains `Stream { code, msg }`.
- `RawStreamEvent` is gone. `DataStreamConnection::run(callback)` is replaced by `into_stream()`, which yields typed `DataStreamEvent`s.
- `OptionDataStream::new` connects to the free `indicative` feed; use `.with_feed(OptionsFeed::Opra)` for OPRA.
- `TradingStream::run` returns `Err(InvalidCredentials)` when Alpaca refuses the keys, and the data streams return `Err(Stream { .. })` for an error before the subscription; both used to log and wait.

### Fixed
- **Every market data stream was refused.** The `auth` and `subscribe` messages were sent wrapped in a JSON array; Alpaca answers `400 invalid syntax` and drops the socket. They are now single objects. The tests had asserted the array form, so the suite passed; they now assert the docs' examples.
- **`updatedBars` and `dailyBars` subscriptions were sent as `updated_bars` / `daily_bars`**, which Alpaca rejects.
- **`OptionDataStream` connected to a URL that does not exist** (`/v2/options/opra`, 404). It now uses `/v1beta1/indicative` or `/v1beta1/opra`.
- **`OptionDataStream` sent JSON; the option stream only accepts msgpack.** It now asks for msgpack (`Content-Type: application/msgpack`) and sends msgpack frames. Stream timestamps sent as the msgpack Timestamp extension now parse; every option trade and quote would otherwise have been dropped.
- **Errors from the server were logged and swallowed**, so a refused auth or subscription looked like a quiet market. An error before the subscription is confirmed ends `run()` with `AlpacaError::Stream { code, msg }`; one after goes to the new `on_error` handler (or the log), and the stream continues.
- **`TradingStream::stop` did nothing.** It now ends a `run()` in progress, which closes the socket and returns `Ok(())`. The data streams have it too.
- `TradingStream` ignored a refused authentication (`"status": "unauthorized"`) and waited forever; `run()` now returns `AlpacaError::InvalidCredentials`.
- A slow handler no longer stalls the socket: the connection reads on its own task, so ping/pong keeps flowing while handlers run.

### Added
- `into_stream()` on `StockDataStream`, `CryptoDataStream`, `OptionDataStream` and `NewsDataStream`: the events as a `futures_util::Stream` of `Result<DataStreamEvent, AlpacaError>`. Dropping it closes the connection.
- `with_reconnect(ReconnectPolicy)`: after a lost socket, reconnect with exponential backoff, re-authenticate and resubscribe. `on_connection` (or `DataStreamEvent::Connection`) reports `Disconnected` and `Reconnected`, so gaps can be backfilled from the historical API.
- `on_error` and `stop` on every data stream, and `OptionDataStream::with_feed`.
- `DataStreamConnection::with_encoding(Encoding)`, for a feed the asset-class streams do not cover.

### Security
- Upgrade `serde_json` to 1.0.157 for RUSTSEC-2026-0649, RUSTSEC-2026-0650 (stack overflow parsing untrusted input, which stream frames are) and RUSTSEC-2026-0659; `serde` to 1.0.230 (1.0.229 was yanked).

### Changed
- Each stream message is decoded once, straight into its typed model, instead of through a generic map and a JSON value. A message that fails to decode is logged and skipped without losing the rest of its frame.

## [0.10.0] - 2026-12-05

Breaking release, synced with Alpaca's changelog through 2026-12-04. It fixes rebalancing portfolios, whose conditions were never read, and adds event contract orders. Migrating:
- `create_transfer_for_account(id, &req)` → `create_transfer_for_account(id, &req, None)`, or pass an idempotency key.
- `update_portfolio_by_id` takes an `UpdatePortfolioRequest`; `Portfolio.rebalancing_conditions` → `.rebalance_conditions`.
- `OrderRequest` struct literals need `event_outcome: None, expires_at: None` (or `..` from a constructor).
- `Trade.update` is a `StockTradeUpdate`; `Identity.tax_id` is gone (it was always `None`).

### Fixed
- **A rebalancing portfolio's conditions were never read.** `Portfolio` looked for `rebalancing_conditions`, but the API returns them as `rebalance_conditions`, so the field was always `None`. It is now `Portfolio.rebalance_conditions: Vec<RebalanceCondition>`, empty when the portfolio has none. **Breaking.**

### Added
- Event contracts (prediction markets, paper trading only for now). `OrderRequest.event_outcome` (`EventOutcome`: `Yes`, `No`) is required on event contract orders; `Order` and `Position` report it. Also `AssetClass::EventContract` and `AssetExchange::Kalshi`.
- `TimeInForce::Gtd` with `OrderRequest.expires_at` (event contracts only).
- `RebalanceCondition`, with the `drift_band`, `calendar` and `on_portfolio_update` constructors, and its `RebalanceConditionType` and `RebalanceConditionSubType` enums. A portfolio's conditions can be sent back unchanged.
- `UpdatePortfolioRequest` for `update_portfolio_by_id`. `rebalance_conditions: Some(vec![])` removes every condition; `None` leaves them unchanged.
- `create_transfer_for_account` takes an `idempotency_key`, sent as the `Idempotency-Key` header. A retry with the same key and request returns the original transfer instead of creating a second one.
- `StockHistoricalDataClient::with_end_user_id` sends an `End-User-Id` header on every request, so Broker partners can have market data usage reported per end user.
- `Trade.taker_side` (`TakerSide`: `Buy`, `Sell`, `Unreported`) on crypto trades.
- `MarketCalendarDay.overnight_start` and `.overnight_end`.
- `TaxIdType::MysTin` (Malaysia TIN, for individuals without a MyKad).
- `UploadDocumentMimeType::Json`, which W-8BEN uploads accept.

### Changed
- **Breaking:** `create_transfer_for_account` takes a third argument, `idempotency_key: Option<&str>`. Pass `None` to keep the old behavior.
- **Breaking:** `update_portfolio_by_id` takes an `&UpdatePortfolioRequest` instead of a `&serde_json::Value`.
- **Breaking:** `CreatePortfolioRequest.rebalance_conditions` is an `Option<Vec<RebalanceCondition>>` instead of raw JSON.
- **Breaking:** `Trade.update` is a `StockTradeUpdate` (`Canceled`, `Incorrect`, `Corrected`) instead of a `String`.
- **Breaking:** `OrderRequest` gains `event_outcome` and `expires_at`. The constructors set both to `None`; a struct literal needs them added.

### Removed
- **Breaking:** `Identity.tax_id`. The API never returns the raw tax ID, only `tax_id_type`, so the field was always `None`. `CreateIdentityRequest.tax_id` is unchanged.

### Security
- `url` upgraded to 2.5.9 for RUSTSEC-2026-0592 (a stack overflow in `Url::origin()` on nested `blob:` URLs). The yanked `pin-project-lite` 0.2.17 is replaced by 0.2.19.

## [0.9.0] - 2026-11-22

Breaking release, synced with Alpaca's changelog through 2026-11-20. It drops the unmaintained `chrono` for `jiff`, fixes multi-leg orders and rebalancing pagination, and checks every enum against the API reference. Migrating:
- **Dates and times:** add `jiff = "1"`. `DateTime<Utc>` → `jiff::Timestamp`, `NaiveDate` → `jiff::civil::Date` (`jiff::civil::date(2026, 1, 2)`, `"2026-01-02T15:04:05Z".parse::<jiff::Timestamp>()`). Wire formats are unchanged.
- **Orders:** `OrderRequest.symbol` and `.side` are `Option`. The constructors are unchanged, but a struct literal needs `symbol: Some(..)` and `side: Some(..)`. Build multi-leg orders with `OrderRequest::mleg(qty, legs)`. `OptionLegRequest` takes `ratio_qty: "1".into()`, `side: Some(..)` and an optional `position_intent`.
- **Renamed or retyped:**
  - `AgreementType::CustodialCustomer` → `CustodianCustomer`.
  - `TradeActivity.side` is a `TradeActivitySide`.
  - `GetPortfolioHistoryRequest.timeframe` takes a `PortfolioHistoryTimeframe` (`"1D"` → `PortfolioHistoryTimeframe::OneDay`).
  - `StockBarsRequest.adjustment` takes a `Vec`.
  - The rebalancing `page_token` / `next_page_token` are `u32`.
- **New request fields:** `currency`, `trade_marker`, `identifications` and the order commission fields default to `None`. Struct literals without `..Default::default()` need them added.
- **Removed:** the never-valid `ActivityType::Intpnl` (use `Invpnl`) and `AssetExchange::{Ftxu, Cbse, Gnss}`.

### Fixed
- Listing rebalancing runs or subscriptions failed whenever a page was full. `GET /v1/rebalancing/runs` and `/v1/rebalancing/subscriptions` paginate with integer offsets: `page_token` is an int32 and `next_page_token` a nullable int32 (`offset + limit` on a full page). The crate parsed `next_page_token` as a string, so `get_all_runs` errored on a full page and `get_all_subscriptions` could not get past the first one. **Breaking:** `GetRunsRequest.page_token` and `ListRunsResponse.next_page_token` are `Option<u32>`.
- `AgreementType::CustodialCustomer` sent `custodial_customer_agreement`, which is not an API value. It is renamed to `CustodianCustomer` and sends `custodian_customer_agreement`. **Breaking.**
- Trade activities report short sales as `sell_short`, which `TradeActivity.side` (an `OrderSide`) parsed as `Unknown`. It is now a `TradeActivitySide` (`Buy`, `Sell`, `SellShort`). **Breaking.**
- `ActivityType` had `INTPNL`, which no reference lists (the code is `INVPNL`), and was missing `ALLOC`, `CORR`, `CSR`, `DTCS`, `DVF`, `ECEXP`, `FIMAT`, `FXCNV`, `INVPNL`, `SC`, `SEG`, `SSO`, `SSP`, `SUB` and `TRD`. Each variant's doc now says what it means and whether it is filter-only or response-only. **Breaking** (`Intpnl` removed).
- `AssetExchange` was missing `TXSE`, `CRXL` and `INDEX`, and had `FTXU`, `CBSE` and `GNSS`, which no reference lists. **Breaking** (those three removed).
- `TradeEvent` was missing six documented `trade_updates` events: `done_for_day`, `stopped`, `calculated`, `suspended`, `order_replace_rejected` and `order_cancel_rejected`. They arrived as `Unknown`.
- **Multi-leg (`mleg`) orders could not be read back.** The parent of an mleg order reports `"asset_id": ""`, which `Order` parsed as a UUID. So `submit_order` and the order getters returned an error even when the order was placed. An empty `asset_id` now parses as `None`.
- Multi-leg orders could not be sent as the reference shows. `OrderRequest` always sent a top-level `symbol` and `side`, and `OptionLegRequest` sent `ratio_qty` as a number with no `position_intent`. **Breaking:**
  - `OrderRequest.symbol` and `.side` are `Option`; the constructors keep their signatures.
  - `OptionLegRequest.side` is `Option`, `ratio_qty` is a `String`, and it gains `position_intent`.
  - The new `OrderRequest::mleg(qty, legs)` builds a multi-leg order.

### Added
- `AgreementType`: `TrustedContactConsent`, `MasterSecuritiesLending`, `CertificationsAndResolutionsStatement`, `JointAccount` and `ForeignMarketsAddendum`.
- `TaxIdType` lists all 235 values the Broker API accepts, up from 15 (for example `UsaEin`, `CanSin`, `GbrCrn`).
- `RunType::PartialLiquidation`, `RunInitiatedFrom::Dashboard`, `TokenizationIssuer::{Bitget, Robinhood}`, `AdvancedAlgorithm::{Twap, Vwap}` (Trading API only) and `Adjustment::SpinOff`.
- Broker order commission. `OrderRequest` gains `commission`, `commission_type` (`CommissionType`: `Notional`, `Qty`, `Bps`) and the deprecated `commission_bps`; `Order` gains the same three fields plus `settlement_currency`. On an `mleg` order, `commission` is a per-contract rate that needs `CommissionType::Qty`.
- Dividend reinvestment: `drip` (`AccountDrip`) on `CreateAccountRequest`, `UpdateAccountRequest` and `Account`.
- `identifications` (`Identification`) on `CreateIdentityRequest` and `Identity`. Send an LEI there, not as `tax_id_type`.
- `trade_marker` (`TradeMarker`: `Discretionary`, `Unsolicited`) on `CreateSubscriptionRequest` and `Subscription`.
- `currency` on `CreateJournalRequest` and `ReverseBatchJournalEntry`.
- `TokenizationRequest.transfer_status` (`TokenizationTransferStatus`).
- `BrokerClient::simulate_incoming_wire` (`POST /v1/testing/incoming_wires`) funds an account in sandbox with a simulated incoming wire. It takes a `CreateSimulatedIncomingWireRequest` and returns a `SimulatedIncomingWire`.

### Changed
- **Breaking:** dates and times use [`jiff`](https://docs.rs/jiff) instead of `chrono`, which RustSec now lists as unmaintained (RUSTSEC-2026-0543), with no patched version. Every `DateTime<Utc>` is now a `jiff::Timestamp`, and every `NaiveDate` a `jiff::civil::Date`. The wire formats are unchanged: RFC 3339 timestamps and `YYYY-MM-DD` dates. To migrate, add `jiff = "1"` to your dependencies. Build dates with `jiff::civil::date(2026, 1, 2)` and timestamps with `"2026-01-02T15:04:05Z".parse::<jiff::Timestamp>()`. Get today in UTC with `jiff::tz::TimeZone::UTC.to_datetime(jiff::Timestamp::now()).date()`. A timestamp's `Display` is RFC 3339 (`2026-01-02T15:04:05Z`).
- **Breaking:** `GetPortfolioHistoryRequest.timeframe` is a `PortfolioHistoryTimeframe` (`1Min`, `5Min`, `15Min`, `1H`, `1D`) rather than a `String`.
- **Breaking:** `StockBarsRequest.adjustment` is an `Option<Vec<Adjustment>>`, sent comma-separated, so adjustments can be combined (for example `split,spin-off`).
- **Breaking:** the request fields above are new on structs without `Default` (`CreateJournalRequest`, `ReverseBatchJournalEntry`, `CreateSubscriptionRequest`, `CreateIdentityRequest`); set them to `None`.

### Security
- `openssl` upgraded to 0.10.82 (via `native-tls`) for RUSTSEC-2026-0474, RUSTSEC-2026-0476 and RUSTSEC-2026-0477.

## [0.8.0] - 2026-10-20

Breaking release. Live market-data events now carry their symbol. Response models can gain fields in future patch releases. The option chain is typed and fully paginated, and string filters the API defines as enums are typed. It also fixes corporate action announcements, which never parsed correctly. Migrating is mostly mechanical:
- `trade.symbol` / `quote.symbol` / `bar.symbol` now exist. `OptionsSnapshot.symbol` is now a `String` rather than an `Option<String>`.
- Models are `#[non_exhaustive]`. Build them by deserializing JSON (for example `serde_json::from_str`), not with struct literals. `AccountConfiguration` is the exception.
- `get_option_chain("SPY", None)` → `get_option_chain(&OptionChainRequest { underlying_symbol: "SPY".into(), ..Default::default() })`. It returns snapshots keyed by contract.
- `sort: Some("desc".into())` → `sort: Some(Sort::Desc)` (`alpacars::common::enums::Sort`). Likewise `direction`, `category`, `status`, `entities`, `attributes`, `ca_types`, `date_type`, `intraday_reporting` and `pnl_reset` take enums.

### Fixed
- `CorporateActionType` used lowercase wire values (`dividend`), but the API's are capitalized (`Dividend`, `Merger`, `Spinoff`, `Split`, and the missing `Reorg`). Every announcement's `ca_type` parsed as `Unknown`, and the `ca_types` filter sent values the API does not list.
- `CorporateActionAnnouncement` required `id`, `corporate_action_id`, `ca_type`, `ca_sub_type` and `initiating_symbol`, though the reference marks none of them required and its own examples omit some. Neither reference example parsed. They are now `Option`, and the example's `corporate_actions_id` spelling is accepted as an alias. **Breaking** (field types).

### Changed
- **Breaking:** `Trade`, `Quote`, `Bar` and `Orderbook` have a `symbol: String`, so a stream handler subscribed to several symbols can tell their events apart (`trade.symbol`), as in alpaca-py. Streams fill it from the message's `S`. Historical methods fill it from the response's map key, so it is set there too, including on the trades, quotes and bars nested in `Snapshot` and `OptionsSnapshot`. `Snapshot` gains `symbol` as well, and `OptionsSnapshot.symbol` is now a `String` (was `Option<String>`).
- **Breaking:** every response model struct (in `trading::models`, `broker::models` and `data::models`) is `#[non_exhaustive]`. Fields Alpaca adds to a response can now ship in patch releases instead of forcing a breaking one. You can still read every field and match with `Model { field, .. }`, but you can't build a model with a struct literal: deserialize it from JSON instead (for example in test mocks). `AccountConfiguration` stays constructible because it is also the body of `update_account_configurations`. `BankExtraFields` moved to `broker::requests` (it is a request field too) and is still re-exported from `broker::models`.
- **Breaking:** `OptionHistoricalDataClient::get_option_chain` takes an `&OptionChainRequest` and returns a typed `OptionsSnapshotSet`, keyed by contract symbol, with every page fetched. It used to take `(underlying_symbol, feed)`, return raw JSON and stop at the first page, so a large chain came back truncated. `OptionChainRequest` has the reference's filters (`optionchain`): `feed`, `limit`, `updated_since`, `type` (`ContractType`), `strike_price_gte` / `strike_price_lte`, `expiration_date` / `expiration_date_gte` / `expiration_date_lte` and `root_symbol`.
- **Breaking:** `String` fields the reference defines as enums are typed:
  - `sort` / `direction` on every list request is `common::enums::Sort`. The affected requests are Trading and Broker orders, account activities, `ListAccountsRequest`, `NewsRequest`, `CorporateActionsRequest`, and the stock, crypto and option bars / quotes / trades requests.
  - `ListAccountsRequest`: `status` is `AccountStatus`, `entities` is `Vec<AccountEntity>`.
  - `category` on both `GetAccountActivitiesRequest`s is `ActivityCategory`.
  - `GetPortfolioHistoryRequest`: `intraday_reporting` is `IntradayReporting`, `pnl_reset` is `PnlReset`. `period` and `timeframe` stay free-form strings, as in the reference.
  - `GetAssetsRequest.attributes` and `Asset.attributes` are `Vec<AssetAttribute>`.
  - `GetCalendarRequest.date_type` is `CalendarDateType`.
  - `GetCorporateAnnouncementsRequest.ca_types` is `Vec<CorporateActionType>`.
  - `GetRunsRequest.status` and `RebalancingRun.status` are `RunStatus`.
  - `Movers.market_type` is `MarketType`, which gains `Unknown`.
  - `Vec` filters are still sent comma-separated. `CorporateActionsRequest.types` stays a `String`, because the reference lists its values only in prose.
- **Breaking:** `Subscription.status` is removed; the reference's subscription has no such field.
- `DocumentType` and `TradeDocumentType` no longer carry a `rename_all` that every variant overrode. The wire values are unchanged.

## [0.7.2] - 2026-10-20

Patch release: the stock stream's trading-status events now reach their handler, and trade cancels and corrections carry their symbol. No breaking changes. **If you use `StockDataStream::subscribe_trading_statuses`, upgrade.**

### Fixed
- **`StockDataStream` never delivered trading-status events,** and trade cancels and corrections always had `symbol: None`. The stream's raw event takes the message's `S` (symbol) into its own field, so the typed models never saw it, and `TradingStatus` (whose `symbol` is required) failed to parse every time. The symbol is now passed through to every typed event on the stock, crypto, option and news streams.

### Added
- `#[doc(hidden)] new_with_url` on `StockDataStream`, `CryptoDataStream`, `OptionDataStream` and `NewsDataStream`, plus an end-to-end test of the typed stock stream using the example messages from Alpaca's "Real-time Stock Data" doc.

## [0.7.1] - 2026-10-20

Patch release. The docs.rs front page now has an overview and examples, every `BrokerClient` method is tested, and `get_all_subscriptions` works for the first time. No breaking changes.

### Added
- Crate-level documentation, which is the docs.rs front page and was empty before: the clients, environments and auth, retry and pagination, examples for Trading, Broker, historical data and streaming, error handling, and forward compatibility. The examples compile as `no_run` doctests.
- Tests for the last ten `BrokerClient` methods that had none (assets, clock, calendar, journal get/cancel, portfolio update, subscriptions list/get, run get), with fixtures from their references.
- The README's Rust examples are compiled as `no_run` doctests too (`#[cfg(doctest)]`), so they can't drift from the API.

### Fixed
- `BrokerClient::get_all_subscriptions` always failed: it parsed the response as an array, but `GET /v1/rebalancing/subscriptions` returns `{subscriptions, next_page_token}`. It now reads that shape and follows `next_page_token`, so one call returns every subscription. The return type is unchanged.
- The README's live-streaming example read `trade.symbol` and `quote.symbol`, which don't exist: stream handlers receive the event without its symbol. The installation snippet now says `0.7`.

## [0.7.0] - 2026-10-20

Breaking release that finishes the 0.6.x Broker audit. It removes the methods and enum variants deprecated in 0.6.1, and it makes the funding and watchlist request types match the API reference, so a request the API would reject no longer compiles. It also adds the documented query filters the request types lacked. Each removal or rename below names its replacement; most code needs only mechanical changes:
- `get_banks_for_account(id)` → `get_banks_for_account(id, None)`;
- `get_ach_relationships_for_account(id)` → `get_ach_relationships_for_account(id, None)`;
- `CreateBankRequest { routing_number, bank_code: Some(..), bank_code_type: Some("ABA".into()), .. }` → `{ bank_code, bank_code_type: BankCodeType::Aba, .. }`.

### Added
- Request filters from the references. Adding a field to these structs is breaking for code that builds them without `..Default::default()`:
  - `GetOrdersRequest` (Trading, `getallorders-1`): `asset_class` (comma-separated `Vec<AssetClass>`), `before_order_id`, `after_order_id`.
  - `GetOrdersForAccountRequest` (Broker, `getallordersforaccount`): `asset_class`, `qty_above`, `qty_below`, `subtag`.
  - `GetTradeDocumentsRequest` (`getdocsforaccount`): `type`.
  - `CryptoQuotesRequest`: `loc`, which selects the path segment for `get_crypto_quotes` and `get_crypto_trades` the way it already did for bars. Both always used `us` before.
- Broker funding fields from the references (`createrecipientbank`, `createachrelationshipforaccount`, `createtransferforaccount`, `gettransfersforaccount`):
  - `Bank`: `bank_code`, `bank_code_type`, `extra_fields` (intermediary bank BICs).
  - `Transfer`: `requested_amount`, `fee`, `fee_payment_method`, `instant_amount`, `ira` (`TransferIraDetails`).
  - `CreateTransferRequest`: `fee_payment_method`, `ira` (`TransferIra`, `TransferIraTaxWithholding`).
  - `CreateACHRelationshipRequest`: `instant`, `nickname`.
- New enums `BankCodeType` (`ABA` / `BIC`), `BankStatus`, `BankStatusFilter` and `FeePaymentMethod` (`user` / `invoice`).

### Changed
- **Breaking:** `CreateBankRequest` identifies the bank the way the API does: required `bank_code: String` and `bank_code_type: BankCodeType` (they were `Option`, though the API requires them), plus optional `extra_fields`. It no longer has `routing_number`, which the API does not accept — put an ABA routing number in `bank_code` with `BankCodeType::Aba`.
- **Breaking:** `Bank.status` is a `BankStatus` (was `String`). `Bank` no longer has `routing_number` / `swift_code`, which the API never returns; read `bank_code` / `bank_code_type`.
- **Breaking:** `get_ach_relationships_for_account` takes `Option<&GetACHRelationshipsRequest>` (`statuses`), and `get_banks_for_account` takes `Option<&GetBanksRequest>` (`status`, `bank_name`). Pass `None` for the old behavior.
- **Breaking:** `CreateACHRelationshipRequest` no longer has `plaid_processor_token`; the API's field is `processor_token`. `CreateTransferRequest` no longer has `timing`, which the API does not accept.
- **Breaking:** `BrokerClient::create_watchlist_for_account` and `update_watchlist_for_account_by_id` take new Broker-specific `broker::requests::{CreateWatchlistRequest, UpdateWatchlistRequest}` with required `name: String` and `symbols: Vec<String>`. The Broker reference (`createwatchlistforaccount`, `replacewatchlistforaccountbyid`) requires both fields on both calls, while the Trading API's create needs only `name` and its update neither, so the Trading types the Broker methods used to share are unchanged. `broker::models` no longer re-exports the two Trading watchlist request types.
- **Breaking:** `BrokerClient::upload_cip_data_for_account_by_id` returns `()`. The reference documents its `200` without a body, so the old `CIPInfo` return reported a deserialization error on an empty body even though the upload succeeded.

### Removed
- **Breaking:** the methods deprecated in 0.6.1, none of which could succeed: `BrokerClient::delete_account` (use `close_account`), `get_trade_account_by_id` (use `get_trading_account`) and `get_trade_document_for_account_by_id` (use `get_trade_documents_for_account` and `download_trade_document_for_account`).
- **Breaking:** the invalid enum variants documented in 0.6.1: `DocumentType::{DriversLicense, NationalIdCard, Passport, PassportCard, VisaPermit, ResidencePermit, TaxReturn, FinancialStatement, BankStatement, FundSource, AccountTransferIn, LimitedPoa, Other}` (sub-type values, not document types) and `TradeDocumentType::TaxForm*` (not in the reference). Those values now parse as `Unknown`. The explicit discriminants pinned in 0.6.1 are gone.
- **Breaking:** `RestClient::delete_with_body`. Alpaca ignores DELETE bodies, which is how `close_position` closed whole positions before 0.6.1; use `delete` with a query.
- **Breaking:** `OptionChainRequest`, which no method took (`get_option_chain` takes its arguments directly).

## [0.6.2] - 2026-10-20

Patch release: every client is now testable and tested, which found three more broken paths and a `TradingStream` that dropped every trade update on paper accounts — plus the Trading and Broker endpoints the crate was missing. No breaking changes. **If you use `TradingStream` against paper trading, upgrade.**

### Added
- Endpoints the crate lacked, checked against the Trading spec and Broker references:
  - `TradingClient`: `get_account_activities_by_type` (`/v2/account/activities/{activity_type}`), `do_not_exercise_options_position`, `get_watchlist_by_name` / `add_asset_to_watchlist_by_name` / `update_watchlist_by_name` / `delete_watchlist_by_name` (`/v2/watchlists:by_name`), and `get_market_calendar(market, …)` (`GET /v3/calendar/{market}`: pre-, core- and post-market sessions; `market` is a MIC, BIC or acronym such as `XNYS`) with new `MarketCalendar`, `Market`, `MarketCalendarDay` and `GetMarketCalendarRequest`.
  - `BrokerClient`: `get_account_activities_by_type`, `do_not_exercise_options_position_for_account`, `get_order_for_account_by_client_order_id`, and `estimate_order_for_account` with `EstimateOrderRequest`.
- `RestClient::post_with_query` / `put_with_query`, for endpoints that take both a query string and a body.
- `CryptoFeed::{Us1, Us2, Eu1, Bs1}` — the other crypto market data locations in the reference (`us-1`, `us-2`, `eu-1`, `bs-1`).
- `#[doc(hidden)] new_with_url` on `CryptoHistoricalDataClient`, `NewsClient` and `ScreenerClient`, so every historical data client can now be tested; tests for all four of crypto, news, screener and options.
- `#[doc(hidden)] TradingStream::new_with_url`, and the first end-to-end test of the trading stream.

### Fixed
- **`TradingStream` delivered no trade updates on paper accounts.** Per Alpaca's "Websocket Streaming" doc, the paper stream (`wss://paper-api.alpaca.markets/stream`) sends `trade_updates` in binary frames; `TradingStream` handled only text frames and silently dropped binary ones. Binary frames are now decoded (JSON, with a MessagePack fallback) and handled like text frames.
- `TradingStream` authenticated with the legacy `{"action": "authenticate", "data": {"key_id", "secret_key"}}` message; it now sends the documented `{"action": "auth", "key", "secret"}`.
- `ScreenerClient::get_market_movers` always called `/v1beta1/screener/stocks/movers` and sent `market_type` as a query parameter the API does not read, so `MarketType::Crypto` returned stock movers. `market_type` now selects the path (`/screener/{market_type}/movers`).
- `OptionHistoricalDataClient::get_option_chain` called `/v1beta1/options/snapshots?underlying_symbols=…`, an endpoint that requires contract `symbols`; the chain endpoint is `/v1beta1/options/snapshots/{underlying_symbol}`.
- Crypto bars, latest bars / quotes / trades / orderbooks and snapshots always used the `us` location: `loc` was sent as an ignored query parameter while the path was hardcoded to `/crypto/us/…`. `loc` now selects the path segment. (Quotes and trades still use `us`: their request type has no `loc` field, and adding one is breaking.)

## [0.6.1] - 2026-10-20

Patch release: a reference audit of every remaining untested Broker area found 29 methods calling paths that do not exist or sending values the API rejects — all fixed, with no breaking changes. **If you close positions partially, upgrade**: `close_position` and `close_position_for_account` ignored `qty` / `percentage` and closed the whole position.

### Added
- `BrokerClient::get_trading_account(account_id)` (`GET /v1/trading/accounts/{account_id}/account`): balances, buying power and trading configuration for an account.
- `BrokerClient::download_trade_document_for_account(account_id, document_id) -> Vec<u8>` (`GET …/documents/{document_id}/download`). The API redirects to a pre-signed link, which is followed; the Basic-auth `Authorization` header is not forwarded to the file host (covered by a test).
- `RestClient::get_bytes`, for endpoints that serve files. It shares the JSON verbs' auth, retry and error handling (the request loop is now one `send_with_retry` path).
- `DocumentType` variants for the API's actual upload `document_type` values (`IdentityVerification`, `AddressVerification`, `TaxIdVerification`, `W8ben`, `W9`, `CipResult`, … — 14 in all), and `TradeDocumentType::{AccountApplication, CryptoAccountStatement, OptionsApplication, TaxStatement, TradeConfirmationJson}`.

### Deprecated
- `BrokerClient::get_trade_account_by_id(account_id, trading_account_id)`: the endpoint takes no trading account id. It now calls `get_trading_account` and ignores the second argument.
- `BrokerClient::delete_account`: the Broker API has no `DELETE /v1/accounts/{account_id}` endpoint, so it can never succeed. Use `close_account`.
- `BrokerClient::get_trade_document_for_account_by_id`: there is no JSON endpoint for a single document. Use `get_trade_documents_for_account` and `download_trade_document_for_account`.
- The pre-existing `DocumentType` variants (`DriversLicense`, `Passport`, …) are not valid `document_type` values — they are `document_sub_type` values — and the `TradeDocumentType::TaxForm*` variants are not in the API reference. They are documented as such.

All of these will be removed in 0.7.0.

### Fixed
- `upload_documents_to_account` could never send a valid `document_type`: `DocumentType`'s variants were sub-type values in SCREAMING_SNAKE_CASE (`PASSPORT`), while the API takes `identity_verification`, `address_verification`, …. Use the new variants (see Added).
- `get_trade_documents_for_account` returned every document with `document_type` and `document_sub_type` set to `None`: the API's keys are `type` and `sub_type`, and its type values are lowercase (`account_statement`). `TradeDocument` now reads both key spellings, and `TradeDocumentType::AccountStatement` / `TradeConfirmation` use the lowercase wire values.
- CIP get / upload called `/v1/accounts/{account_id}/cip_data`; the endpoint is `/v1/accounts/{account_id}/cip`. (The reference documents the upload's `200` without a body; if Alpaca returns none, `upload_cip_data_for_account_by_id` reports a deserialization error despite succeeding — its return type is unchanged until 0.7.0.)
- Broker recipient banks called `/v1/accounts/{account_id}/banks…`; the endpoints are `/v1/accounts/{account_id}/recipient_banks…`. `create_bank_for_account`, `get_banks_for_account` and `delete_bank_for_account` were all failing.
- `TransferType` was serialized as `ACH` / `WIRE`; the wire values are `ach` / `wire`. `create_transfer_for_account` sent an unrecognized `transfer_type`, and transfers read back parsed as `TransferType::Unknown`.
- `CreateTransferRequest` sent unset `relationship_id` / `bank_id` as `null`, and `CreateBankRequest` did the same for its optional fields; the API types these as plain strings. Unset fields are now omitted.
- `CreateBankRequest` docs now state that the API requires `bank_code` and `bank_code_type` (`ABA` / `BIC`), and that `routing_number` is not part of the request.
- `BrokerClient::close_account` called `POST /v1/accounts/{account_id}:close`; the endpoint is `POST /v1/accounts/{account_id}/actions/close`.
- `BrokerClient::get_trade_account_by_id` called `/v1/accounts/{account_id}/trading_accounts/{id}`, which does not exist (see Deprecated).
- **`close_position` / `close_position_for_account` closed the entire position when asked for a partial close.** `ClosePositionRequest.qty` / `percentage` were sent as a `DELETE` request body, which the API ignores; they are query parameters (Trading spec; Broker `closepositionforaccountbysymbol` reference). They are now sent as query parameters. Affects both `TradingClient` and `BrokerClient`.
- Broker per-account orders, positions and options exercise called `/v1/accounts/{account_id}/…`, which does not exist; the endpoints are `/v1/trading/accounts/{account_id}/…`. All eleven methods were failing: `submit_order_for_account`, `get_orders_for_account`, `get_order_for_account_by_id`, `replace_order_for_account_by_id`, `cancel_orders_for_account`, `cancel_order_for_account_by_id`, `get_all_positions_for_account`, `get_open_position_for_account`, `close_all_positions_for_account`, `close_position_for_account`, `exercise_options_position_for_account_by_id`.
- Broker per-account watchlists called `/v1/accounts/{account_id}/watchlists…`, which does not exist; the endpoints are `/v1/trading/accounts/{account_id}/watchlists…`. All five methods were failing: `get_watchlists_for_account`, `get_watchlist_for_account_by_id`, `create_watchlist_for_account`, `update_watchlist_for_account_by_id`, `delete_watchlist_from_account_by_id`. Their docs now note that the Broker API requires `symbols` on create and both `name` and `symbols` on update (a full replace).

## [0.6.0] - 2026-10-20

Catch-up with the Alpaca changelog for 2026-07-29 through 2026-10-19, forward-compatible enums, and an audit of the Broker API against its reference pages that found several call paths broken outright — account activities, rebalancing request bodies, batch journals and corporate actions now work. Breaking: see *Upgrading from 0.5* first.

### Upgrading from 0.5

- **`match` on any crate enum needs a `_ =>` arm**: every public enum is now `#[non_exhaustive]`, and response enums have a new `Unknown` variant for values Alpaca adds later.
- **`reqwest` 0.13**: only matters if your code names `reqwest::Error` from `AlpacaError::Http`.
- **Mint methods** take a new trailing `idempotency_key` argument: `mint_tokenized_asset(&req, None)` / `mint_tokenized_asset_for_account(&id, &req, None)`, or pass an idempotency key.
- **Account activities**: `activity_type: Some(t)` → `activity_types: Some(vec![t])`; `page_token` is a `String`; `BrokerClient::get_account_activities(&id, filter)` → `get_account_activities(filter)` with `account_id` set on the filter.
- **Rebalancing**: `CreatePortfolioRequest.assets` → `weights` (`PortfolioWeightRequest`); `CreateRunRequest` is `{ account_id, run_type, amount, weights }` (no `portfolio_id`); read `Portfolio.weights` instead of `assets`; `GetRunsRequest.run_type` takes `RunType`.
- **Batch journals**: `CreateReverseBatchJournalRequest` has a top-level `to_account` and entries without one; `BatchJournalEntryRequest.amount` is `Option<String>` and the struct has more optional fields; `CreateBatchJournalRequest` has `correspondent`.
- **`CreateAccountRequest`**: wrap `contact` / `identity` / `disclosures` / `agreements` in `Some(..)`, and use `..Default::default()` for the rest.
- **`TradeAccount.account_number`** is `Option<String>`.
- **Removed fields**: `Asset.easy_to_borrow` → `borrow_status`; `TokenizationRequest.account` / `issuer_account` → `client_account_id` / `client_external_account_id`.
- New fields on structs you build with literal syntax (request types, `Order`, `Asset`, …) need adding, or use `..Default::default()` where the type implements `Default`.

### Changed
- **Breaking**: `reqwest` 0.12 → 0.13. `AlpacaError::Http` wraps `reqwest::Error`, so it now carries the 0.13 error type; code that names `reqwest::Error` (e.g. matching on `AlpacaError::Http(e)` and calling reqwest-specific methods on `e`) must use reqwest 0.13. `cargo-semver-checks` does not detect this kind of change, so it is called out here.
- `reqwest` now uses `default-features = false` with `json`, `query`, `native-tls`, `charset`, `http2` and `system-proxy`. 0.13 made rustls/aws-lc-rs the default TLS backend; the crate stays on `native-tls`, the same backend `tokio-tungstenite` uses, so there is still one TLS stack and no new license or C-toolchain requirements.
- **Breaking**: `trading::GetAccountActivitiesRequest.activity_type: Option<ActivityType>` is now `activity_types: Option<Vec<ActivityType>>`, sent as the comma-separated `activity_types` query parameter the API actually reads. Its `page_token` is now `Option<String>`: activity IDs (and therefore page tokens) have the form `"<timestamp>::<uuid>"`, so the old `Option<Uuid>` made pagination impossible.
- **Breaking**: `BrokerClient::get_account_activities(account_id, filter)` is now `get_account_activities(filter)`; set `account_id` on the filter, or leave it unset to query across all accounts.
- **Breaking**: every public enum is now `#[non_exhaustive]`, so `match`es on them need a `_ =>` arm. In exchange, Alpaca adding a value is no longer a breaking change for this crate, so future additions can ship in minor releases.
- **Breaking**: the 44 enums that appear in API responses gained an `Unknown` variant (`#[serde(other)]`). A value this version does not recognize now parses as `Unknown` instead of failing the entire response — previously, for example, one record with a new tokenization issuer made `get_tokenization_requests` return an error. `Unknown` is not meaningful in requests; it serializes as `"unknown"`. Request-only enums (`QueryOrderStatus`, `OrderDestination`, `Adjustment`, …) are `#[non_exhaustive]` but have no `Unknown`.
- **Breaking**: `TradingClient::mint_tokenized_asset` and `BrokerClient::mint_tokenized_asset_for_account` take a new `idempotency_key: Option<&str>`, sent as the `Idempotency-Key` header (and replayed on retries). Pass `None` for the previous behavior.
- **Breaking**: `CreateAccountRequest` fields `contact`, `identity`, `disclosures` and `agreements` are now `Option`, because requirements vary by account type (an existing-holder IRA or donor-advised account sends none of them). The struct now implements `Default`.

### Added
- ACATS transfers (Beta, `/v1beta1/acats`) on `BrokerClient`: `initiate_acats_transfer`, `list_acats_transfers` (firm-wide, with status / type / direction / contra-broker / time filters and sorting), `list_acats_transfers_for_account`, `get_acats_transfer`, `list_acats_transfer_assets`, `list_acats_contra_brokers`. Lists are paginated by `page_token_next`. `AcatsTransferDetails::{Full, Partial}` makes a full transfer carrying assets — which the API rejects — unrepresentable, and `AcatsSecurityId::{Cusip, Symbol}` enforces the one-identifier rule for equities (prefer CUSIP). Twelve new `Acats*` enums.
- `BrokerClient::create_agreement` (`POST /v1/agreements`) to sign party-level or per-account agreements for an existing party, with `CreateAgreementRequest::{Party, Account}`, `SignedAgreement`, and the enums `PartyAgreementType`, `PerAccountAgreementType`, `SignedAgreementType`.
- `Order.group_id` / `Order.group_role` (new enum `OrderGroupRole`: `Entry`, `TakeProfit`, `StopLoss`), identifying the members of a `bracket`, `oto` or `oco` order — useful on the trade-updates stream, where `legs` is not populated.
- `OptionContract.ppind` (Penny Program Indicator).
- `Asset.margin_requirement_long` / `margin_requirement_short` (decimal strings), which replace the deprecated `maintenance_margin_requirement`.
- `CreateAccountRequest.account_type`, `account_sub_type`, `primary_account_holder_id`, `entity_id`, `minor_identity`, covering custodial, IRA, donor-advised and existing-holder account creation.
- Corporate actions: `CorporateActionsRequest.data_quality` (`complete` / `all`), `cusips`, `region`, `ids`; `CorporateActionsSet.capital_gains_distributions`, `partial_calls`, `reorganizations` (merged across pages like the other types); `CorporateActionsType::CapitalGainsDistribution`, `PartialCall`, `Reorganization`. `CorporateActionsClient::new_with_url` (`#[doc(hidden)]`) for tests.
- `GetEventsRequest.since_ulid` / `until_ulid`; `since_id` / `until_id` are deprecated by Alpaca and removed on 2027-02-15.
- `order_id` filter on both `GetAccountActivitiesRequest`s; `activity_types` and `category` on the Broker one.
- `ActivityType` variants `Cgd`, `Divfee`, `Divft`, `Divtw`, `Fopt`, `Intnra`, `Inttw`, `Jnl`, `Misc`, `Opca`, `Ptr`, `Reo`, `Trans`, completing the set in the Trading and Broker API references. **Breaking** for exhaustive `match`es.
- Enum values Alpaca added since the last sync, each checked against the API reference:
  - `TokenizationNetwork`: `Cronos`, `Hyperevm`, `Robinhood`, `Hypercore`.
  - `TokenizationIssuer`: `Binance`, `Coinbase`, `Ondo`.
  - Broker `AccountType`: `Trust`, `OmnibusNonDisclosed`, `OmnibusSub`, `Joint` (returned on reads; not creatable through the API).
  - `JournalStatus`: `Queued`, `SentToClearing`, `Deleted`.

### Removed
- **Breaking**: fields Alpaca has stopped returning, which were therefore always `None`:
  - `Asset.easy_to_borrow` (removed by Alpaca 2026-09-22) — use `borrow_status`.
  - `TokenizationRequest.account` and `TokenizationRequest.issuer_account` (removed 2026-10-15) — use `client_account_id` and `client_external_account_id`.

  Responses that still include these keys continue to parse.

### Fixed
- `CorporateActionsClient` called `/v1beta1/corporate-actions`; the endpoint is `/v1/corporate-actions`.
- **Breaking**: `TradeAccount.account_number` is now `Option<String>`. The Trading API reference types it `string | null`, and a `null` made `get_account` fail.
- `ActivityType` was serialized in snake_case (`fill`, `jnlc`); Alpaca's values are uppercase (`FILL`, `JNLC`). Activity filters were sent with values the API does not recognize, and `TradeActivity`/`NonTradeActivity` failed to deserialize any real activity.
- `BrokerClient::get_account_activities` called `/v1/accounts/{account_id}/account_activities`, which does not exist; the endpoint is `/v1/accounts/activities` with `account_id` as a query parameter.
- `AccountActivity` was `#[serde(untagged)]` with `Trade` tried first, and both shapes only require `id` and `activity_type`, so every activity — dividends, journals, fees — deserialized as `Trade`. It now selects the variant from `activity_type` (`FILL` is the only trade activity).
- **Breaking**: Broker rebalancing request bodies did not match the API, so `create_portfolio` and `create_manual_run` were rejected. Verified against the Create Portfolio / Create Run / Portfolio / List Runs references:
  - `CreatePortfolioRequest.assets: Vec<serde_json::Value>` → `weights: Vec<PortfolioWeightRequest>` (`type`, optional `symbol`, `percent`).
  - `CreateRunRequest { portfolio_id, account_id? }` → `{ account_id, run_type, amount?, weights? }`. The API has no `portfolio_id` on this request and requires `type` (`RunType::FullRebalance` / `InvestCash`). Omit `weights` for a subscription-driven run; pass them for a manual one-off run.
  - `Portfolio.assets` (and `PortfolioAsset`) → `weights: Option<Vec<PortfolioWeight>>`; the old field never matched the response and was always `None`. `Portfolio` also gains `rebalancing_conditions`.
  - `RebalancingRun` gains `account_id`, `run_type`, `initiated_from`, `weights`, `canceled_at`; `Subscription` gains `last_rebalanced_at`; `GetRunsRequest.run_type` is now `Option<RunType>`.
  - New enums `WeightType`, `RunType`, `RunInitiatedFrom`.
- **Breaking**: Broker batch journal request shapes, per the Create Batch Journal / Reverse Batch Journal references:
  - `CreateReverseBatchJournalRequest` takes a single top-level `to_account`, and `ReverseBatchJournalEntry` is now `{ from_account, amount, description? }` — previously each entry carried a `to_account`, which the many-to-one endpoint does not accept.
  - `BatchJournalEntryRequest.amount` is `Option<String>` (the API allows `null`), and the entry gains `currency`, `symbol`, `qty` and the `transmitter_*` travel-rule fields. `CreateBatchJournalRequest` gains `correspondent`.

## [0.5.1] - 2026-10-20

Patch release: unblocks the dependency updates, fixes the Broker journal endpoints, and patches an h2 advisory. No breaking API changes; the MSRV rises to 1.89.

### Added
- `tests/data_stream.rs`, the first runtime test of a WebSocket stack. It drives `DataStreamConnection` against a local server through auth, subscribe, JSON text frames, msgpack binary frames, ping/pong and close.

### Changed
- MSRV raised from 1.88 to 1.89, required by `uuid` ≥ 1.27.
- Dependency updates: `tokio` 1.53.3, `serde_json` 1.0.154, `thiserror` 2.0.21, `uuid` 1.28.0, `base64` 0.23.1, `futures-util` 0.3.34.
- `tokio-tungstenite` 0.24 → 0.30. No public API change: WebSocket errors were already surfaced as `AlpacaError::WebSocket(String)`.

### Fixed
- Broker journals were non-functional. All of these were verified against the `docs.alpaca.markets/us/reference` pages, and none of them changes the Rust API:
  - `JournalEntryType` was serialized as `CASH`/`SECURITY`; Alpaca uses `JNLC`/`JNLS`. Every journal response failed to deserialize and every journal request sent an invalid `entry_type`.
  - `JournalStatus` was serialized in SCREAMING_SNAKE_CASE (`PENDING`); Alpaca uses lowercase (`pending`), and `Corrected` is `correct` on the wire.
  - `create_batch_journal` posted to `/v1/journals:batch` instead of `/v1/journals/batch`.
  - `create_reverse_batch_journal` posted to `/v1/journals:batch_reverse` instead of `/v1/journals/reverse_batch`.

### Security
- Bumped `h2` to 0.4.20 in `Cargo.lock` to fix [RUSTSEC-2026-0258](https://rustsec.org/advisories/RUSTSEC-2026-0258) (unbounded queueing of empty DATA frames). This only changes the lockfile — downstream crates pick up the fix with their own `cargo update -p h2`.

## [0.5.0] - 2026-08-01

Catch-up with the Alpaca changelog for 2026-07-16 through 2026-07-29.

### Added
- Tokenization API on `TradingClient`: `mint_tokenized_asset`, `get_tokenization_requests`, `get_tokenization_request`, `get_tokenization_request_by_client_request_id` (`/v2/tokenization/*`).
- Tokenization API on `BrokerClient`: the same four plus `get_tokenization_request_for_account_by_issuer_request_id`, which has no Trading API equivalent (`/v1/accounts/{account_id}/tokenization/*`).
- `Idempotency-Key` support on `create_locate`, so retries return the original locate instead of creating a second one.
- `RestClient::post_with_headers` for endpoints needing per-request headers. The headers replay on every retry attempt.
- `BrokerClient::new_with_url`, the `#[doc(hidden)]` test constructor every other client already had. The Broker API previously had no test coverage at all; adding it is what surfaced the rebalancing bugs below.
- `NonTradeActivityStatus::Pending`.

### Changed
- **Breaking**: `create_locate` takes a new `idempotency_key: Option<&str>` parameter. Pass `None` to keep the previous behavior.
- **Breaking**: `PortfolioHistory.base_value` is now `Option<f64>`. Alpaca marked `equity`, `profit_loss`, `profit_loss_pct` and `base_value` nullable on 2026-07-20; the three array fields were already optional, `base_value` was not and would fail to deserialize on a null.
- **Breaking**: the new `NonTradeActivityStatus` variant may require a new arm in exhaustive `match`es.
- Documented the known error-code values on `Locate.rejection_reason` and `LocateQuoteError.code`, including `quote_unavailable` (added 2026-07-23) and `idempotency_key_conflict`. Both stay `String` rather than becoming enums, since Alpaca keeps adding values.

### Fixed
- **Broker rebalancing endpoints were entirely non-functional.** All 13 methods targeted `/v1/portfolios`, `/v1/subscriptions` and `/v1/runs`; the API serves them under a `/v1/rebalancing` prefix, so every call 404'd.
- **Breaking**: `inactivate_portfolio_by_id` renamed to `archive_portfolio_by_id` and switched from `POST /v1/portfolios/{id}:inactivate` to the real `DELETE /v1/rebalancing/portfolios/{portfolio_id}`.
- **Breaking**: `get_all_runs` returns `ListRunsResponse { runs, next_page_token }` instead of `Vec<RebalancingRun>` — the endpoint returns a paginated object, so the previous return type failed to deserialize every response.
- **Breaking**: `GetRunsRequest` carried `portfolio_id`/`after`/`before`, none of which the endpoint accepts. Replaced with the documented `account_id`, `status`, `type` and `page_token`.
- **Breaking**: `PortfolioStatus` was `SCREAMING_SNAKE_CASE` with an `Active`/`Suspended`/`Inactive` variant set. The API uses lowercase `active`/`inactive`/`needs_adjustment` — there is no `suspended`, and `needs_adjustment` was missing — so every portfolio response failed to deserialize.

### Deprecated
- `TokenizationRequest.account` and `.issuer_account` are modeled as `Option` and superseded by `client_account_id` / `client_external_account_id`. Alpaca removes them on 2026-10-15.

## [0.4.1] - 2026-07-22

### Changed
- Relicensed under dual `MIT OR Apache-2.0` (previously MIT-only), matching the Rust ecosystem convention and adding Apache-2.0's explicit patent grant. Applies to releases from this version onward; already-published versions (0.1.0–0.4.0) remain MIT-only as published.

## [0.4.0] - 2026-07-22

### Added
- GitHub Actions CI: build, test, `cargo fmt --check`, and `cargo clippy -D warnings` on stable, plus a dedicated MSRV job.
- `CLAUDE.md` with architecture and command reference for AI-assisted development.

### Changed
- Declared `rust-version = "1.88"` in `Cargo.toml`. The README's previous `rust-1.75+` badge was never enforced and was wrong — verified locally that 1.88 is the real minimum.
- Applied `cargo fmt` across the whole tree and fixed 3 pre-existing clippy lints.
- Bumped `actions/checkout` v4 → v7 in CI to resolve a Node.js 20 deprecation warning.

## [0.3.0] - 2026-07-17

### Added
- Locates API for hard-to-borrow trading: `TradingClient::create_locate`, `get_locates`, `get_locate`, `get_locate_quotes` (`/v1/locates`).
- DMA order routing: opt-in `advanced_instructions` on order create/replace (`NYSE`/`NASDAQ`/`ARCA`/`IEX`/`MEMX` destinations, `display_qty`).
- New fields: `Order.ratio_qty`, `Position.prev_swap_rate`, `NonTradeActivity.currency`, `ReverseSplit.new_symbol`, broker `Account.allow_instant_ach` / `instant_ach_blocked`.
- New enum variants: `AssetClass` (`us_index`, `treasury`, `corporate`, `global_equity`, `us_equity_chain`, `ipo`), `AccountStatus::AccountClosedPending`, broker `JournalStatus::ActivityCreated`.

### Changed
- **Breaking**: new enum variants on `AssetClass`/`AccountStatus`/`JournalStatus` may require new arms in exhaustive `match`es.

### Deprecated
- `Asset.easy_to_borrow` is now `Option<bool>` and deprecated in favor of `Asset.borrow_status`. Alpaca removes the field from the API on 2026-09-22.

## [0.2.0] - 2026-07-11

### Changed
- **Breaking**: removed PDT (Pattern Day Trader) fields, matching their removal from the Alpaca API on 2026-07-06.
- Trading stream auth/subscription events now log at info level.

### Fixed
- Trading stream auth protocol corrected — connections were silently unauthorized.

## [0.1.2] - 2026-05-09

### Added
- `get_option_exchange_codes` on `OptionHistoricalDataClient`.

## [0.1.1] - 2026-05-06

### Fixed
- Corrected Alpaca API endpoints, serde field mappings, and WebSocket URLs.

### Added
- crates.io badge in README.

## [0.1.0] - 2026-05-03

### Added
- Initial release: async Rust SDK mirroring alpaca-py, covering Trading, Broker, and Market Data (historical + live streaming) APIs.
- Structured tracing across the REST client, WebSocket connections, and `TradingStream`.
- Release profile optimized for production builds (LTO, strip, `panic = "abort"`).

### Changed
- REST client retry switched to exponential backoff.

### Fixed
- Silent failures in the WebSocket connection, `TradingStream`, and live stream handlers now surface via tracing instead of failing silently.

[Unreleased]: https://github.com/kfuangsung/alpacars/compare/v0.12.1...HEAD
[0.12.1]: https://github.com/kfuangsung/alpacars/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/kfuangsung/alpacars/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/kfuangsung/alpacars/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/kfuangsung/alpacars/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/kfuangsung/alpacars/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/kfuangsung/alpacars/compare/v0.7.2...v0.8.0
[0.7.2]: https://github.com/kfuangsung/alpacars/compare/v0.7.1...v0.7.2
[0.7.1]: https://github.com/kfuangsung/alpacars/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/kfuangsung/alpacars/compare/v0.6.2...v0.7.0
[0.6.2]: https://github.com/kfuangsung/alpacars/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/kfuangsung/alpacars/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/kfuangsung/alpacars/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/kfuangsung/alpacars/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/kfuangsung/alpacars/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/kfuangsung/alpacars/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/kfuangsung/alpacars/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/kfuangsung/alpacars/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/kfuangsung/alpacars/compare/v0.1.2...v0.2.0
[0.1.2]: https://github.com/kfuangsung/alpacars/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/kfuangsung/alpacars/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/kfuangsung/alpacars/releases/tag/v0.1.0
