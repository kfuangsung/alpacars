//! Request and response fields Alpaca added between 2026-12-05 and 2026-12-23. Fixtures are the
//! API references' own examples.

mod common;

use alpacars::data::enums::DataFeed;
use alpacars::data::historical::corporate_actions::CorporateActionsRequest;
use alpacars::data::historical::stock::StockTradesRequest;
use alpacars::trading::enums::{BrokerReason, OrderOrigin};
use alpacars::trading::models::Order;
use alpacars::trading::requests::GetTokenizationRequestsRequest;
use common::{pairs, requests};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn mount(server: &MockServer, url_path: &str, body: &str) {
    Mock::given(method("GET"))
        .and(path(url_path))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .expect(1)
        .mount(server)
        .await;
}

/// subscribetotradev2sse: the order of the margin call fill example (changelog 2026-12-07).
const MARGIN_CALL_ORDER: &str = r#"{
  "asset_class": "us_equity",
  "asset_id": "b0b6dd9d-8b9b-48a9-ba46-b9d54906e415",
  "broker_reason": "margin_call",
  "cancel_requested_at": null,
  "canceled_at": null,
  "client_order_id": "0f4c2a9e-6b1d-4f3a-8e7c-2d5b9a1c6e30",
  "created_at": "2026-11-16T15:30:01.918274Z",
  "expired_at": null,
  "extended_hours": false,
  "failed_at": null,
  "filled_at": "2026-11-16T15:30:02.476512Z",
  "filled_avg_price": "228.41",
  "filled_qty": "12",
  "hwm": null,
  "id": "9a3e7c1b-4d2f-4b8a-9e6c-1f0d5a3b7c82",
  "legs": null,
  "limit_price": null,
  "notional": null,
  "order_class": "",
  "order_type": "market",
  "origin": "broker",
  "position_intent": "sell_to_close",
  "qty": "12",
  "replaced_at": null,
  "replaced_by": null,
  "replaces": null,
  "side": "sell",
  "status": "filled",
  "stop_price": null,
  "submitted_at": "2026-11-16T15:30:01.927105Z",
  "symbol": "AAPL",
  "time_in_force": "day",
  "trail_percent": null,
  "trail_price": null,
  "type": "market",
  "updated_at": "2026-11-16T15:30:02.479861Z"
}"#;

#[test]
fn test_order_origin_and_broker_reason() {
    let order: Order = serde_json::from_str(MARGIN_CALL_ORDER).unwrap();
    assert_eq!(order.origin, Some(OrderOrigin::Broker));
    assert_eq!(order.broker_reason, Some(BrokerReason::MarginCall));

    // Both are `null` on orders created before the fields existed.
    let old = MARGIN_CALL_ORDER
        .replace(r#""broker""#, "null")
        .replace(r#""margin_call""#, "null");
    let order: Order = serde_json::from_str(&old).unwrap();
    assert_eq!((order.origin, order.broker_reason), (None, None));
}

/// stocktrades stock_trade: `f`, the trade reporting facility, omitted when a print has none
/// (changelog 2026-12-18). `feed=bruce` is new too (changelog 2026-12-14).
#[tokio::test]
async fn test_stock_trade_reporting_facility_and_bruce_feed() {
    let server = MockServer::start().await;
    let trade = r#""c": ["@", "T"], "i": 1, "p": 178.26, "s": 246,
        "t": "2022-01-03T09:00:00.086175744Z", "x": "D", "z": "C""#;
    let body = format!(
        r#"{{"trades": {{"AAPL": [{{"f": "Q", {trade}}}, {{"f": " ", {trade}}}, {{{trade}}}]}},
            "next_page_token": null}}"#
    );
    mount(&server, "/v2/stocks/trades", &body).await;

    let trades = common::stock_client(&server.uri())
        .get_stock_trades(&StockTradesRequest {
            symbols: vec!["AAPL".into()],
            feed: Some(DataFeed::Bruce),
            ..Default::default()
        })
        .await
        .unwrap();

    let facilities: Vec<_> = trades["AAPL"]
        .iter()
        .map(|t| t.trade_reporting_facility.as_deref())
        .collect();
    assert_eq!(facilities, [Some("Q"), Some(" "), None]);
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[("feed", "bruce"), ("limit", "10000"), ("symbols", "AAPL")])
    );
}

/// corporateactions stock_dividend (changelog 2026-12-12).
#[tokio::test]
async fn test_stock_dividend_additional_rate() {
    let server = MockServer::start().await;
    mount(
        &server,
        "/v1/corporate-actions",
        r#"{"corporate_actions": {"stock_dividends": [{
            "additional_rate": 0.05,
            "cusip": "605015106",
            "ex_date": "2023-05-19",
            "id": "3ae94c30-2d37-473a-bf29-5f7b4ab6d3ca",
            "payable_date": "2023-05-05",
            "process_date": "2023-05-19",
            "rate": 1.05,
            "record_date": "2023-05-22",
            "symbol": "MSBC"
        }]}, "next_page_token": null}"#,
    )
    .await;

    let actions = common::corporate_actions_client(&server.uri())
        .get_corporate_actions(&CorporateActionsRequest::default())
        .await
        .unwrap();

    let dividend = &actions.stock_dividends.unwrap()[0];
    assert_eq!(
        (dividend.rate, dividend.additional_rate),
        (1.05, Some(0.05))
    );
}

/// stockmetaexchanges: the optional `feed` (changelog 2026-12-14); the body is the schema's
/// example.
#[tokio::test]
async fn test_stock_exchange_codes_per_feed() {
    for (feed, query) in [
        (Some(DataFeed::Boats), pairs(&[("feed", "boats")])),
        (None, vec![]),
    ] {
        let server = MockServer::start().await;
        let body = r#"{"N": "New York Stock Exchange", "V": "IEX"}"#;
        mount(&server, "/v2/stocks/meta/exchanges", body).await;
        let codes = common::stock_client(&server.uri())
            .get_stock_exchange_codes(feed)
            .await
            .unwrap();
        assert_eq!(codes["V"], "IEX");
        assert_eq!(requests(&server).await[0].1, query);
    }
}

/// gettokenizationrequests and gettokenizationrequestsbroker: `limit` (changelog 2026-12-23).
#[tokio::test]
async fn test_tokenization_requests_limit() {
    let server = MockServer::start().await;
    let account = "b1f9c2d4-5e6a-4b7c-8d9e-0f1a2b3c4d5e";
    let broker_path = format!("/v1/accounts/{account}/tokenization/requests");
    mount(&server, "/v2/tokenization/requests", "[]").await;
    mount(&server, &broker_path, "[]").await;

    let filter = GetTokenizationRequestsRequest {
        limit: Some(500),
        before: Some("2026-12-23T00:00:00Z".parse().unwrap()),
        ..Default::default()
    };
    common::trading_client(&server.uri())
        .get_tokenization_requests(Some(&filter))
        .await
        .unwrap();
    common::broker_client(&server.uri())
        .get_tokenization_requests_for_account(&account.parse().unwrap(), Some(&filter))
        .await
        .unwrap();

    for (_, query) in requests(&server).await {
        assert_eq!(
            query,
            pairs(&[("before", "2026-12-23T00:00:00Z"), ("limit", "500")])
        );
    }
}
