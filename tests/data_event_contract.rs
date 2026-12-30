//! Event contract market data (changelog 2026-12-09). Every fixture is the response example of
//! the API reference page named above it.

mod common;

use alpacars::common::enums::Sort;
use alpacars::data::enums::{EventContractStatus, EventContractType, TimeFrame};
use alpacars::data::historical::event_contract::{
    EventContractBarsRequest, EventContractContractsRequest, EventContractEventsRequest,
    EventContractLatestRequest, EventContractSeriesRequest, EventContractTicksRequest,
};
use alpacars::data::models::{EventContract, EventContractEventsPage};
use alpacars::trading::enums::EventOutcome;
use common::{pairs, requests};
use jiff::Timestamp;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SYMBOL: &str = "KXHIGHNY-26AUG08-T89";

/// listeventcontractseries.
const SERIES: &str = r#"{
  "next_page_token": "c2VyaWVzX3BhZ2VfdG9rZW4=",
  "series": [
    {
      "categories": [
        "Crypto"
      ],
      "description": "Prediction markets on the weekly close of Bitcoin (BTC/USD).",
      "exchange": "kalshi",
      "recurrence_label": "weekly",
      "series_type": "recurring",
      "subtitle": "Weekly settlements",
      "symbol": "KXBTCPRICE",
      "tags": [
        "btc",
        "crypto",
        "weekly"
      ],
      "title": "Bitcoin Price",
      "updated_at": "2026-07-10T14:32:11.324Z",
      "volume": "125430.5"
    }
  ]
}"#;

/// listeventcontractevents.
const EVENTS: &str = r#"{
  "events": [
    {
      "exchange": "kalshi",
      "series_symbol": "KXBTCPRICE",
      "subtitle": "Weekly BTC settlement",
      "symbol": "KXBTCPRICE-26JUL18",
      "title": "Bitcoin close on July 18, 2026",
      "updated_at": "2026-07-10T14:32:11.324Z"
    }
  ],
  "next_page_token": "ZXZlbnRzX3BhZ2VfdG9rZW4="
}"#;

/// listeventcontractcontracts.
const CONTRACTS: &str = r#"{
  "contracts": [
    {
      "can_close_early": false,
      "categories": [
        "Crypto"
      ],
      "contract_type": "binary",
      "currency": "USD",
      "event_symbol": "KXBTCPRICE-26JUL18",
      "exchange": "kalshi",
      "status": "active",
      "subtitle": "yes",
      "symbol": "KXBTCPRICE-26JUL18-T70000",
      "tags": [
        "btc"
      ],
      "title": "Will BTC close above $70,000 on July 18, 2026?",
      "updated_at": "2026-07-10T14:32:11.324Z"
    }
  ],
  "next_page_token": "Y29udHJhY3RzX3BhZ2VfdG9rZW4="
}"#;

/// listeventcontractcategories.
const CATEGORIES: &str = r#"{
  "Crypto": [
    "btc",
    "eth",
    "stablecoin"
  ],
  "Politics": [
    "election",
    "policy"
  ]
}"#;

/// eventcontractbars.
const BARS: &str = r#"{
  "bars": {
    "KXHIGHNY-26AUG08-T89": [
      {
        "c": "0.23",
        "h": "0.28",
        "l": "0.23",
        "n": 26,
        "o": "0.28",
        "t": "2026-08-07T22:34:00Z",
        "v": "224.1",
        "vw": "0.245045"
      }
    ]
  },
  "next_page_token": "S1hISUdITlktMjZBVUcwOC1UODl8MTc4NjE0MjA1MDgxMzU1NTAwMHx0cmFkZS0x"
}"#;

