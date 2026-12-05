//! Request and response fields Alpaca added between 2026-11-21 and 2026-12-04, in the shapes
//! the API references document. Fixtures are the references' own examples where they have one,
//! and are otherwise built from the schema's property examples.

mod common;

use alpacars::data::enums::{StockTradeUpdate, TakerSide};
use alpacars::data::historical::stock::StockLatestRequest;
use alpacars::data::models::Trade;
use alpacars::trading::enums::{
    AssetClass, AssetExchange, EventOutcome, OrderSide, OrderType, PositionSide, TimeInForce,
};
use alpacars::trading::models::{MarketCalendarDay, Position, Watchlist};
use alpacars::trading::requests::OrderRequest;
use serde_json::json;
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// postorder, response example `EventContractOrderResponse` (changelog 2026-12-02).
const EVENT_CONTRACT_ORDER_RESPONSE: &str = r#"{
  "asset_class": "event_contract",
  "asset_id": "c3d91a07-5e42-4b88-a1f6-7e0b2c4d8a90",
  "canceled_at": null,
  "client_order_id": "4f2c9a10-8e7b-4d61-a3c5-91b0e6d27f48",
  "created_at": "2026-11-24T15:04:12.418372Z",
  "event_outcome": "yes",
  "expired_at": null,
  "extended_hours": false,
  "failed_at": null,
  "filled_at": null,
  "filled_avg_price": null,
  "filled_qty": "0",
  "hwm": null,
  "id": "a1c4e8b2-6d3f-4a90-9c17-2b8e5f0d4a61",
  "legs": null,
  "limit_price": "0.65",
  "notional": null,
  "order_class": "",
  "order_type": "limit",
  "position_intent": "buy_to_open",
  "qty": "10",
  "replaced_at": null,
  "replaced_by": null,
  "replaces": null,
  "side": "buy",
  "source": null,
  "status": "accepted",
  "stop_price": null,
  "submitted_at": "2026-11-24T15:04:12.402119Z",
  "subtag": null,
  "symbol": "KXFED-26DEC-T4.00",
  "time_in_force": "day",
  "trail_percent": null,
  "trail_price": null,
  "type": "limit",
  "updated_at": "2026-11-24T15:04:12.418372Z"
}"#;

