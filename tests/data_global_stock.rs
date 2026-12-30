//! Stocks on non-US exchanges, `/v3/stocks/{feed}` (`delayed_xlon`: changelog 2026-12-04 and
//! 2026-12-22). Every fixture is the response example of the API reference page named above it.

mod common;

use alpacars::data::enums::{GlobalStockFeed, TimeFrame};
use alpacars::data::historical::global_stock::{
    GlobalStockBarsRequest, GlobalStockLatestRequest, GlobalStockTicksRequest,
};
use common::{pairs, requests};
use jiff::Timestamp;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// stockv3bars.
const BARS: &str = r#"{
  "bars": {
    "VOD:XLON": [
      {
        "c": "116.95",
        "h": "117.506",
        "l": "115.6",
        "n": "4274",
        "o": "116.1",
        "t": "2026-11-09T00:00:00Z",
        "v": "41294069",
        "vw": "116.842699"
      },
      {
        "c": "116.6281",
        "h": "119.05",
        "l": "114.3",
        "n": "7210",
        "o": "117.05",
        "t": "2026-11-10T00:00:00Z",
        "v": "98346873",
        "vw": "116.519345"
      }
    ]
  },
  "next_page_token": "MURheXxWT0Q6WExPTnxEfDE3OTQzNTUyMDAwMDAwMDAwMDA="
}"#;

/// stockv3trades.
const TRADES: &str = r#"{
  "next_page_token": "dHJhZGVzfEJNVzpYRVRSfDE3OTQ0OTAyNDgxNjYwNDg4MzJ8RVJGUXww",
  "trades": {
    "BMW:XETR": [
      {
        "m": "XGAT",
        "p": "57.14",
        "s": "400",
        "t": "2026-11-12T13:30:41.54608138Z"
      },
      {
        "m": "CEUX",
        "p": "57.14",
        "s": "10",
        "t": "2026-11-12T13:30:43.05075Z"
      },
      {
        "m": "CEUX",
        "p": "57.14",
        "s": "11",
        "t": "2026-11-12T13:30:43.05077Z"
      },
      {
        "m": "TQEX",
        "p": "57.16",
        "s": "287",
        "t": "2026-11-12T13:30:44.37277Z"
      },
      {
        "m": "XETA",
        "p": "57.16",
        "s": "449",
        "t": "2026-11-12T13:30:48.16554Z"
      }
    ]
  }
}"#;

/// stockv3quotes.
const QUOTES: &str = r#"{
  "next_page_token": "cXVvdGVzfEVOSTpYTUlMfDE3OTQ0OTAyMDMwOTM4NDAwMDB8WFhYWHwyNS42MjV8NTI0fDI1LjYzfDc3Nw==",
  "quotes": {
    "ENI:XMIL": [
      {
        "ap": "25.63",
        "as": "777",
        "bp": "25.62",
        "bs": "2045",
        "t": "2026-11-12T13:30:00.52471Z"
      },
      {
        "ap": "25.63",
        "as": "777",
        "bp": "25.62",
        "bs": "2033",
        "t": "2026-11-12T13:30:01.79933Z"
      },
      {
        "ap": "25.63",
        "as": "777",
        "bp": "25.62",
        "bs": "4343",
        "t": "2026-11-12T13:30:02.87255Z"
      }
    ]
  }
}"#;

/// stockv3latestbars.
const LATEST_BARS: &str = r#"{
  "bars": {
    "BMW:XETR": {
      "c": "57.92",
      "h": "57.92",
      "l": "57.92",
      "n": "1",
      "o": "57.92",
      "t": "2026-11-13T21:58:00Z",
      "v": "87",
      "vw": "57.92"
    }
  }
}"#;

/// stockv3latesttrades.
const LATEST_TRADES: &str = r#"{
  "trades": {
    "BMW:XETR": {
      "m": "SINT",
      "p": "57.92",
      "s": "87",
      "t": "2026-11-13T21:58:07.933045226Z"
    }
  }
}"#;

/// stockv3latestquotes.
const LATEST_QUOTES: &str = r#"{
  "quotes": {
    "VOD:XLON": {
      "ap": "120",
      "as": "55563",
      "bp": "114.2",
      "bs": "4000",
      "t": "2026-11-13T17:30:00.12296Z"
    }
  }
}"#;

