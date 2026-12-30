//! Index market data (changelog 2026-12-14). Every fixture is the response example of the API
//! reference page named above it.

mod common;

use alpacars::data::enums::TimeFrame;
use alpacars::data::historical::index::{IndexBarsRequest, IndexLatestRequest, IndexValuesRequest};
use common::{pairs, requests};
use jiff::Timestamp;
use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// indexbars.
const BARS: &str = r#"{
  "bars": {
    "SPX": [
      {
        "c": 7385.07,
        "h": 7386.12,
        "l": 7383.46,
        "o": 7384.41,
        "t": "2026-05-18T17:00:00Z"
      },
      {
        "c": 7388.21,
        "h": 7388.9,
        "l": 7384.8,
        "o": 7385.07,
        "t": "2026-05-18T17:01:00Z"
      }
    ],
    "VIX": [
      {
        "c": 18.45,
        "h": 18.52,
        "l": 18.31,
        "o": 18.4,
        "t": "2026-05-18T17:00:00Z"
      },
      {
        "c": 18.41,
        "h": 18.49,
        "l": 18.38,
        "o": 18.45,
        "t": "2026-05-18T17:01:00Z"
      }
    ]
  },
  "next_page_token": "U1BYfE18MjAyNi0wNS0xOFQxNzowMjowMFo"
}"#;

/// indexvalues.
const VALUES: &str = r#"{
  "next_page_token": "U1BYfDIwMjYtMDUtMThUMTc6MDA6MDIuMDI1Nlo",
  "values": {
    "SPX": [
      {
        "t": "2026-05-18T17:00:00.0302Z",
        "v": 7384.41
      },
      {
        "t": "2026-05-18T17:00:01.0918Z",
        "v": 7384.07
      },
      {
        "t": "2026-05-18T17:00:02.0256Z",
        "v": 7383.46
      }
    ],
    "VIX": [
      {
        "t": "2026-05-18T17:00:01.3355Z",
        "v": 18.4
      },
      {
        "t": "2026-05-18T17:00:16.3453Z",
        "v": 18.41
      },
      {
        "t": "2026-05-18T17:00:46.354Z",
        "v": 18.45
      }
    ]
  }
}"#;

/// indexlatestbars.
const LATEST_BARS: &str = r#"{
  "bars": {
    "SPX": {
      "c": 7385.07,
      "h": 7386.12,
      "l": 7383.46,
      "o": 7384.41,
      "t": "2026-05-18T17:00:00Z"
    },
    "VIX": {
      "c": 18.45,
      "h": 18.52,
      "l": 18.31,
      "o": 18.4,
      "t": "2026-05-18T17:00:00Z"
    }
  }
}"#;

/// indexlatestvalues.
const LATEST_VALUES: &str = r#"{
  "values": {
    "SPX": {
      "t": "2026-05-18T17:00:02.0256Z",
      "v": 7383.46
    },
    "VIX": {
      "t": "2026-05-18T17:00:46.354Z",
      "v": 18.45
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

#[tokio::test]
async fn test_index_bars_fetches_every_page() {
    let server = MockServer::start().await;
    let token = mount_pages(&server, "/v1beta1/indices/bars", "bars", BARS).await;

    let mut req = IndexBarsRequest::new(["SPX", "VIX"], TimeFrame::minute());
    req.start = Some("2026-05-18T17:00:00Z".parse().unwrap());
    let bars = common::index_client(&server.uri())
        .get_index_bars(&req)
        .await
        .unwrap();

    assert_eq!((bars["SPX"].len(), bars["VIX"].len()), (2, 2));
    let bar = &bars["SPX"][0];
    assert_eq!(bar.symbol, "SPX");
    assert_eq!(
        (bar.open, bar.high, bar.low, bar.close),
        (7384.41, 7386.12, 7383.46, 7385.07)
    );

    let requests = requests(&server).await;
    let mut expected = pairs(&[
        ("limit", "10000"),
        ("start", "2026-05-18T17:00:00Z"),
        ("symbols", "SPX,VIX"),
        ("timeframe", "1Min"),
    ]);
    assert_eq!(requests[0].1, expected);
    expected.push(("page_token".into(), token));
    expected.sort();
    assert_eq!(requests[1].1, expected);
}

#[tokio::test]
async fn test_index_values() {
    let server = MockServer::start().await;
    mount_pages(&server, "/v1beta1/indices/values", "values", VALUES).await;

    let values = common::index_client(&server.uri())
        .get_index_values(&IndexValuesRequest {
            symbols: vec!["SPX".into(), "VIX".into()],
            limit: Some(500),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(values["SPX"].len(), 3);
    let value = &values["VIX"][2];
    assert_eq!((value.symbol.as_str(), value.value), ("VIX", 18.45));
    let at: Timestamp = "2026-05-18T17:00:46.354Z".parse().unwrap();
    assert_eq!(value.timestamp, at);
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[("limit", "500"), ("symbols", "SPX,VIX")])
    );
}

#[tokio::test]
async fn test_index_latest() {
    let server = MockServer::start().await;
    mount(&server, "/v1beta1/indices/latest/bars", LATEST_BARS).await;
    mount(&server, "/v1beta1/indices/latest/values", LATEST_VALUES).await;

    let client = common::index_client(&server.uri());
    let req = IndexLatestRequest {
        symbols: vec!["SPX".into(), "VIX".into()],
    };
    let bars = client.get_index_latest_bars(&req).await.unwrap();
    assert_eq!(
        (bars["VIX"].symbol.as_str(), bars["VIX"].close),
        ("VIX", 18.45)
    );
    let values = client.get_index_latest_values(&req).await.unwrap();
    assert_eq!(values["SPX"].value, 7383.46);

    for (_, query) in requests(&server).await {
        assert_eq!(query, pairs(&[("symbols", "SPX,VIX")]));
    }
}