/// eventcontractquotes.
const QUOTES: &str = r#"{
  "next_page_token": "S1hISUdITlktMjZBVUcwOC1UODl8MTc4NjE0MjMzMzAwMDAwMDAwMHwwLjQ3fDE0fDAuNTF8ODIuODE=",
  "quotes": {
    "KXHIGHNY-26AUG08-T89": [
      {
        "nap": "0.53",
        "nas": "14",
        "nbp": "0.51",
        "nbs": "82.81",
        "t": "2026-08-07T22:38:53.000000000Z",
        "x": "kalshi",
        "yap": "0.49",
        "yas": "82.81",
        "ybp": "0.47",
        "ybs": "14"
      }
    ]
  }
}"#;

/// eventcontracttrades.
const TRADES: &str = r#"{
  "next_page_token": "S1hISUdITlktMjZBVUcwOC1UODl8MTc4NjE0MjA1MDgxMzU1NTAwMHx0cmFkZS0x",
  "trades": {
    "KXHIGHNY-26AUG08-T89": [
      {
        "p": "0.46",
        "s": "13.68",
        "t": "2026-08-07T22:34:10.813555000Z",
        "tks": "no",
        "x": "kalshi"
      }
    ]
  }
}"#;

/// eventcontractlatestbars.
const LATEST_BARS: &str = r#"{
  "bars": {
    "KXHIGHNY-26AUG08-T89": {
      "c": "0.23",
      "h": "0.28",
      "l": "0.23",
      "n": 26,
      "o": "0.28",
      "t": "2026-08-07T22:34:00Z",
      "v": "224.1",
      "vw": "0.245045"
    }
  }
}"#;

/// eventcontractlatestquotes.
const LATEST_QUOTES: &str = r#"{
  "quotes": {
    "KXHIGHNY-26AUG08-T89": {
      "nap": "0.53",
      "nas": "14",
      "nbp": "0.51",
      "nbs": "82.81",
      "t": "2026-08-07T22:38:53.000000000Z",
      "x": "kalshi",
      "yap": "0.49",
      "yas": "82.81",
      "ybp": "0.47",
      "ybs": "14"
    }
  }
}"#;

/// eventcontractlatesttrades.
const LATEST_TRADES: &str = r#"{
  "trades": {
    "KXHIGHNY-26AUG08-T89": {
      "p": "0.46",
      "s": "13.68",
      "t": "2026-08-07T22:34:10.813555000Z",
      "tks": "no",
      "x": "kalshi"
    }
  }
}"#;

/// eventcontractsnapshots.
const SNAPSHOTS: &str = r#"{
  "snapshots": {
    "KXHIGHNY-26AUG08-T89": {
      "latestQuote": {
        "nap": "0.53",
        "nas": "14",
        "nbp": "0.51",
        "nbs": "82.81",
        "t": "2026-08-07T22:38:53.000000000Z",
        "x": "kalshi",
        "yap": "0.49",
        "yas": "82.81",
        "ybp": "0.47",
        "ybs": "14"
      },
      "latestTrade": {
        "p": "0.46",
        "s": "13.68",
        "t": "2026-08-07T22:34:10.813555000Z",
        "tks": "no",
        "x": "kalshi"
      }
    }
  }
}"#;

/// Answers `first` to a request without `page_token`, and an empty last page to one with it.
async fn mount_pages(server: &MockServer, url_path: &str, key: &str, first: &str) -> String {
    let body: Value = serde_json::from_str(first).unwrap();
    let token = body["next_page_token"].as_str().unwrap().to_string();
    Mock::given(method("GET"))
        .and(path(url_path))
        .and(query_param("page_token", &token))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ key: {}, "next_page_token": null })),
        )
        .expect(1)
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(url_path))
        .and(query_param_is_missing("page_token"))
        .respond_with(ResponseTemplate::new(200).set_body_string(first))
        .expect(1)
        .mount(server)
        .await;
    token
}

async fn mount(server: &MockServer, url_path: &str, body: &str) {
    Mock::given(method("GET"))
        .and(path(url_path))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .expect(1)
        .mount(server)
        .await;
}

fn ts(s: &str) -> Timestamp {
    s.parse().unwrap()
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| v.to_string()).collect()
}

