//! JIT limits and the settlement lists (changelog 2026-12-17). The limits fixtures are
//! get-v1-transfers-jit-limits' response examples; the settlement references have none, so
//! those are built from the SettlementResponse schema.

mod common;

use alpacars::broker::enums::{JitAssetClass, SettlementStatus};
use alpacars::broker::requests::ListSettlementsRequest;
use common::{pairs, requests};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MULTI_CURRENCY: &str = r#"{"cash_held": "20000", "correspondent": "EXMP", "currencies": [
  {"cash_held": "0", "currency": "EUR", "daily_net_limit": "2000000", "executed_buys": "500000",
   "executed_sells": "87700", "in_use_limit": "412300", "open_buys": "0", "open_sells": "0"},
  {"cash_held": "20000", "currency": "USD", "daily_net_limit": "4500000",
   "executed_buys": "2100000", "executed_sells": "300000", "in_use_limit": "2755125.54",
   "open_buys": "935125.54", "open_sells": "0"}],
  "daily_net_limit": "4500000", "executed_buys": "2100000", "executed_sells": "300000",
  "in_use_limit": "2755125.54", "open_buys": "935125.54", "open_sells": "0"}"#;

const CRYPTO: &str = r#"{"correspondent": "EXMP", "daily_net_limit": "250000",
  "executed_buys": "10000", "executed_sells": "2500", "in_use_limit": "12500",
  "open_buys": "5000", "open_sells": "0"}"#;

async fn mount(server: &MockServer, url_path: &str, body: &str) {
    Mock::given(method("GET"))
        .and(path(url_path))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn test_jit_limit_per_currency() {
    let server = MockServer::start().await;
    mount(&server, "/v1/transfers/jit/limits", MULTI_CURRENCY).await;

    let limit = common::broker_client(&server.uri())
        .get_jit_daily_trading_limit(None)
        .await
        .unwrap();

    assert_eq!(limit.correspondent, "EXMP");
    assert_eq!(limit.cash_held.as_deref(), Some("20000"));
    let currencies = limit.currencies.unwrap();
    assert_eq!(currencies[0].currency, "EUR");
    assert_eq!(currencies[0].in_use_limit, "412300");
    assert_eq!(currencies[1].open_buys, "935125.54");
    assert_eq!(requests(&server).await[0].1, vec![]);
}

/// Crypto omits `currencies` and `cash_held`.
#[tokio::test]
async fn test_jit_limit_crypto() {
    let server = MockServer::start().await;
    mount(&server, "/v1/transfers/jit/limits", CRYPTO).await;

    let limit = common::broker_client(&server.uri())
        .get_jit_daily_trading_limit(Some(JitAssetClass::Crypto))
        .await
        .unwrap();

    assert_eq!(limit.in_use_limit, "12500");
    assert!(limit.currencies.is_none() && limit.cash_held.is_none());
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[("asset_class", "crypto")])
    );
}

#[tokio::test]
async fn test_settlement_lists() {
    let server = MockServer::start().await;
    let page = r#"{"settlements": [{
        "id": "6f1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d", "total_amount": "1500.25",
        "status": "AWAITING_ADDITIONAL_FUNDS", "asset_class": "us_equity", "currency": "USD",
        "created_at": "2026-12-01T15:04:05Z", "updated_at": "2026-12-01T15:05:05Z"}],
        "next_page_token": "abc"}"#;
    mount(&server, "/v1/jit/settlements", page).await;
    // Without `limit` there is no `next_page_token`.
    let all = r#"{"settlements": [{
        "id": "6f1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d", "total_amount": "10",
        "interest_amount": "0.12", "status": "FAILED", "reason": "interest changed",
        "created_at": "2026-12-01T15:04:05Z", "updated_at": "2026-12-01T15:05:05Z"}]}"#;
    mount(&server, "/v1/instant_funding/settlements", all).await;

    let client = common::broker_client(&server.uri());
    let jit = client
        .get_jit_settlements(Some(&ListSettlementsRequest {
            statuses: vec![
                SettlementStatus::Pending,
                SettlementStatus::AwaitingAdditionalFunds,
            ],
            limit: Some(1),
            page_token: Some("xyz".into()),
        }))
        .await
        .unwrap();
    assert_eq!(jit.next_page_token.as_deref(), Some("abc"));
    let s = &jit.settlements[0];
    assert_eq!(s.status, SettlementStatus::AwaitingAdditionalFunds);
    assert_eq!(s.asset_class, Some(JitAssetClass::UsEquity));
    assert_eq!(s.total_amount, "1500.25");

    let funding = client.get_instant_funding_settlements(None).await.unwrap();
    assert!(funding.next_page_token.is_none());
    let s = &funding.settlements[0];
    assert_eq!(s.interest_amount.as_deref(), Some("0.12"));
    assert_eq!(s.reason.as_deref(), Some("interest changed"));

    let requests = requests(&server).await;
    assert_eq!(
        requests[0].1,
        pairs(&[
            ("limit", "1"),
            ("page_token", "xyz"),
            ("statuses", "PENDING,AWAITING_ADDITIONAL_FUNDS"),
        ])
    );
    assert_eq!(requests[1].1, vec![]);
}
