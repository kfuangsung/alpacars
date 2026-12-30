use alpacars::data::live::websocket::{DataStreamConnection, SubscribeMsg};
use alpacars::data::live::DataStreamEvent;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

/// Reads the next text frame from the client and parses it as JSON.
async fn next_json<S>(ws: &mut S) -> Value
where
    S: StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    match ws.next().await.expect("client closed early").unwrap() {
        Message::Text(text) => serde_json::from_str(&text).unwrap(),
        other => panic!("expected a text frame, got {other:?}"),
    }
}

/// Drives `DataStreamConnection` against a local WebSocket server end to end: the auth and
/// subscribe frames it sends, JSON text frames, msgpack binary frames, ping/pong, and close.
/// Messages are the examples in Alpaca's "Real-time Stock Data" doc.
#[tokio::test]
async fn test_data_stream_round_trip() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();

        let auth = next_json(&mut ws).await;
        assert_eq!(
            auth,
            json!({"action": "auth", "key": "test-key", "secret": "test-secret"})
        );

        let sub = next_json(&mut ws).await;
        assert_eq!(
            sub,
            json!({"action": "subscribe", "trades": ["AAPL"], "quotes": ["AMD"]})
        );

        // Control messages are swallowed; the trade is delivered.
        let text = json!([
            {"T": "success", "msg": "authenticated"},
            {"T": "subscription", "trades": ["AAPL"], "quotes": ["AMD"]},
            {"T": "t", "i": 96921, "S": "AAPL", "x": "D", "p": 126.55, "s": 1,
             "t": "2021-02-22T15:51:44.208Z", "c": ["@", "I"], "z": "C"}
        ]);
        ws.send(Message::Text(text.to_string().into()))
            .await
            .unwrap();

        // The market data stream also sends msgpack in binary frames.
        let quote = rmp_serde::to_vec_named(&vec![json!(
            {"T": "q", "S": "AMD", "bx": "U", "bp": 87.66, "bs": 1, "ax": "Q", "ap": 87.68,
             "as": 4, "t": "2021-02-22T15:51:45.335689322Z", "c": ["R"], "z": "C"}
        )])
        .unwrap();
        ws.send(Message::Binary(quote.into())).await.unwrap();

        ws.send(Message::Ping(b"hb".to_vec().into())).await.unwrap();
        match ws.next().await.expect("no pong").unwrap() {
            Message::Pong(data) => assert_eq!(data.as_ref(), b"hb"),
            other => panic!("expected a pong, got {other:?}"),
        }

        ws.close(None).await.unwrap();
    });

    let subscribe = SubscribeMsg::subscribe(
        vec!["AAPL".to_string()],
        vec!["AMD".to_string()],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
        vec![],
    );
    let stream = DataStreamConnection::new(
        format!("ws://{addr}"),
        "test-key".to_string(),
        "test-secret".to_string(),
        subscribe,
    )
    .into_stream();

    let events: Vec<_> = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        stream.collect::<Vec<_>>(),
    )
    .await
    .expect("stream did not finish after the server closed");
    server.await.unwrap();

    assert_eq!(events.len(), 2, "{events:?}");
    match &events[0] {
        Ok(DataStreamEvent::Trade(t)) => {
            assert_eq!(t.symbol, "AAPL");
            assert_eq!(t.price, 126.55);
        }
        other => panic!("expected a trade, got {other:?}"),
    }
    match &events[1] {
        Ok(DataStreamEvent::Quote(q)) => {
            assert_eq!(q.symbol, "AMD");
            assert_eq!(q.bid_price, 87.66);
        }
        other => panic!("expected a quote, got {other:?}"),
    }
}