#[tokio::test]
async fn test_series() {
    let server = MockServer::start().await;
    mount(&server, "/v1/event_contracts/series", SERIES).await;

    let page = common::event_contract_client(&server.uri())
        .get_event_contract_series(Some(&EventContractSeriesRequest {
            exchanges: strings(&["kalshi"]),
            symbols: strings(&["KXBTCPRICE", "KXFED"]),
            categories: strings(&["Crypto"]),
            tags: strings(&["btc", "weekly"]),
            limit: Some(5),
            page_token: Some("abc".into()),
        }))
        .await
        .unwrap();

    let series = &page.series[0];
    assert_eq!(series.symbol, "KXBTCPRICE");
    assert_eq!(series.categories, ["Crypto"]);
    assert_eq!(series.recurrence_label.as_deref(), Some("weekly"));
    assert_eq!(series.volume.as_deref(), Some("125430.5"));
    assert_eq!(
        page.next_page_token.as_deref(),
        Some("c2VyaWVzX3BhZ2VfdG9rZW4=")
    );
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[
            ("categories", "Crypto"),
            ("exchanges", "kalshi"),
            ("limit", "5"),
            ("page_token", "abc"),
            ("symbols", "KXBTCPRICE,KXFED"),
            ("tags", "btc,weekly"),
        ])
    );
}

/// Empty filters are left out rather than sent as empty strings.
#[tokio::test]
async fn test_events() {
    let server = MockServer::start().await;
    mount(&server, "/v1/event_contracts/events", EVENTS).await;

    let page = common::event_contract_client(&server.uri())
        .get_event_contract_events(Some(&EventContractEventsRequest {
            series_symbols: strings(&["KXBTCPRICE"]),
            has_open_contracts: Some(true),
            include_contracts: Some(false),
            ..Default::default()
        }))
        .await
        .unwrap();

    let event = &page.events[0];
    assert_eq!(event.symbol, "KXBTCPRICE-26JUL18");
    assert_eq!(event.series_symbol.as_deref(), Some("KXBTCPRICE"));
    assert!(event.contracts.is_none());
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[
            ("has_open_contracts", "true"),
            ("include_contracts", "false"),
            ("series_symbols", "KXBTCPRICE"),
        ])
    );
}

/// listeventcontractevents: with `include_contracts`, an event carries full contract objects.
#[test]
fn test_event_with_contracts() {
    let mut body: Value = serde_json::from_str(EVENTS).unwrap();
    let contracts: Value = serde_json::from_str(CONTRACTS).unwrap();
    body["events"][0]["contracts"] = contracts["contracts"].clone();
    let page: EventContractEventsPage = serde_json::from_value(body).unwrap();
    let contracts = page.events[0].contracts.as_ref().unwrap();
    assert_eq!(contracts[0].symbol, "KXBTCPRICE-26JUL18-T70000");
}

#[tokio::test]
async fn test_contracts() {
    let server = MockServer::start().await;
    mount(&server, "/v1/event_contracts/contracts", CONTRACTS).await;

    let page = common::event_contract_client(&server.uri())
        .get_event_contracts(Some(&EventContractContractsRequest {
            status: vec![EventContractStatus::Active, EventContractStatus::Settled],
            event_symbols: strings(&["KXBTCPRICE-26JUL18"]),
            settlement_ts_after: Some(ts("2026-07-01T00:00:00Z")),
            ..Default::default()
        }))
        .await
        .unwrap();

    let contract = &page.contracts[0];
    assert_eq!(contract.contract_type, EventContractType::Binary);
    assert_eq!(contract.status, EventContractStatus::Active);
    assert_eq!(contract.event_symbol, "KXBTCPRICE-26JUL18");
    assert_eq!(contract.currency, "USD");
    assert!(!contract.can_close_early);
    assert!(contract.settlement_ts.is_none());
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[
            ("event_symbols", "KXBTCPRICE-26JUL18"),
            ("settlement_ts_after", "2026-07-01T00:00:00Z"),
            ("status", "active,settled"),
        ])
    );
}

