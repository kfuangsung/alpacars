//! Multi-market clocks and calendars, with the market codes of changelog 2026-12-17. The
//! references (clock-1, clock-2, calendar-6) have no response examples, so the bodies are built
//! from their schemas.

mod common;

use alpacars::trading::enums::MarketPhase;
use alpacars::trading::requests::{GetMarketCalendarRequest, GetMarketClocksRequest};
use common::{pairs, requests};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CLOCKS: &str = r#"{"clocks": [{
  "market": {"acronym": "XWBO", "mic": "XWBO", "name": "Wiener Boerse",
             "timezone": "Europe/Vienna"},
  "timestamp": "2026-12-17T10:00:00+01:00", "is_market_day": true,
  "next_market_open": "2026-12-18T09:00:00+01:00",
  "next_market_close": "2026-12-17T17:30:00+01:00",
  "phase": "core", "phase_until": "2026-12-17T17:30:00+01:00"}]}"#;

async fn mount(server: &MockServer, url_path: &str, body: &str) {
    Mock::given(method("GET"))
        .and(path(url_path))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .expect(1)
        .mount(server)
        .await;
}

/// The same request and response, on `/v3` for Trading and `/v2` for Broker.
#[tokio::test]
async fn test_market_clocks() {
    let server = MockServer::start().await;
    mount(&server, "/v3/clock", CLOCKS).await;
    mount(&server, "/v2/clock", CLOCKS).await;

    let filter = GetMarketClocksRequest {
        markets: vec!["XWBO".into(), "XMAD".into()],
        time: Some("2026-12-17T09:00:00Z".parse().unwrap()),
    };
    let trading = common::trading_client(&server.uri())
        .get_market_clocks(Some(&filter))
        .await
        .unwrap();
    let broker = common::broker_client(&server.uri())
        .get_market_clocks(Some(&filter))
        .await
        .unwrap();

    for response in [trading, broker] {
        let clock = &response.clocks[0];
        assert_eq!(clock.market.mic.as_deref(), Some("XWBO"));
        assert_eq!(clock.phase, MarketPhase::Core);
        assert!(clock.is_market_day);
        assert_eq!(clock.phase_until, clock.next_market_close);
        assert_eq!(clock.next_market_open.to_string(), "2026-12-18T08:00:00Z");
    }
    for (_, query) in requests(&server).await {
        assert_eq!(
            query,
            pairs(&[("markets", "XWBO,XMAD"), ("time", "2026-12-17T09:00:00Z")])
        );
    }
}

#[tokio::test]
async fn test_broker_market_calendar() {
    let server = MockServer::start().await;
    let body = r#"{"market": {"acronym": "XWBO", "name": "Wiener Boerse",
        "timezone": "Europe/Vienna"},
      "calendar": [{"date": "2026-12-17", "core_start": "2026-12-17T09:00:00+01:00",
        "core_end": "2026-12-17T17:30:00+01:00"}]}"#;
    mount(&server, "/v2/calendar/XWBO", body).await;

    let calendar = common::broker_client(&server.uri())
        .get_market_calendar(
            "XWBO",
            Some(&GetMarketCalendarRequest {
                start: Some(jiff::civil::date(2026, 12, 17)),
                timezone: Some("UTC".into()),
                ..Default::default()
            }),
        )
        .await
        .unwrap();

    assert_eq!(calendar.market.timezone, "Europe/Vienna");
    let start = calendar.calendar[0].core_start;
    assert_eq!(start.to_string(), "2026-12-17T08:00:00Z");
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[("start", "2026-12-17"), ("timezone", "UTC")])
    );
}