/// postorder: the body is the request example `Event Contract`, and the response the example
/// above.
#[tokio::test]
async fn test_submit_event_contract_order() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v2/orders"))
        .and(body_json(json!({
            "event_outcome": "yes",
            "limit_price": "0.65",
            "qty": "10",
            "side": "buy",
            "symbol": "KXFED-26DEC-T4.00",
            "time_in_force": "day",
            "type": "limit"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_string(EVENT_CONTRACT_ORDER_RESPONSE))
        .expect(1)
        .mount(&server)
        .await;

    let client = common::trading_client(&server.uri());
    let req = OrderRequest {
        event_outcome: Some(EventOutcome::Yes),
        ..OrderRequest::limit(
            "KXFED-26DEC-T4.00",
            OrderSide::Buy,
            "10",
            "0.65",
            TimeInForce::Day,
        )
    };
    let order = client.submit_order(&req).await.unwrap();
    assert_eq!(order.asset_class, Some(AssetClass::EventContract));
    assert_eq!(order.event_outcome, Some(EventOutcome::Yes));
    assert_eq!(order.order_type, Some(OrderType::Limit));
}

/// postorder: `gtd` takes an `expires_at` (the property's example value).
#[test]
fn test_gtd_order_sends_expires_at() {
    let req = OrderRequest {
        event_outcome: Some(EventOutcome::No),
        expires_at: Some("2026-12-31T21:00:00Z".parse().unwrap()),
        ..OrderRequest::limit(
            "KXFED-26DEC-T4.00",
            OrderSide::Buy,
            "10",
            "0.35",
            TimeInForce::Gtd,
        )
    };
    let body = serde_json::to_value(&req).unwrap();
    assert_eq!(body["time_in_force"], "gtd");
    assert_eq!(body["expires_at"], "2026-12-31T21:00:00Z");
    assert_eq!(body["event_outcome"], "no");

    // Neither field is sent on an ordinary order.
    let plain = serde_json::to_value(OrderRequest::market("AAPL", OrderSide::Buy, "1")).unwrap();
    assert!(plain.get("expires_at").is_none());
    assert!(plain.get("event_outcome").is_none());
}

/// getopenposition, Position example 2 (a Yes position on Kalshi).
#[test]
fn test_event_contract_position() {
    let position: Position = serde_json::from_value(json!({
        "asset_class": "event_contract",
        "asset_id": "c3d91a07-5e42-4b88-a1f6-7e0b2c4d8a90",
        "asset_marginable": false,
        "avg_entry_price": "0.65",
        "change_today": "0.00",
        "cost_basis": "6.50",
        "current_price": "0.65",
        "event_outcome": "yes",
        "exchange": "kalshi",
        "lastday_price": "0.65",
        "market_value": "6.50",
        "qty": "10",
        "qty_available": "10",
        "side": "long",
        "symbol": "KXFED-26DEC-T4.00",
        "unrealized_intraday_pl": "0.00",
        "unrealized_intraday_plpc": "0.00",
        "unrealized_pl": "0.00",
        "unrealized_plpc": "0.00"
    }))
    .unwrap();
    assert_eq!(position.exchange, AssetExchange::Kalshi);
    assert_eq!(position.asset_class, AssetClass::EventContract);
    assert_eq!(position.event_outcome, Some(EventOutcome::Yes));
    assert_eq!(position.side, PositionSide::Long);
}

/// updatewatchlistbyid, Watchlist example: an equity and an option contract, whose exchange is
/// `""` (changelog 2026-12-01).
#[tokio::test]
async fn test_watchlist_with_option_contract() {
    let server = MockServer::start().await;
    let id = "3174d6df-7726-44b4-a5bd-7fda5ae6e009";
    Mock::given(method("GET"))
        .and(path(format!("/v2/watchlists/{id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "account_id": "abe25343-a7ba-4255-bdeb-f7e013e9ee5d",
            "assets": [
                {"borrow_status": "easy_to_borrow", "class": "us_equity", "exchange": "NASDAQ",
                 "fractionable": true, "id": "8ccae427-5dd0-45b3-b5fe-7ba5e422c766",
                 "marginable": true, "name": "Tesla, Inc. Common Stock", "shortable": true,
                 "status": "active", "symbol": "TSLA", "tradable": true},
                {"attributes": [], "class": "us_option", "exchange": "", "fractionable": false,
                 "id": "98359ef7-5124-49f3-85ea-5cf02df6defa",
                 "maintenance_margin_requirement": 0, "margin_requirement_long": "0",
                 "margin_requirement_short": "0", "marginable": false,
                 "name": "AAPL Jun 20 2025 100 Call", "shortable": false, "status": "active",
                 "symbol": "AAPL250620C00100000", "tradable": true}
            ],
            "created_at": "2022-01-31T21:49:05.14628Z",
            "id": id,
            "name": "Primary Watchlist",
            "updated_at": "2022-01-31T21:49:05.14628Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = common::trading_client(&server.uri());
    let watchlist: Watchlist = client
        .get_watchlist_by_id(&id.parse::<Uuid>().unwrap())
        .await
        .unwrap();
    let assets = watchlist.assets.unwrap();
    assert_eq!(assets[1].asset_class, Some(AssetClass::UsOption));
    assert_eq!(assets[1].exchange, Some(AssetExchange::Empty));
    assert_eq!(assets[1].symbol, "AAPL250620C00100000");
}

/// calendar_day: `overnight_start` / `overnight_end` property examples (changelog 2026-12-03).
#[test]
fn test_calendar_day_overnight_session() {
    let day: MarketCalendarDay = serde_json::from_value(json!({
        "date": "2025-01-02",
        "overnight_start": "2025-01-01T21:00:00-05:00",
        "overnight_end": "2025-01-02T04:00:00-05:00",
        "core_start": "2025-01-02T09:30:00-05:00",
        "core_end": "2025-01-02T16:00:00-05:00"
    }))
    .unwrap();
    assert_eq!(
        day.overnight_start.unwrap().to_string(),
        "2025-01-02T02:00:00Z"
    );
    assert_eq!(
        day.overnight_end.unwrap().to_string(),
        "2025-01-02T09:00:00Z"
    );
}

/// stock_trade `u` uses `stock_trade_update`, crypto_trade `tks` uses `crypto_taker_side`
/// (changelog 2026-11-27). The crypto trade is the cryptotrades response example.
#[test]
fn test_trade_update_and_taker_side() {
    let stock: Trade = serde_json::from_value(json!({
        "t": "2022-03-18T14:02:09.722539521Z", "x": "D", "p": 161.2958, "s": 100,
        "c": ["@"], "i": 22730, "z": "C", "u": "corrected"
    }))
    .unwrap();
    assert_eq!(stock.update, Some(StockTradeUpdate::Corrected));
    assert_eq!(stock.taker_side, None);

    let crypto: Trade = serde_json::from_value(json!({
        "i": 31455289, "p": 29791, "s": 0.0016, "t": "2022-05-18T12:01:00.537052Z", "tks": "S"
    }))
    .unwrap();
    assert_eq!(crypto.taker_side, Some(TakerSide::Sell));
    assert_eq!(crypto.update, None);

    let unreported: Trade = serde_json::from_value(json!({
        "i": 1, "p": 1.0, "s": 1.0, "t": "2022-05-18T12:01:00Z", "tks": "-"
    }))
    .unwrap();
    assert_eq!(unreported.taker_side, Some(TakerSide::Unreported));
}

/// stocklatesttrades: the optional `End-User-Id` header (changelog 2026-11-24) is sent on every
/// request once set, and not at all otherwise.
#[tokio::test]
async fn test_stock_client_end_user_id() {
    let server = MockServer::start().await;
    let end_user = "6f1c3a52-8d4e-4b7a-9c21-3e8f0d4b6a17";
    let body = r#"{"trades": {"AAPL": {"t": "2022-03-18T14:02:09.722539521Z", "x": "D",
        "p": 161.2958, "s": 100, "c": ["@"], "i": 22730, "z": "C"}}}"#;
    Mock::given(method("GET"))
        .and(path("/v2/stocks/trades/latest"))
        .and(header("End-User-Id", end_user))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v2/stocks/trades/latest"))
        .and(NoHeader("end-user-id"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .expect(1)
        .mount(&server)
        .await;

    let req = StockLatestRequest {
        symbols: vec!["AAPL".to_string()],
        ..Default::default()
    };
    let client = common::stock_client(&server.uri());
    client.get_stock_latest_trade(&req).await.unwrap();
    client
        .with_end_user_id(end_user.parse().unwrap())
        .get_stock_latest_trade(&req)
        .await
        .unwrap();
}

struct NoHeader(&'static str);

impl wiremock::Match for NoHeader {
    fn matches(&self, request: &wiremock::Request) -> bool {
        !request.headers.contains_key(self.0)
    }
}