/// The optional fields the reference example leaves out, by their schema names.
#[test]
fn test_settled_contract_fields() {
    let mut body: Value = serde_json::from_str(CONTRACTS).unwrap();
    let contract = &mut body["contracts"][0];
    contract["status"] = json!("settled");
    contract["exchange_status"] = json!("finalized");
    contract["result"] = json!("yes");
    contract["settlement_value"] = json!("1");
    contract["rules_primary"] = json!("primary");
    contract["rules_secondary"] = json!("secondary");
    for (i, key) in [
        "open_ts",
        "close_ts",
        "expected_resolution_ts",
        "latest_resolution_ts",
        "settlement_ts",
    ]
    .iter()
    .enumerate()
    {
        contract[key] = json!(format!("2026-07-1{i}T00:00:00Z"));
    }
    let c: EventContract = serde_json::from_value(contract.clone()).unwrap();
    assert_eq!(c.status, EventContractStatus::Settled);
    assert_eq!(c.exchange_status.as_deref(), Some("finalized"));
    assert_eq!(c.result.as_deref(), Some("yes"));
    assert_eq!(c.settlement_value.as_deref(), Some("1"));
    assert_eq!(c.rules_primary.as_deref(), Some("primary"));
    assert_eq!(c.rules_secondary.as_deref(), Some("secondary"));
    assert_eq!(c.open_ts, Some(ts("2026-07-10T00:00:00Z")));
    assert_eq!(c.close_ts, Some(ts("2026-07-11T00:00:00Z")));
    assert_eq!(c.expected_resolution_ts, Some(ts("2026-07-12T00:00:00Z")));
    assert_eq!(c.latest_resolution_ts, Some(ts("2026-07-13T00:00:00Z")));
    assert_eq!(c.settlement_ts, Some(ts("2026-07-14T00:00:00Z")));
}

#[tokio::test]
async fn test_categories() {
    let server = MockServer::start().await;
    mount(&server, "/v1/event_contracts/categories", CATEGORIES).await;

    let categories = common::event_contract_client(&server.uri())
        .get_event_contract_categories(&["kalshi"])
        .await
        .unwrap();

    assert_eq!(categories["Politics"], ["election", "policy"]);
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[("exchanges", "kalshi")])
    );
}

#[tokio::test]
async fn test_bars_fetches_every_page() {
    let server = MockServer::start().await;
    let token = mount_pages(&server, "/v1/event_contracts/bars", "bars", BARS).await;

    let mut req =
        EventContractBarsRequest::new([SYMBOL], TimeFrame::minute(), ts("2026-08-07T00:00:00Z"));
    req.end = Some(ts("2026-08-08T00:00:00Z"));
    req.sort = Some(Sort::Desc);
    let bars = common::event_contract_client(&server.uri())
        .get_event_contract_bars(&req)
        .await
        .unwrap();

    let bar = &bars[SYMBOL][0];
    assert_eq!(bar.symbol, SYMBOL);
    assert_eq!(bar.timestamp, ts("2026-08-07T22:34:00Z"));
    assert_eq!(
        [&bar.open, &bar.high, &bar.low, &bar.close],
        ["0.28", "0.28", "0.23", "0.23"]
    );
    assert_eq!((bar.volume.as_str(), bar.trade_count), ("224.1", 26));
    assert_eq!(bar.vwap, "0.245045");

    let requests = requests(&server).await;
    let mut expected = pairs(&[
        ("end", "2026-08-08T00:00:00Z"),
        ("exchange", "kalshi"),
        ("limit", "10000"),
        ("sort", "desc"),
        ("start", "2026-08-07T00:00:00Z"),
        ("symbols", SYMBOL),
        ("timeframe", "1Min"),
    ]);
    assert_eq!(requests[0].1, expected);
    expected.push(("page_token".into(), token));
    expected.sort();
    assert_eq!(requests[1].1, expected);
}