/// `StockDataStream` end to end, including `Trade.symbol` (0.8.0), with the example messages from Alpaca's "Real-time Stock Data"
/// doc. Until 0.11.0 the generic event type took `S` out of each message before typed
/// parsing; then every trading status failed to parse (its `symbol` is required) and cancels /
/// corrections lost their symbol.
#[tokio::test]
async fn test_stock_stream_status_cancel_correction_keep_symbol() {
    use alpacars::data::live::stock::StockDataStream;
    use std::sync::{Arc, Mutex};

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        next_json(&mut ws).await; // auth
        let sub = next_json(&mut ws).await;
        assert_eq!(
            sub,
            json!({"action": "subscribe", "trades": ["AAPL"], "statuses": ["AAPL"]})
        );
        let text = json!([
            {"T": "t", "i": 96921, "S": "AAPL", "x": "D", "p": 126.55, "s": 1,
             "t": "2021-02-22T15:51:44.208Z", "c": ["@", "I"], "z": "C"},
            {"T": "s", "S": "AAPL", "sc": "H", "sm": "Trading Halt", "rc": "T12",
             "rm": "Trading Halted; For information requested by NASDAQ",
             "t": "2021-02-22T19:15:00Z", "z": "C"},
            {"T": "x", "S": "GOOGL", "i": 465, "x": "D", "p": 105.31, "s": 300, "a": "C",
             "z": "C", "t": "2023-04-06T13:15:42.83540958Z"},
            {"T": "c", "S": "EEM", "x": "M", "oi": 52983525033527u64, "op": 39.1582,
             "os": 440000, "oc": [" ", "7"], "ci": 52983525034326u64, "cp": 39.1809,
             "cs": 440000, "cc": [" ", "7"], "z": "B", "t": "2023-04-06T14:25:06.542305024Z"}
        ]);
        ws.send(Message::Text(text.to_string().into()))
            .await
            .unwrap();
        ws.close(None).await.unwrap();
    });

    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let mut stream =
        StockDataStream::new_with_url("test-key", "test-secret", &format!("ws://{addr}"));
    let s = seen.clone();
    stream.subscribe_trading_statuses(["AAPL"], move |status| {
        s.lock()
            .unwrap()
            .push(format!("status {} {:?}", status.symbol, status.status_code));
    });
    let s = seen.clone();
    stream.subscribe_trades(["AAPL"], move |trade| {
        s.lock().unwrap().push(format!("trade {}", trade.symbol));
    });
    let s = seen.clone();
    stream.register_trade_cancels(move |cancel| {
        s.lock()
            .unwrap()
            .push(format!("cancel {:?}", cancel.symbol));
    });
    let s = seen.clone();
    stream.register_trade_corrections(move |correction| {
        s.lock()
            .unwrap()
            .push(format!("correction {:?}", correction.symbol));
    });

    tokio::time::timeout(std::time::Duration::from_secs(10), stream.run())
        .await
        .expect("stream did not finish after the server closed")
        .unwrap();
    server.await.unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        vec![
            "trade AAPL".to_string(),
            "status AAPL Some(\"H\")".to_string(),
            "cancel Some(\"GOOGL\")".to_string(),
            "correction Some(\"EEM\")".to_string(),
        ]
    );
}

/// Reads the next binary frame from the client and decodes it as msgpack.
async fn next_msgpack<S>(ws: &mut S) -> Value
where
    S: StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    match ws.next().await.expect("client closed early").unwrap() {
        Message::Binary(bytes) => rmp_serde::from_slice(&bytes).unwrap(),
        other => panic!("expected a binary (msgpack) frame, got {other:?}"),
    }
}