/// stockv3snapshots.
const SNAPSHOTS: &str = r#"{
  "snapshots": {
    "BMW:XETR": {
      "daily_bar": {
        "c": "57.92",
        "h": "57.98",
        "l": "56.7",
        "n": "12829",
        "o": "57.08",
        "t": "2026-11-12T23:00:00Z",
        "v": "2044549",
        "vw": "57.541271"
      },
      "latest_quote": {
        "ap": "59.2",
        "as": "150",
        "bp": "55.84",
        "bs": "300",
        "t": "2026-11-13T18:48:19.89115Z"
      },
      "latest_trade": {
        "m": "SINT",
        "p": "57.92",
        "s": "87",
        "t": "2026-11-13T21:58:07.933045226Z"
      },
      "minute_bar": {
        "c": "57.92",
        "h": "57.92",
        "l": "57.92",
        "n": "1",
        "o": "57.92",
        "t": "2026-11-13T21:58:00Z",
        "v": "87",
        "vw": "57.92"
      },
      "prev_daily_bar": {
        "c": "56.76",
        "h": "58.8",
        "l": "56.76",
        "n": "15403",
        "o": "58.32",
        "t": "2026-11-11T23:00:00Z",
        "v": "4858215",
        "vw": "57.939011"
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

#[tokio::test]
async fn test_bars_fetches_every_page() {
    let server = MockServer::start().await;
    let token = mount_pages(&server, "/v3/stocks/delayed_xlon/bars", "bars", BARS).await;

    let bars = common::global_stock_client(&server.uri())
        .get_bars(
            GlobalStockFeed::DelayedXlon,
            &GlobalStockBarsRequest::new(
                ["VOD:XLON"],
                TimeFrame::day(),
                ts("2026-11-09T00:00:00Z"),
            ),
        )
        .await
        .unwrap();

    assert_eq!(bars["VOD:XLON"].len(), 2);
    let bar = &bars["VOD:XLON"][0];
    assert_eq!(bar.symbol, "VOD:XLON");
    assert_eq!(
        [&bar.open, &bar.high, &bar.low, &bar.close],
        ["116.1", "117.506", "115.6", "116.95"]
    );
    assert_eq!([&bar.volume, &bar.trade_count], ["41294069", "4274"]);
    assert_eq!(bar.vwap, "116.842699");

    let requests = requests(&server).await;
    let mut expected = pairs(&[
        ("page_size", "10000"),
        ("start", "2026-11-09T00:00:00Z"),
        ("symbols", "VOD:XLON"),
        ("timeframe", "1Day"),
    ]);
    assert_eq!(requests[0].1, expected);
    expected.push(("page_token".into(), token));
    expected.sort();
    assert_eq!(requests[1].1, expected);
}

#[tokio::test]
async fn test_trades_and_quotes() {
    let server = MockServer::start().await;
    mount_pages(&server, "/v3/stocks/euroctp/trades", "trades", TRADES).await;
    mount_pages(&server, "/v3/stocks/euroctp/quotes", "quotes", QUOTES).await;

    let client = common::global_stock_client(&server.uri());
    let mut req = GlobalStockTicksRequest::new(["BMW:XETR"], ts("2026-11-12T13:30:00Z"));
    req.page_size = Some(5);
    let trades = client
        .get_trades(GlobalStockFeed::Euroctp, &req)
        .await
        .unwrap();
    let trade = &trades["BMW:XETR"][0];
    assert_eq!(
        [&trade.venue, &trade.price, &trade.size],
        ["XGAT", "57.14", "400"]
    );
    assert_eq!(trade.trade_id, None);
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[
            ("page_size", "5"),
            ("start", "2026-11-12T13:30:00Z"),
            ("symbols", "BMW:XETR"),
        ])
    );

    req.symbols = vec!["ENI:XMIL".into()];
    let quotes = client
        .get_quotes(GlobalStockFeed::Euroctp, &req)
        .await
        .unwrap();
    assert_eq!(quotes["ENI:XMIL"].len(), 3);
    let quote = &quotes["ENI:XMIL"][0];
    assert_eq!([&quote.bid_price, &quote.bid_size], ["25.62", "2045"]);
    assert_eq!([&quote.ask_price, &quote.ask_size], ["25.63", "777"]);
}

#[tokio::test]
async fn test_latest_and_snapshots() {
    let server = MockServer::start().await;
    mount(&server, "/v3/stocks/euroctp/latest/bars", LATEST_BARS).await;
    mount(&server, "/v3/stocks/euroctp/latest/trades", LATEST_TRADES).await;
    mount(&server, "/v3/stocks/xlon/latest/quotes", LATEST_QUOTES).await;
    mount(&server, "/v3/stocks/euroctp/snapshots", SNAPSHOTS).await;

    let client = common::global_stock_client(&server.uri());
    let feed = GlobalStockFeed::Euroctp;
    let bmw = GlobalStockLatestRequest {
        symbols: vec!["BMW:XETR".into()],
    };
    let bars = client.get_latest_bars(feed, &bmw).await.unwrap();
    assert_eq!(bars["BMW:XETR"].close, "57.92");
    let trades = client.get_latest_trades(feed, &bmw).await.unwrap();
    assert_eq!(trades["BMW:XETR"].venue, "SINT");

    let snapshots = client.get_snapshots(feed, &bmw).await.unwrap();
    let snapshot = &snapshots["BMW:XETR"];
    assert_eq!(snapshot.symbol, "BMW:XETR");
    assert_eq!(snapshot.latest_trade.as_ref().unwrap().size, "87");
    assert_eq!(snapshot.latest_quote.as_ref().unwrap().bid_price, "55.84");
    assert_eq!(snapshot.minute_bar.as_ref().unwrap().trade_count, "1");
    assert_eq!(snapshot.daily_bar.as_ref().unwrap().open, "57.08");
    let previous = snapshot.prev_daily_bar.as_ref().unwrap();
    assert_eq!(
        (previous.symbol.as_str(), previous.close.as_str()),
        ("BMW:XETR", "56.76")
    );

    let vodafone = GlobalStockLatestRequest {
        symbols: vec!["VOD:XLON".into()],
    };
    let quotes = client
        .get_latest_quotes(GlobalStockFeed::Xlon, &vodafone)
        .await
        .unwrap();
    assert_eq!(quotes["VOD:XLON"].ask_price, "120");
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[("symbols", "BMW:XETR")])
    );
}
