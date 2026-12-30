//! Server-Sent Events streams.
//!
//! `fixtures/events/*.json` come from docs.alpaca.markets/us/reference: the examples verbatim,
//! and, for streams or fields without one, an object with every property the schema documents.

mod common;

use alpacars::broker::models::*;
use alpacars::broker::requests::{
    AccountStatusEventsRequest, JournalEventsRequest, NonTradingActivityEventsRequest,
};
use alpacars::common::{EventRange, EventStream};
use alpacars::data::enums::{CorporateActionEventType, CorporateActionRegion};
use alpacars::data::historical::corporate_actions::CorporateActionEventsRequest;
use alpacars::data::models::CorporateActionEvent;
use alpacars::trading::models::{ActivityEvent, ActivityEventDetails};
use alpacars::AlpacaError;
use common::{broker_client, corporate_actions_client, pairs, requests, trading_client};
use futures_util::StreamExt;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn fixture(name: &str) -> Vec<Value> {
    let file = format!(
        "{}/tests/fixtures/events/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

/// `": …"` comment, then one message per event.
fn sse(events: &[Value]) -> String {
    let mut body = String::from(": connected\n\n");
    for event in events {
        body.push_str(&format!("id: 1\nevent: message\ndata: {event}\n\n"));
    }
    body
}

async fn serve(url_path: &str, body: String) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(url_path))
        .and(header("accept", "text/event-stream"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
        .expect(1)
        .mount(&server)
        .await;
    server
}

/// Every field Alpaca sent must still be there after a round trip through the model.
fn assert_kept(sent: &Value, kept: &Value, at: &str) {
    match (sent, kept) {
        (Value::Object(sent), Value::Object(kept)) => {
            for (key, value) in sent {
                let at = format!("{at}.{key}");
                let empty = value.is_null() || value == "";
                match kept.get(key) {
                    Some(kept) => assert_kept(value, kept, &at),
                    None => assert!(empty, "{at} was dropped"),
                }
            }
        }
        (Value::Array(sent), Value::Array(kept)) => {
            assert_eq!(sent.len(), kept.len(), "{at}");
            for (i, (sent, kept)) in sent.iter().zip(kept).enumerate() {
                assert_kept(sent, kept, &format!("{at}[{i}]"));
            }
        }
        (Value::String(s), Value::Null) if s.is_empty() => {}
        // Fixture text in place of an enum value, or an empty enum on a multi-leg order.
        (Value::String(s), Value::String(k)) if s == "text" || s.is_empty() => {
            assert!(
                k == s || k.eq_ignore_ascii_case("unknown"),
                "{at}: {s:?} became {k:?}"
            )
        }
        (Value::String(s), Value::String(k)) => {
            let time = |v: &str| v.parse::<jiff::Timestamp>().ok();
            assert!(
                s == k || (time(s).is_some() && time(s) == time(k)),
                "{at}: {s:?} became {k:?}"
            );
        }
        (Value::Number(n), Value::String(k)) => assert_eq!(&n.to_string(), k, "{at}"),
        _ => assert_eq!(sent, kept, "{at}"),
    }
}

async fn assert_delivers<T: DeserializeOwned + Serialize>(
    stream: Result<EventStream<T>, AlpacaError>,
    sent: &[Value],
) -> Vec<T> {
    let events: Vec<T> = stream
        .unwrap()
        .map(|event| event.unwrap())
        .collect::<Vec<_>>()
        .await;
    assert_eq!(events.len(), sent.len());
    for (i, (sent, event)) in sent.iter().zip(&events).enumerate() {
        assert_kept(sent, &serde_json::to_value(event).unwrap(), &format!("{i}"));
    }
    events
}

fn ids() -> EventRange {
    EventRange {
        since_id: Some("01A".into()),
        until_id: Some("01B".into()),
        ..Default::default()
    }
}

const IDS: &[(&str, &str)] = &[("since_id", "01A"), ("until_id", "01B")];
const ULIDS: &[(&str, &str)] = &[("since_ulid", "01A"), ("until_ulid", "01B")];

macro_rules! stream_test {
    ($test:ident, $client:ident, $method:ident, $filter:expr, $path:literal, $fixtures:expr, $query:expr) => {
        #[tokio::test]
        async fn $test() {
            let sent: Vec<Value> = $fixtures.iter().flat_map(|f| fixture(f)).collect();
            let server = serve($path, sse(&sent)).await;
            let client = $client(&server.uri());
            assert_delivers(client.$method(Some(&$filter)).await, &sent).await;
            assert_eq!(
                requests(&server).await,
                [($path.to_string(), pairs($query))]
            );
        }
    };
}

stream_test!(
    test_account_status_events,
    broker_client,
    get_account_status_events,
    AccountStatusEventsRequest {
        id: Some("7".into()),
        range: ids()
    },
    "/v1/events/accounts/status",
    ["account_status"],
    &[("id", "7"), ULIDS[0], ULIDS[1]]
);
stream_test!(
    test_non_trading_activity_events,
    broker_client,
    get_non_trading_activity_events,
    NonTradingActivityEventsRequest {
        id: Some("7".into()),
        group_id: Some("61e69015-8549-4bfd-b9c3-01e75843f47d".parse().unwrap()),
        include_preprocessing: Some(true),
        range: ids(),
    },
    "/v1/events/nta",
    ["nta"],
    &[
        ("group_id", "61e69015-8549-4bfd-b9c3-01e75843f47d"),
        ("id", "7"),
        ("include_preprocessing", "true"),
        ULIDS[0],
        ULIDS[1]
    ]
);
stream_test!(
    test_transfer_events,
    broker_client,
    get_transfer_events,
    ids(),
    "/v1/events/transfers/status",
    ["transfers"],
    ULIDS
);
stream_test!(
    test_legacy_journal_events,
    broker_client,
    get_legacy_journal_events,
    JournalEventsRequest {
        id: None,
        range: ids()
    },
    "/v1/events/journals/status",
    ["journals_v1"],
    ULIDS
);
stream_test!(
    test_journal_events,
    broker_client,
    get_journal_events,
    JournalEventsRequest {
        id: Some("7".into()),
        range: ids()
    },
    "/v2/events/journals/status",
    ["journals"],
    &[("id", "7"), IDS[0], IDS[1]]
);
stream_test!(
    test_funding_status_events,
    broker_client,
    get_funding_status_events,
    ids(),
    "/v2/events/funding/status",
    ["funding"],
    IDS
);
stream_test!(
    test_trade_events,
    broker_client,
    get_trade_events,
    ids(),
    "/v2/events/trades",
    ["trades", "trades_schema"],
    IDS
);
stream_test!(
    test_admin_action_events,
    broker_client,
    get_admin_action_events,
    ids(),
    "/v2/events/admin-actions",
    ["admin_actions"],
    IDS
);
stream_test!(
    test_ipo_events,
    broker_client,
    get_ipo_events,
    ids(),
    "/v2/events/ipos",
    ["ipos"],
    IDS
);
stream_test!(
    test_rebalancer_events,
    broker_client,
    get_rebalancer_events,
    ids(),
    "/v2/events/rebalancer",
    ["rebalancer"],
    IDS
);
stream_test!(
    test_system_events,
    broker_client,
    get_system_events,
    ids(),
    "/v2/events/system",
    ["system"],
    IDS
);
stream_test!(
    test_broker_account_activity_events,
    broker_client,
    get_account_activity_events,
    ids(),
    "/v2beta1/events/activities",
    ["activities", "activities_schema"],
    IDS
);
stream_test!(
    test_trading_account_activity_events,
    trading_client,
    get_account_activity_events,
    ids(),
    "/v2beta1/events/activities",
    ["activities", "activities_schema"],
    IDS
);
stream_test!(
    test_corporate_action_events,
    corporate_actions_client,
    get_corporate_action_events,
    CorporateActionEventsRequest {
        types: Some(vec![
            CorporateActionEventType::CashDividend,
            CorporateActionEventType::StockDividend,
        ]),
        region: Some(CorporateActionRegion::NonUs),
        range: ids(),
    },
    "/v1beta1/events/corporate-actions",
    ["corporate_actions", "corporate_actions_schema"],
    &[
        ("region", "non_us"),
        IDS[0],
        (
            "type",
            "cash_dividend_corporateaction_event,stock_dividend_corporateaction_event"
        ),
        IDS[1],
    ]
);

#[tokio::test]
async fn test_times_are_sent_as_given() {
    let server = serve("/v2/events/trades", String::new()).await;
    let range = EventRange {
        since: Some(jiff::civil::date(2026, 10, 5).into()),
        until: Some(
            "2026-10-06T14:30:00Z"
                .parse::<jiff::Timestamp>()
                .unwrap()
                .into(),
        ),
        ..Default::default()
    };
    let stream = broker_client(&server.uri())
        .get_trade_events(Some(&range))
        .await;
    assert_delivers(stream, &[]).await;
    assert_eq!(
        requests(&server).await[0].1,
        pairs(&[("since", "2026-10-05"), ("until", "2026-10-06T14:30:00Z")])
    );
}

#[tokio::test]
async fn test_activity_details_depend_on_the_activity() {
    let sent = [fixture("activities"), fixture("activities_schema")].concat();
    let server = serve("/v2beta1/events/activities", sse(&sent)).await;
    let stream = trading_client(&server.uri())
        .get_account_activity_events(None)
        .await;
    let events = assert_delivers(stream, &sent).await;
    match &events[0].details {
        Some(ActivityEventDetails::NonTrade(details)) => {
            assert_eq!(details["system_date"], "2026-12-07")
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        &events.last().unwrap().details,
        Some(ActivityEventDetails::Trade(_))
    ));
}

/// A misspelled field would land in `other` and still survive the round trip.
#[test]
fn test_documented_context_and_payload_fields_are_typed() {
    for event in fixture("admin_actions") {
        let is_note = event["type"] == "note_admin_event";
        let event: AdminActionEvent = serde_json::from_value(event).unwrap();
        assert_eq!(event.context.unwrap().other.is_empty(), !is_note);
    }
    for event in fixture("ipos") {
        let event: IpoEvent = serde_json::from_value(event).unwrap();
        assert!(event.payload.is_none_or(|p| p.other.is_empty()));
    }
}

#[test]
fn test_kyc_reasons_are_the_map_keys() {
    // KYCResults' description.
    let results: KycResults = serde_json::from_value(json!({
        "accept": null,
        "reject": {"IDENTITY_VERIFICATION": {}, "WATCHLIST_HIT": {}},
        "summary": "fail"
    }))
    .unwrap();
    assert!(results.accept.is_none());
    let reasons: Vec<_> = results.reject.unwrap().into_keys().collect();
    assert_eq!(reasons, ["IDENTITY_VERIFICATION", "WATCHLIST_HIT"]);
}

#[test]
fn test_first_transfer_event_has_no_previous_status() {
    let mut event = fixture("transfers").remove(0);
    event["status_from"] = json!("");
    let event: TransferStatusEvent = serde_json::from_value(event).unwrap();
    assert!(event.status_from.is_none());
}

#[test]
fn test_margin_multiplier_change_from_the_reference() {
    // AdminConfigurationsEvent's description: numbers, and a null `from`, where the schema
    // says strings.
    let event: AdminConfigurationsEvent =
        serde_json::from_value(json!({"max_margin_multiplier": {"from": null, "to": 1}})).unwrap();
    let change = event.max_margin_multiplier.unwrap();
    assert_eq!((change.from, change.to.as_deref()), (None, Some("1")));
}

#[tokio::test]
async fn test_single_activity_event() {
    let account = "61e69015-8549-4bfd-b9c3-01e75843f47d".parse().unwrap();
    let url = format!("/v2beta1/accounts/{account}/events/activities/01A");
    let sent = fixture("activities").remove(0);
    // No closing blank line: the response ends right after the event.
    let server = serve(&url, format!("data: {sent}")).await;
    let event = broker_client(&server.uri())
        .get_account_activity_event(&account, "01A")
        .await
        .unwrap();
    assert_eq!(event.activity_subtype.as_deref(), Some("ACATSOUT"));

    let server = serve(&url, String::new()).await;
    let result = broker_client(&server.uri())
        .get_account_activity_event(&account, "01A")
        .await;
    assert!(matches!(result, Err(AlpacaError::Stream { .. })));
}

#[tokio::test]
async fn test_arrays_notices_and_bad_events() {
    let good = fixture("system").remove(0);
    let body = format!(
        ": heartbeat\n\ndata: [{good},{good}]\n\n\
         : you are reading too slowly, dropped 10000 messages\n\n\
         data: {{\"at\": 1}}\n\ndata: {good}\n\n: internal server error\n"
    );
    let server = serve("/v2/events/system", body).await;
    let stream = broker_client(&server.uri())
        .get_system_events(None)
        .await
        .unwrap();
    let got: Vec<String> = stream
        .map(|item: Result<SystemEvent, _>| match item {
            Ok(_) => "event".to_string(),
            Err(AlpacaError::Stream { code: 0, msg }) => msg,
            Err(AlpacaError::Json(_)) => "json".to_string(),
            Err(e) => panic!("{e}"),
        })
        .collect()
        .await;
    assert_eq!(
        got,
        [
            "event",
            "event",
            "you are reading too slowly, dropped 10000 messages",
            "json",
            "event",
            "internal server error"
        ]
    );
}

#[tokio::test]
async fn test_refused_stream_is_an_api_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/events/system"))
        .respond_with(
            ResponseTemplate::new(403).set_body_json(json!({"code": 403, "message": "forbidden"})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let result = broker_client(&server.uri()).get_system_events(None).await;
    assert!(matches!(
        result,
        Err(AlpacaError::Api {
            status_code: 403,
            ..
        })
    ));
}

/// Events must arrive while the response is still open, and a cut connection must be an error.
#[tokio::test]
async fn test_events_arrive_live_and_a_lost_connection_is_an_error() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (cut, wait) = tokio::sync::oneshot::channel::<()>();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let _ = socket.read(&mut [0; 4096]).await.unwrap();
        let message = format!("data: {}\n\n", fixture("system")[0]);
        let head = "HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ntransfer-encoding: chunked\r\n\r\n";
        // Two chunks, split inside the event.
        let (a, b) = message.split_at(40);
        socket.write_all(head.as_bytes()).await.unwrap();
        for part in [a, b] {
            let chunk = format!("{:x}\r\n{part}\r\n", part.len());
            socket.write_all(chunk.as_bytes()).await.unwrap();
            socket.flush().await.unwrap();
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let _ = wait.await; // then drop the socket without the final chunk
    });

    let mut stream = broker_client(&url).get_system_events(None).await.unwrap();
    let next = tokio::time::timeout(Duration::from_secs(5), stream.next())
        .await
        .expect("the event must not wait for the response to end");
    assert!(next.unwrap().is_ok());

    cut.send(()).unwrap();
    assert!(matches!(
        stream.next().await,
        Some(Err(AlpacaError::Http(_)))
    ));
    assert!(stream.next().await.is_none());
}

#[allow(dead_code)]
fn streams_are_send(activity: EventStream<ActivityEvent>, ca: EventStream<CorporateActionEvent>) {
    fn send<T: Send + Unpin>(_: T) {}
    send(activity);
    send(ca);
}