/// A msgpack value for hand-encoding server frames. `serde_json::Value` cannot express the
/// msgpack Timestamp extension (type -1), which the option stream uses for `t`.
enum Mp {
    Str(&'static str),
    F64(f64),
    U64(u64),
    /// Timestamp 64 format: 30-bit nanoseconds and 34-bit seconds in one u64.
    Ts64(jiff::Timestamp),
    /// Timestamp 96 format: u32 nanoseconds, then i64 seconds.
    Ts96(jiff::Timestamp),
}

fn mp_str(out: &mut Vec<u8>, s: &str) {
    assert!(s.len() < 32);
    out.push(0xa0 | s.len() as u8);
    out.extend_from_slice(s.as_bytes());
}

/// Encodes `[ {k: v, …}, … ]` as msgpack.
fn mp_frame(messages: &[&[(&str, Mp)]]) -> Vec<u8> {
    let mut out = vec![0x90 | messages.len() as u8];
    for fields in messages {
        out.push(0x80 | fields.len() as u8);
        for (k, v) in fields.iter() {
            mp_str(&mut out, k);
            match v {
                Mp::Str(s) => mp_str(&mut out, s),
                Mp::F64(f) => {
                    out.push(0xcb);
                    out.extend_from_slice(&f.to_be_bytes());
                }
                Mp::U64(n) => {
                    out.push(0xcf);
                    out.extend_from_slice(&n.to_be_bytes());
                }
                Mp::Ts64(ts) => {
                    let nanos = ts.subsec_nanosecond() as u64;
                    let secs = ts.as_second() as u64;
                    out.extend_from_slice(&[0xd7, 0xff]);
                    out.extend_from_slice(&((nanos << 34) | secs).to_be_bytes());
                }
                Mp::Ts96(ts) => {
                    out.extend_from_slice(&[0xc7, 12, 0xff]);
                    out.extend_from_slice(&(ts.subsec_nanosecond() as u32).to_be_bytes());
                    out.extend_from_slice(&ts.as_second().to_be_bytes());
                }
            }
        }
    }
    out
}

/// `updatedBars` and `dailyBars` are camelCase on the wire, per the subscribe example in
/// Alpaca's "Real-time Stock Data" doc; snake_case gets `400 invalid syntax`.
#[tokio::test]
async fn test_stock_stream_bar_channels_are_camel_case() {
    use alpacars::data::live::stock::StockDataStream;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        next_json(&mut ws).await; // auth
        let sub = next_json(&mut ws).await;
        assert_eq!(
            sub,
            json!({"action": "subscribe", "bars": ["*"], "updatedBars": ["SPY"], "dailyBars": ["VOO"]})
        );
        ws.close(None).await.unwrap();
    });

    let mut stream =
        StockDataStream::new_with_url("test-key", "test-secret", &format!("ws://{addr}"));
    stream.subscribe_bars(["*"], |_| {});
    stream.subscribe_updated_bars(["SPY"], |_| {});
    stream.subscribe_daily_bars(["VOO"], |_| {});
    tokio::time::timeout(std::time::Duration::from_secs(10), stream.run())
        .await
        .expect("stream did not finish after the server closed")
        .unwrap();
    server.await.unwrap();
}

/// The option stream is msgpack only ("Real-time Option Data" doc): the handshake must ask for
/// it with `Content-Type: application/msgpack`, auth and subscribe go out as msgpack binary
/// frames, and the server's `t` arrives as a msgpack Timestamp extension. Trade and quote are
/// the doc's examples.
#[tokio::test]
#[allow(clippy::result_large_err)] // the handshake callback's signature is tungstenite's
async fn test_option_stream_speaks_msgpack() {
    use alpacars::data::live::option::OptionDataStream;
    use std::sync::{Arc, Mutex};
    use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let content_type: Arc<Mutex<Option<String>>> = Arc::default();
        let seen = content_type.clone();
        let mut ws =
            tokio_tungstenite::accept_hdr_async(tcp, move |req: &Request, resp: Response| {
                *seen.lock().unwrap() = req
                    .headers()
                    .get("content-type")
                    .map(|v| v.to_str().unwrap().to_string());
                Ok(resp)
            })
            .await
            .unwrap();
        assert_eq!(
            content_type.lock().unwrap().as_deref(),
            Some("application/msgpack")
        );

        assert_eq!(
            next_msgpack(&mut ws).await,
            json!({"action": "auth", "key": "test-key", "secret": "test-secret"})
        );
        assert_eq!(
            next_msgpack(&mut ws).await,
            json!({"action": "subscribe", "trades": ["AAPL240315C00172500"], "quotes": ["SPXW240327P04925000"]})
        );

        let trade_t: jiff::Timestamp = "2024-03-11T13:35:35.13312256Z".parse().unwrap();
        let quote_t: jiff::Timestamp = "2024-03-12T11:59:38.897261568Z".parse().unwrap();
        let frame = mp_frame(&[
            &[("T", Mp::Str("success")), ("msg", Mp::Str("authenticated"))],
            &[
                ("T", Mp::Str("t")),
                ("S", Mp::Str("AAPL240315C00172500")),
                ("t", Mp::Ts96(trade_t)),
                ("p", Mp::F64(2.84)),
                ("s", Mp::U64(1)),
                ("x", Mp::Str("N")),
                ("c", Mp::Str("S")),
            ],
            &[
                ("T", Mp::Str("q")),
                ("S", Mp::Str("SPXW240327P04925000")),
                ("t", Mp::Ts64(quote_t)),
                ("bx", Mp::Str("C")),
                ("bp", Mp::F64(9.46)),
                ("bs", Mp::U64(53)),
                ("ax", Mp::Str("C")),
                ("ap", Mp::F64(9.66)),
                ("as", Mp::U64(38)),
                ("c", Mp::Str("A")),
            ],
        ]);
        ws.send(Message::Binary(frame.into())).await.unwrap();
        ws.close(None).await.unwrap();
    });

    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let mut stream =
        OptionDataStream::new_with_url("test-key", "test-secret", &format!("ws://{addr}"));
    let s = seen.clone();
    stream.subscribe_trades(["AAPL240315C00172500"], move |t| {
        s.lock()
            .unwrap()
            .push(format!("trade {} {} {}", t.symbol, t.timestamp, t.price));
    });
    let s = seen.clone();
    stream.subscribe_quotes(["SPXW240327P04925000"], move |q| {
        s.lock().unwrap().push(format!(
            "quote {} {} {}",
            q.symbol, q.timestamp, q.bid_price
        ));
    });
    tokio::time::timeout(std::time::Duration::from_secs(10), stream.run())
        .await
        .expect("stream did not finish after the server closed")
        .unwrap();
    server.await.unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        vec![
            "trade AAPL240315C00172500 2024-03-11T13:35:35.13312256Z 2.84".to_string(),
            "quote SPXW240327P04925000 2024-03-12T11:59:38.897261568Z 9.46".to_string(),
        ]
    );
}

