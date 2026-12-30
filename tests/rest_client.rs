//! `RestClient` behavior shared by every endpoint. The JSON verbs and `get_bytes` all go
//! through one send-and-retry path; these tests pin its retry and error handling.

mod common;

use alpacars::error::AlpacaError;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CLOCK_JSON: &str = r#"{
  "timestamp": "2026-10-20T10:00:00Z",
  "is_open": true,
  "next_open": "2026-10-21T13:30:00Z",
  "next_close": "2026-10-20T20:00:00Z"
}"#;

/// A 429 is retried (after DEFAULT_RETRY_WAIT_SECS) and the retried request succeeds.
#[tokio::test]
async fn test_429_is_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/clock"))
        .respond_with(ResponseTemplate::new(429))
        .up_to_n_times(1)
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v2/clock"))
        .respond_with(ResponseTemplate::new(200).set_body_string(CLOCK_JSON))
        .expect(1)
        .mount(&server)
        .await;

    let client = common::trading_client(&server.uri());
    let clock = client.get_clock().await.unwrap();
    assert!(clock.is_open);
}

/// A non-retryable error is returned at once as `AlpacaError::Api`, with Alpaca's code/message.
#[tokio::test]
async fn test_non_retryable_error_is_not_retried() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/clock"))
        .respond_with(
            ResponseTemplate::new(403)
                .set_body_string(r#"{"code": 40310000, "message": "forbidden"}"#),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = common::trading_client(&server.uri());
    match client.get_clock().await {
        Err(AlpacaError::Api {
            status_code,
            code,
            message,
        }) => {
            assert_eq!(status_code, 403);
            assert_eq!(code, 40310000);
            assert_eq!(message, "forbidden");
        }
        other => panic!("expected an API error, got {other:?}"),
    }
}

#[tokio::test]
async fn writes_are_never_replayed() {
    use alpacars::trading::{enums::OrderSide, requests::OrderRequest};
    let mut order = OrderRequest::market("AAPL", OrderSide::Buy, "1");
    let server = MockServer::start().await;
    assert!(matches!(
        common::trading_client(&server.uri())
            .submit_order_once(&order)
            .await,
        Err(AlpacaError::InvalidOrder(_))
    ));
    assert!(server.received_requests().await.unwrap().is_empty());
    order.client_order_id = Some("persisted-01".into());
    for status in [307, 429, 504, 200] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v2/orders"))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("Location", "/redirected")
                    .set_body_string("{}"),
            )
            .expect(1)
            .mount(&server)
            .await;
        let err = common::trading_client(&server.uri())
            .submit_order_once(&order)
            .await
            .unwrap_err();
        if status != 429 {
            assert!(
                matches!(err,AlpacaError::SubmissionUnknown{ref client_order_id,..} if client_order_id=="persisted-01"),
                "{err:?}"
            );
        }
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0].body_json::<serde_json::Value>().unwrap()["client_order_id"],
            "persisted-01"
        );
    }
}

#[test]
fn exact_order_values() {
    use alpacars::trading::requests::fixed_order_value;
    assert_eq!(fixed_order_value(5, 4, 1).unwrap(), "0.0005");
    assert_eq!(
        fixed_order_value(9007199254740995, 2, 5).unwrap(),
        "90071992547409.95"
    );
    for (n, s, t) in [(0, 2, 1), (3, 2, 5), (1, 20, 1), (2, 2, 0)] {
        assert!(fixed_order_value(n, s, t).is_err());
    }
}

#[tokio::test]
async fn no_retry_on_cancel_replace_or_put() {
    use alpacars::common::client::RestClient;
    let server = MockServer::start().await;
    for verb in ["PATCH", "DELETE", "PUT"] {
        Mock::given(method(verb))
            .respond_with(ResponseTemplate::new(504))
            .expect(1)
            .mount(&server)
            .await;
    }
    let rest = RestClient::new(
        Some("key".into()),
        Some("secret".into()),
        None,
        server.uri(),
        "v2".into(),
        false,
    )
    .unwrap();
    for outcome in [
        rest.patch::<(), ()>("/orders/id", None).await,
        rest.delete_void::<()>("/orders/id", None).await,
        rest.put::<(), ()>("/orders/id", None).await,
    ] {
        assert!(matches!(
            outcome,
            Err(AlpacaError::Api {
                status_code: 504,
                ..
            })
        ));
    }
}

#[tokio::test]
async fn api_key_get_does_not_follow_redirects() {
    let origin = MockServer::start().await;
    let other = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v2/clock"))
        .respond_with(ResponseTemplate::new(302).insert_header("Location", other.uri()))
        .expect(1)
        .mount(&origin)
        .await;
    let result = common::trading_client(&origin.uri()).get_clock().await;
    assert!(matches!(
        result,
        Err(AlpacaError::Api {
            status_code: 302,
            ..
        })
    ));
    assert!(other.received_requests().await.unwrap().is_empty());
}