#[tokio::test]
async fn test_quotes() {
    let server = MockServer::start().await;
    mount_pages(&server, "/v1/event_contracts/quotes", "quotes", QUOTES).await;

    let mut req = EventContractTicksRequest::new([SYMBOL, "OTHER"], ts("2026-08-07T00:00:00Z"));
    req.limit = Some(50);
    let quotes = common::event_contract_client(&server.uri())
        .get_event_contract_quotes(&req)
        .await
        .unwrap();

    let q = &quotes[SYMBOL][0];
    assert_eq!((q.symbol.as_str(), q.exchange.as_str()), (SYMBOL, "kalshi"));
    assert_eq!([&q.yes_bid_price, &q.yes_bid_size], ["0.47", "14"]);
    assert_eq!([&q.yes_ask_price, &q.yes_ask_size], ["0.49", "82.81"]);
    assert_eq!([&q.no_bid_price, &q.no_bid_size], ["0.51", "82.81"]);
    assert_eq!([&q.no_ask_price, &q.no_ask_size], ["0.53", "14"]);
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[
            ("exchange", "kalshi"),
            ("limit", "50"),
            ("start", "2026-08-07T00:00:00Z"),
            ("symbols", "KXHIGHNY-26AUG08-T89,OTHER"),
        ])
    );
}

#[tokio::test]
async fn test_trades() {
    let server = MockServer::start().await;
    mount_pages(&server, "/v1/event_contracts/trades", "trades", TRADES).await;

    let trades = common::event_contract_client(&server.uri())
        .get_event_contract_trades(&EventContractTicksRequest::new(
            [SYMBOL],
            ts("2026-08-07T00:00:00Z"),
        ))
        .await
        .unwrap();

    let t = &trades[SYMBOL][0];
    assert_eq!((t.symbol.as_str(), t.exchange.as_str()), (SYMBOL, "kalshi"));
    assert_eq!((t.price.as_str(), t.size.as_str()), ("0.46", "13.68"));
    assert_eq!(t.taker_side, EventOutcome::No);
    assert_eq!(t.timestamp, ts("2026-08-07T22:34:10.813555Z"));
}

#[tokio::test]
async fn test_latest_and_snapshots() {
    let server = MockServer::start().await;
    mount(&server, "/v1/event_contracts/latest/bars", LATEST_BARS).await;
    mount(&server, "/v1/event_contracts/latest/quotes", LATEST_QUOTES).await;
    mount(&server, "/v1/event_contracts/latest/trades", LATEST_TRADES).await;
    mount(&server, "/v1/event_contracts/snapshots", SNAPSHOTS).await;

    let client = common::event_contract_client(&server.uri());
    let req = EventContractLatestRequest::new([SYMBOL]);

    let bars = client.get_event_contract_latest_bars(&req).await.unwrap();
    assert_eq!(bars[SYMBOL].close, "0.23");
    let quotes = client.get_event_contract_latest_quotes(&req).await.unwrap();
    assert_eq!(quotes[SYMBOL].yes_bid_price, "0.47");
    let trades = client.get_event_contract_latest_trades(&req).await.unwrap();
    assert_eq!(trades[SYMBOL].price, "0.46");

    let snapshots = client.get_event_contract_snapshots(&req).await.unwrap();
    let snapshot = &snapshots[SYMBOL];
    assert_eq!(snapshot.symbol, SYMBOL);
    assert_eq!(snapshot.latest_trade.as_ref().unwrap().symbol, SYMBOL);
    let quote = snapshot.latest_quote.as_ref().unwrap();
    assert_eq!(quote.no_ask_price, "0.53");
    assert!(snapshot.minute_bar.is_none());

    for (_, query) in requests(&server).await {
        assert_eq!(query, pairs(&[("exchange", "kalshi"), ("symbols", SYMBOL)]));
    }
}