/// An error frame before the subscription is confirmed (here the "connection limit exceeded"
/// example from Alpaca's "Real-time Market Data" doc) ends `run()` with that error instead of
/// being logged while the stream sits silent.
#[tokio::test]
async fn test_data_stream_startup_error_is_returned() {
    use alpacars::data::live::stock::StockDataStream;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let (tcp, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
        next_json(&mut ws).await; // auth
        next_json(&mut ws).await; // subscribe
        let err = json!([{"T": "error", "code": 406, "msg": "connection limit exceeded"}]);
        ws.send(Message::Text(err.to_string().into()))
            .await
            .unwrap();
        // Keep the socket open: the client must give up on its own.
        let _ = ws.next().await;
    });

    let mut stream =
        StockDataStream::new_with_url("test-key", "test-secret", &format!("ws://{addr}"));
    stream.subscribe_trades(["AAPL"], |_| {});
    let result = tokio::time::timeout(std::time::Duration::from_secs(5), stream.run())
        .await
        .expect("run() kept going after a startup error");
    let err = result.expect_err("a startup error must be returned");
    assert!(
        err.to_string().contains("406") && err.to_string().contains("connection limit exceeded"),
        "unexpected error: {err}"
    );
    server.abort();
}

/// The trade example from Alpaca's "Real-time Stock Data" doc, with the price swapped so
/// tests can tell messages apart.
fn doc_trade(price: f64) -> Value {
    json!({"T": "t", "i": 96921, "S": "AAPL", "x": "D", "p": price, "s": 1,
           "t": "2021-02-22T15:51:44.208Z", "c": ["@", "I"], "z": "C"})
}

/// Accepts one connection, reads auth + subscribe, and confirms the subscription.
async fn accept_subscribed(
    listener: &TcpListener,
) -> tokio_tungstenite::WebSocketStream<tokio::net::TcpStream> {
    let (tcp, _) = listener.accept().await.unwrap();
    let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
    assert_eq!(next_json(&mut ws).await["action"], "auth");
    assert_eq!(next_json(&mut ws).await["action"], "subscribe");
    let reply = json!([{"T": "success", "msg": "authenticated"},
                       {"T": "subscription", "trades": ["AAPL"]}]);
    ws.send(Message::Text(reply.to_string().into()))
        .await
        .unwrap();
    ws
}

async fn send_json<S>(ws: &mut S, value: Value)
where
    S: SinkExt<Message> + Unpin,
    S::Error: std::fmt::Debug,
{
    ws.send(Message::Text(value.to_string().into()))
        .await
        .unwrap();
}

fn stock_stream(addr: std::net::SocketAddr) -> alpacars::data::live::StockDataStream {
    alpacars::data::live::StockDataStream::new_with_url(
        "test-key",
        "test-secret",
        &format!("ws://{addr}"),
    )
}

fn fast_reconnect() -> alpacars::data::live::ReconnectPolicy {
    alpacars::data::live::ReconnectPolicy {
        max_attempts: Some(3),
        initial_backoff: std::time::Duration::from_millis(10),
        max_backoff: std::time::Duration::from_millis(50),
    }
}

const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// An error after the subscription goes to `on_error`, and the stream keeps delivering.
#[tokio::test]
async fn test_error_after_subscribe_goes_to_on_error() {
    use std::sync::{Arc, Mutex};

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let mut ws = accept_subscribed(&listener).await;
        send_json(
            &mut ws,
            json!([{"T": "error", "code": 500, "msg": "internal error"}]),
        )
        .await;
        send_json(&mut ws, json!([doc_trade(126.55)])).await;
        ws.close(None).await.unwrap();
    });

    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let mut stream = stock_stream(addr);
    let s = seen.clone();
    stream.subscribe_trades(["AAPL"], move |t| {
        s.lock().unwrap().push(format!("trade {}", t.price));
    });
    let s = seen.clone();
    stream.on_error(move |e| s.lock().unwrap().push(format!("error {e}")));
    tokio::time::timeout(TIMEOUT, stream.run())
        .await
        .unwrap()
        .unwrap();
    server.await.unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        vec!["error stream error 500: internal error", "trade 126.55"]
    );
}

/// With a reconnect policy, a dropped socket is reported, reconnected, re-authenticated and
/// resubscribed, and data flows again.
#[tokio::test]
async fn test_reconnect_after_dropped_socket() {
    use alpacars::data::live::{ConnectionEvent, DataStreamEvent};
    use futures_util::StreamExt;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let mut ws = accept_subscribed(&listener).await;
        send_json(&mut ws, json!([doc_trade(1.0)])).await;
        drop(ws); // no closing handshake: the client sees a reset
        let mut ws = accept_subscribed(&listener).await; // asserts auth + subscribe again
        send_json(&mut ws, json!([doc_trade(2.0)])).await;
        let _ = ws.next().await; // until the client goes away
    });

    let mut stream = stock_stream(addr);
    stream.subscribe_trades(["AAPL"], |_| {});
    let mut events = stream.with_reconnect(fast_reconnect()).into_stream();
    let mut seen = Vec::new();
    for _ in 0..4 {
        let event = tokio::time::timeout(TIMEOUT, events.next())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        seen.push(event);
    }
    assert!(
        matches!(&seen[0], DataStreamEvent::Trade(t) if t.price == 1.0),
        "{seen:?}"
    );
    assert!(
        matches!(
            &seen[1],
            DataStreamEvent::Connection(ConnectionEvent::Disconnected { .. })
        ),
        "{seen:?}"
    );
    assert!(
        matches!(
            &seen[2],
            DataStreamEvent::Connection(ConnectionEvent::Reconnected { attempts: 1 })
        ),
        "{seen:?}"
    );
    assert!(
        matches!(&seen[3], DataStreamEvent::Trade(t) if t.price == 2.0),
        "{seen:?}"
    );
    drop(events);
    tokio::time::timeout(TIMEOUT, server)
        .await
        .unwrap()
        .unwrap();
}

/// Without a reconnect policy, a dropped socket ends `run()` with the error.
#[tokio::test]
async fn test_dropped_socket_without_reconnect_is_an_error() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let ws = accept_subscribed(&listener).await;
        drop(ws);
    });

    let mut stream = stock_stream(addr);
    stream.subscribe_trades(["AAPL"], |_| {});
    let result = tokio::time::timeout(TIMEOUT, stream.run()).await.unwrap();
    assert!(
        matches!(result, Err(alpacars::AlpacaError::WebSocket(_))),
        "{result:?}"
    );
    server.await.unwrap();
}

/// Dropping the event stream closes the connection, even when no message is arriving.
#[tokio::test]
async fn test_dropping_event_stream_closes_socket() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (subscribed_tx, subscribed_rx) = tokio::sync::oneshot::channel();
    let server = tokio::spawn(async move {
        let mut ws = accept_subscribed(&listener).await;
        subscribed_tx.send(()).unwrap();
        match ws.next().await {
            Some(Ok(Message::Close(_))) | None => {}
            other => panic!("expected the client to close, got {other:?}"),
        }
    });

    let mut stream = stock_stream(addr);
    stream.subscribe_trades(["AAPL"], |_| {});
    let events = stream.into_stream();
    subscribed_rx.await.unwrap();
    drop(events);
    tokio::time::timeout(TIMEOUT, server)
        .await
        .unwrap()
        .unwrap();
}

/// A handler that blocks does not stop the connection answering pings: the socket is read on
/// its own task. (A multi-thread runtime, as on a current-thread one a blocking handler blocks
/// everything.)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_slow_handler_does_not_stall_ping() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let mut ws = accept_subscribed(&listener).await;
        send_json(&mut ws, json!([doc_trade(126.55)])).await;
        tokio::time::sleep(std::time::Duration::from_millis(200)).await; // handler is busy now
        ws.send(Message::Ping(b"hb".to_vec().into())).await.unwrap();
        let sent = std::time::Instant::now();
        match ws.next().await.expect("no pong").unwrap() {
            Message::Pong(data) => assert_eq!(data.as_ref(), b"hb"),
            other => panic!("expected a pong, got {other:?}"),
        }
        assert!(
            sent.elapsed() < std::time::Duration::from_secs(1),
            "pong waited for the handler: {:?}",
            sent.elapsed()
        );
        ws.close(None).await.unwrap();
    });

    let mut stream = stock_stream(addr);
    stream.subscribe_trades(["AAPL"], |_| {
        std::thread::sleep(std::time::Duration::from_secs(2));
    });
    tokio::time::timeout(TIMEOUT, stream.run())
        .await
        .unwrap()
        .unwrap();
    server.await.unwrap();
}

/// `stop()` from another task ends `run()` with `Ok(())` and closes the socket; a stopped
/// stream's next `run()` returns at once.
#[tokio::test]
async fn test_stop_ends_data_stream_run() {
    use std::sync::Arc;

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (subscribed_tx, subscribed_rx) = tokio::sync::oneshot::channel();
    let server = tokio::spawn(async move {
        let mut ws = accept_subscribed(&listener).await;
        subscribed_tx.send(()).unwrap();
        match ws.next().await {
            Some(Ok(Message::Close(_))) | None => {}
            other => panic!("expected the client to close, got {other:?}"),
        }
    });

    let mut stream = stock_stream(addr);
    stream.subscribe_trades(["AAPL"], |_| {});
    let stream = Arc::new(stream);
    let running = tokio::spawn({
        let stream = stream.clone();
        async move { stream.run().await }
    });
    subscribed_rx.await.unwrap();
    stream.stop();
    tokio::time::timeout(TIMEOUT, running)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    tokio::time::timeout(TIMEOUT, server)
        .await
        .unwrap()
        .unwrap();

    // Nothing listens any more; a stopped stream must not try to connect.
    tokio::time::timeout(TIMEOUT, stream.run())
        .await
        .unwrap()
        .unwrap();
}

/// One message that fails to decode costs only itself, not the rest of its frame.
#[tokio::test]
async fn test_bad_message_does_not_drop_its_frame() {
    use std::sync::{Arc, Mutex};

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let mut ws = accept_subscribed(&listener).await;
        send_json(
            &mut ws,
            json!([{"T": "t", "S": "AAPL", "p": "not a number"}, doc_trade(126.55)]),
        )
        .await;
        ws.close(None).await.unwrap();
    });

    let prices: Arc<Mutex<Vec<f64>>> = Arc::default();
    let mut stream = stock_stream(addr);
    let p = prices.clone();
    stream.subscribe_trades(["AAPL"], move |t| p.lock().unwrap().push(t.price));
    tokio::time::timeout(TIMEOUT, stream.run())
        .await
        .unwrap()
        .unwrap();
    server.await.unwrap();
    assert_eq!(*prices.lock().unwrap(), vec![126.55]);
}

/// Every stream's `run()` future is `Send`, so it can be `tokio::spawn`ed, and the event stream
/// can move between tasks. (`TradingStream::run` once held a non-`Send` watch guard.)
#[test]
fn test_stream_futures_are_send() {
    use alpacars::data::live::{
        CryptoDataStream, DataEventStream, NewsDataStream, OptionDataStream, StockDataStream,
    };
    use alpacars::trading::stream::TradingStream;
    fn assert_send<T: Send>(_: &T) {}
    fn assert_send_static<T: Send + 'static>() {}

    let url = "ws://127.0.0.1:1";
    let stock = StockDataStream::new_with_url("k", "s", url);
    assert_send(&stock.run());
    let crypto = CryptoDataStream::new_with_url("k", "s", url);
    assert_send(&crypto.run());
    let option = OptionDataStream::new_with_url("k", "s", url);
    assert_send(&option.run());
    let news = NewsDataStream::new_with_url("k", "s", url);
    assert_send(&news.run());
    let trading = TradingStream::new_with_url("k", "s", url);
    assert_send(&trading.run());
    assert_send_static::<DataEventStream>();
    assert_send_static::<StockDataStream>();
}

#[tokio::test]
async fn timed_batch_and_queue_pressure() {
    use alpacars::common::monitor::StreamNotice;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut stream = stock_stream(listener.local_addr().unwrap());
    stream.subscribe_trades(["AAPL"], |_| {});
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let mut events = stream
        .with_event_capacity(1.try_into().unwrap())
        .with_monitor(move |notice| {
            if let StreamNotice::Backpressure { capacity: 1 } = notice {
                tx.try_send(()).unwrap();
            }
        })
        .into_stream();
    let mut ws = accept_subscribed(&listener).await;
    send_json(&mut ws, json!([doc_trade(1.0), doc_trade(2.0)])).await;
    tokio::time::timeout(TIMEOUT, rx.recv())
        .await
        .unwrap()
        .unwrap();
    let mut stamps = Vec::new();
    for expected in [1.0, 2.0] {
        let (event, time) = tokio::time::timeout(TIMEOUT, events.next_timed())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(matches!(event,DataStreamEvent::Trade(t) if t.price==expected));
        stamps.push(time.unwrap().monotonic);
    }
    assert_eq!(stamps[0], stamps[1]);
}

#[tokio::test]
async fn startup_retry_rejects_partial_subscription() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut stream = stock_stream(listener.local_addr().unwrap());
    stream.subscribe_trades(["AAPL", "AMD"], |_| {});
    let mut events = stream.with_reconnect(fast_reconnect()).into_stream();
    drop(listener.accept().await.unwrap());
    let _ws = tokio::time::timeout(TIMEOUT, accept_subscribed(&listener))
        .await
        .unwrap();
    let err = tokio::time::timeout(TIMEOUT, events.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap_err();
    assert!(err.to_string().contains("incomplete subscription"));
}

#[tokio::test]
async fn news_revisions_share_raw_receipt() {
    use alpacars::{common::monitor::StreamNotice, data::live::NewsDataStream};
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let (tx, mut rx) = tokio::sync::mpsc::channel(2);
    let mut stream =
        NewsDataStream::new_with_url("key", "secret", &url).with_monitor(move |notice| {
            if let StreamNotice::Frame {
                received,
                bytes,
                binary: false,
            } = notice
            {
                tx.try_send((received, bytes.to_vec())).unwrap();
            }
        });
    stream.subscribe_news(["*"], |_| {});
    let mut events = stream.into_stream();
    let (tcp, _) = listener.accept().await.unwrap();
    let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
    assert_eq!(next_json(&mut ws).await["action"], "auth");
    assert_eq!(next_json(&mut ws).await["news"], json!(["*"]));
    let batch = json!([{"T":"subscription","news":["*"]},{"T":"n","id":42,"headline":"first"},{"T":"n","id":42,"headline":"corrected"}]);
    send_json(&mut ws, batch.clone()).await;
    let (receipt, raw) = tokio::time::timeout(TIMEOUT, rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(raw, batch.to_string().as_bytes());
    for headline in ["first", "corrected"] {
        let (item, time) = tokio::time::timeout(TIMEOUT, events.next_timed())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(time.unwrap().wall, receipt.wall);
        assert!(matches!(item,DataStreamEvent::News(n) if n.id==42 && n.headline==headline));
    }
}

#[test]
fn data_stream_connection_preserves_unwind_traits() {
    fn assert_unwind_safe<T: std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    assert_unwind_safe::<DataStreamConnection>();
}
