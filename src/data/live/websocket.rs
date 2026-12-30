//! The market data stream connection shared by the stock, crypto, option and news streams.
//!
//! [`DataStreamConnection`] owns the socket. It runs in its own task, so a slow handler or
//! consumer can absorb bursts until the buffer fills, and it hands typed [`DataStreamEvent`]s to the consumer
//! over a bounded channel. The per-asset-class streams (`StockDataStream`, …) build one,
//! then either dispatch its events to registered handlers (`run`) or hand it out as a
//! [`futures_util::Stream`] (`into_stream`).
//!
//! Wire format, per Alpaca's "Real-time Market Data" docs: `auth` and `subscribe` are single
//! JSON objects (not arrays), channel keys are camelCase (`updatedBars`, `dailyBars`), and the
//! server sends arrays of messages tagged by `T`. The option stream only speaks msgpack: the
//! handshake carries `Content-Type: application/msgpack` and every frame is msgpack.

use crate::common::monitor::{Monitor, Receipt, StreamNotice};
use crate::data::models::{
    Bar, News, Orderbook, Quote, Trade, TradeCancel, TradeCorrection, TradingStatus,
};
use crate::error::AlpacaError;
use futures_util::{SinkExt, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};
use tracing::{debug, error, warn};

/// How many events the connection buffers for a consumer that has not caught up. When it is
/// full the connection stops reading until there is room; a consumer that stays behind long
/// enough gets disconnected by Alpaca (`407 slow client`).
pub const EVENT_BUFFER: usize = 4096;

/// Error codes that no retry can fix: bad credentials, and subscriptions the account or feed
/// does not allow. A reconnect that meets one of these gives up.
const PERMANENT_ERRORS: [u16; 5] = [402, 409, 410, 412, 413];

/// A typed event from a market data stream.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum DataStreamEvent {
    /// `T: "t"`.
    Trade(Trade),
    /// `T: "q"`.
    Quote(Quote),
    /// `T: "b"`, minute bars.
    Bar(Bar),
    /// `T: "u"`, a minute bar corrected after late trades.
    UpdatedBar(Bar),
    /// `T: "d"`, daily bars.
    DailyBar(Bar),
    /// `T: "s"`, stocks only.
    TradingStatus(TradingStatus),
    /// `T: "x"`, stocks only; sent automatically with trades.
    TradeCancel(TradeCancel),
    /// `T: "c"`, stocks only; sent automatically with trades.
    TradeCorrection(TradeCorrection),
    /// `T: "o"`, crypto only.
    Orderbook(Orderbook),
    /// `T: "n"`, the news stream.
    News(News),
    /// The connection was lost, or came back.
    Connection(ConnectionEvent),
}

/// A change in the connection's state, reported only when a [`ReconnectPolicy`] is set.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConnectionEvent {
    /// The socket was lost; the connection is about to reconnect. Events in the gap are
    /// missed, so use this to backfill from the historical API.
    Disconnected { reason: String },
    /// The connection is authenticated and resubscribed after `attempts` tries.
    Reconnected { attempts: u32 },
}

/// The payload encoding the connection sends and asks the server for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Encoding {
    /// JSON text frames. The stock, crypto and news streams' default.
    #[default]
    Json,
    /// Msgpack binary frames, requested with `Content-Type: application/msgpack`. The only
    /// encoding the option stream accepts.
    Msgpack,
}

/// Reconnects with exponential backoff after the socket is lost: the wait starts at
/// `initial_backoff` and doubles each failed attempt, up to `max_backoff`. After a reconnect
/// the connection authenticates and resubscribes on its own.
///
/// Transient startup failures also retry. A malformed configuration
/// or a server error that no retry can fix (`402 auth failed`, `409 insufficient
/// subscription`, …), ends the stream with the error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconnectPolicy {
    /// Give up after this many consecutive failed attempts; `None` retries forever.
    pub max_attempts: Option<u32>,
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
}

impl Default for ReconnectPolicy {
    /// Unlimited attempts, waiting 1s, 2s, 4s, … up to 60s.
    fn default() -> Self {
        Self {
            max_attempts: None,
            initial_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(60),
        }
    }
}

impl ReconnectPolicy {
    pub(crate) fn backoff(&self, attempt: u32) -> Duration {
        let factor = 2u32.saturating_pow(attempt.saturating_sub(1));
        self.initial_backoff
            .saturating_mul(factor)
            .min(self.max_backoff)
    }
}

#[derive(Debug, Serialize)]
struct AuthMsg<'a> {
    action: &'a str,
    key: &'a str,
    secret: &'a str,
}

/// The `subscribe` message. Field names are camelCase on the wire (`updatedBars`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscribeMsg {
    pub action: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub trades: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub quotes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub updated_bars: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub daily_bars: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub orderbooks: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub news: Vec<String>,
}

impl SubscribeMsg {
    // One Vec<String> param per subscription channel, mirroring `SubscribeMsg`'s fields 1:1.
    #[allow(clippy::too_many_arguments)]
    pub fn subscribe(
        trades: Vec<String>,
        quotes: Vec<String>,
        bars: Vec<String>,
        updated_bars: Vec<String>,
        daily_bars: Vec<String>,
        statuses: Vec<String>,
        orderbooks: Vec<String>,
        news: Vec<String>,
    ) -> Self {
        Self {
            action: "subscribe".to_string(),
            trades,
            quotes,
            bars,
            updated_bars,
            daily_bars,
            statuses,
            orderbooks,
            news,
        }
    }
}

/// One message from the server, decoded in a single pass by its `T` tag.
#[derive(Debug, Deserialize)]
#[serde(tag = "T")]
enum WireMessage {
    #[serde(rename = "t")]
    Trade(Trade),
    #[serde(rename = "q")]
    Quote(Quote),
    #[serde(rename = "b")]
    Bar(Bar),
    #[serde(rename = "u")]
    UpdatedBar(Bar),
    #[serde(rename = "d")]
    DailyBar(Bar),
    #[serde(rename = "s")]
    TradingStatus(TradingStatus),
    #[serde(rename = "x")]
    TradeCancel(TradeCancel),
    #[serde(rename = "c")]
    TradeCorrection(TradeCorrection),
    #[serde(rename = "o")]
    Orderbook(Orderbook),
    #[serde(rename = "n")]
    News(News),
    #[serde(rename = "success")]
    Success {
        #[serde(default)]
        msg: String,
    },
    #[serde(rename = "subscription")]
    Subscription {
        #[serde(flatten)]
        channels: std::collections::HashMap<String, serde_json::Value>,
    },
    #[serde(rename = "error")]
    Error {
        code: u16,
        #[serde(default)]
        msg: String,
    },
    #[serde(other)]
    Unknown,
}

/// A message that failed to decode is kept as a generic value and logged, so one bad message
/// does not cost the rest of its frame.
// The large variant is the common one; boxing it would cost an allocation per message.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Lenient {
    Msg(WireMessage),
    Bad(serde_json::Value),
}

fn decode_frame(msg: &Message) -> Option<Vec<Lenient>> {
    match msg {
        Message::Text(text) => match serde_json::from_str(text) {
            Ok(msgs) => Some(msgs),
            Err(e) => {
                warn!(error = %e, "failed to parse text frame");
                None
            }
        },
        Message::Binary(bytes) => match rmp_serde::from_slice(bytes) {
            Ok(msgs) => Some(msgs),
            Err(msgpack_err) => match serde_json::from_slice(bytes) {
                Ok(msgs) => Some(msgs),
                Err(json_err) => {
                    warn!(
                        msgpack_error = %msgpack_err,
                        json_error = %json_err,
                        "failed to parse binary frame as msgpack or JSON"
                    );
                    None
                }
            },
        },
        _ => None,
    }
}

/// What the connection task hands its consumer. Kept apart from the public item type so the
/// handler API can tell an error the stream survives from the one that ends it.
// The large variant is the common one; boxing it would cost an allocation per event.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub(crate) enum Item {
    Event(DataStreamEvent),
    Received(DataStreamEvent, Receipt),
    /// An error message after the subscription; the stream goes on.
    Error(AlpacaError),
    /// The error that ended the stream; nothing follows it.
    Fatal(AlpacaError),
}

/// A market data stream as a [`futures_util::Stream`] of events.
///
/// Errors Alpaca reports after the subscription arrive as `Err` items and the stream goes on;
/// the error that ends the stream is its last item. Dropping it closes the connection.
#[derive(Debug)]
pub struct DataEventStream {
    rx: mpsc::Receiver<Item>,
}

impl DataEventStream {
    /// As Stream::next, with frame receipt times for data and None for lifecycle events.
    pub async fn next_timed(
        &mut self,
    ) -> Option<Result<(DataStreamEvent, Option<Receipt>), AlpacaError>> {
        self.rx.recv().await.map(|item| match item {
            Item::Received(e, t) => Ok((e, Some(t))),
            Item::Event(e) => Ok((e, None)),
            Item::Error(e) | Item::Fatal(e) => Err(e),
        })
    }
}
impl Stream for DataEventStream {
    type Item = Result<DataStreamEvent, AlpacaError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx).map(|item| {
            item.map(|item| match item {
                Item::Event(event) | Item::Received(event, _) => Ok(event),
                Item::Error(e) | Item::Fatal(e) => Err(e),
            })
        })
    }
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// How one connected session ended.
enum SessionEnd {
    /// `stop()` was called, or the consumer went away.
    Done,
    /// An error no reconnect should retry.
    Fatal(AlpacaError),
    /// The socket was lost. `subscribed` says whether it got as far as a subscription.
    Lost {
        error: Option<AlpacaError>,
        subscribed: bool,
    },
}

/// Low-level market data stream connection: authenticates, subscribes, and turns frames into
/// [`DataStreamEvent`]s. The asset-class streams build one; use it directly only for a feed
/// they do not cover.
pub struct DataStreamConnection {
    ws_url: String,
    api_key: String,
    secret_key: String,
    subscribe_msg: SubscribeMsg,
    encoding: Encoding,
    reconnect: Option<ReconnectPolicy>,
    capacity: std::num::NonZeroUsize,
}

impl DataStreamConnection {
    pub fn new(
        ws_url: String,
        api_key: String,
        secret_key: String,
        subscribe_msg: SubscribeMsg,
    ) -> Self {
        Self {
            ws_url,
            api_key,
            secret_key,
            subscribe_msg,
            encoding: Encoding::Json,
            reconnect: None,
            capacity: std::num::NonZeroUsize::new(EVENT_BUFFER).unwrap(),
        }
    }

    /// The encoding to send and ask for. The option stream needs [`Encoding::Msgpack`].
    pub fn with_encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = encoding;
        self
    }

    /// Reconnect after the socket is lost; see [`ReconnectPolicy`].
    pub fn with_reconnect(mut self, policy: ReconnectPolicy) -> Self {
        self.reconnect = Some(policy);
        self
    }

    /// Starts the connection in its own task and returns its events.
    pub fn into_stream(self) -> DataEventStream {
        self.into_stream_with_monitor(Monitor::default())
    }

    // Keep the observer and watch receiver on the driver task. Either field on the
    // public connection would remove its UnwindSafe and RefUnwindSafe impls.
    pub(crate) fn into_stream_with_monitor(self, monitor: Monitor) -> DataEventStream {
        DataEventStream {
            rx: self.spawn(monitor, None),
        }
    }

    fn spawn(
        self,
        monitor: Monitor,
        mut stop: Option<watch::Receiver<bool>>,
    ) -> mpsc::Receiver<Item> {
        let (tx, rx) = mpsc::channel(self.capacity.get());
        tokio::spawn(async move {
            self.drive(tx, &monitor, &mut stop).await;
            monitor.notify(StreamNotice::Ended);
        });
        rx
    }

    async fn drive(
        self,
        tx: mpsc::Sender<Item>,
        monitor: &Monitor,
        stop: &mut Option<watch::Receiver<bool>>,
    ) {
        let mut end = self.session(&tx, monitor, stop, None).await;
        let mut attempts = 0u32;
        loop {
            match end {
                SessionEnd::Done => return,
                SessionEnd::Fatal(e) => {
                    let _ = tx.send(Item::Fatal(e)).await;
                    return;
                }
                SessionEnd::Lost { error, subscribed } => {
                    monitor.notify(StreamNotice::Disconnected);
                    let Some(policy) = self.reconnect.clone() else {
                        // No policy: a lost socket ends the stream, and a clean close is not
                        // an error.
                        if let Some(e) = error {
                            let _ = tx.send(Item::Fatal(e)).await;
                        }
                        return;
                    };
                    if subscribed {
                        attempts = 0;
                        let reason = error
                            .as_ref()
                            .map_or_else(|| "closed by server".to_string(), |e| e.to_string());
                        warn!(%reason, "data stream disconnected, reconnecting");
                        let event = ConnectionEvent::Disconnected { reason };
                        if !forward(&tx, Item::Event(DataStreamEvent::Connection(event)), stop)
                            .await
                        {
                            return;
                        }
                    }
                    attempts = attempts.saturating_add(1);
                    if policy.max_attempts.is_some_and(|max| attempts > max) {
                        let last =
                            error.map_or_else(|| "closed by server".into(), |e| e.to_string());
                        let e = AlpacaError::WebSocket(format!(
                            "gave up reconnecting after {} attempts: {last}",
                            attempts - 1
                        ));
                        let _ = tx.send(Item::Fatal(e)).await;
                        return;
                    }
                    let wait = policy.backoff(attempts);
                    monitor.notify(StreamNotice::Retrying {
                        attempt: attempts,
                        delay: wait,
                    });
                    debug!(attempt = attempts, ?wait, "waiting before reconnecting");
                    tokio::select! {
                        _ = tokio::time::sleep(wait) => {}
                        _ = stop_requested(stop) => return,
                        _ = tx.closed() => return,
                    }
                    end = self.session(&tx, monitor, stop, Some(attempts)).await;
                }
            }
        }
    }

    /// One connection: connect, authenticate, subscribe, then read until it ends.
    /// `reconnect` is the attempt number when this session is a reconnect.
    async fn session(
        &self,
        tx: &mpsc::Sender<Item>,
        monitor: &Monitor,
        stop: &mut Option<watch::Receiver<bool>>,
        reconnect: Option<u32>,
    ) -> SessionEnd {
        if stop.as_ref().is_some_and(|s| *s.borrow()) {
            return SessionEnd::Done;
        }
        let early = |e| SessionEnd::Lost {
            error: Some(e),
            subscribed: false,
        };
        let deadline = tokio::time::Instant::now() + Duration::from_secs(30);
        let ws = tokio::select! {
            ws = connect(&self.ws_url, self.encoding) => ws,
            _ = tx.closed()=>return SessionEnd::Done,
            _ = tokio::time::sleep_until(deadline)=>return early(AlpacaError::WebSocket("connect timeout".into())),
            _ = stop_requested(stop) => return SessionEnd::Done,
        };
        let (mut write, mut read) = match ws {
            Ok(ws) => ws.split(),
            Err(e) => return early(e),
        };

        debug!("authenticating data stream");
        let auth = AuthMsg {
            action: "auth",
            key: &self.api_key,
            secret: &self.secret_key,
        };
        if let Err(e) = send_frame(&mut write, self.encoding, &auth).await {
            return early(e);
        }
        debug!("sending subscription message");
        if let Err(e) = send_frame(&mut write, self.encoding, &self.subscribe_msg).await {
            return early(e);
        }

        let mut subscribed = false;
        loop {
            let msg = tokio::select! {
                msg = read.next() => msg,
                _ = tokio::time::sleep_until(deadline), if !subscribed=>return early(AlpacaError::WebSocket("subscription timeout".into())),
                _ = stop_requested(stop) => {
                    close_gracefully(&mut write, &mut read).await;
                    return SessionEnd::Done;
                }
                _ = tx.closed() => {
                    close_gracefully(&mut write, &mut read).await;
                    return SessionEnd::Done;
                }
            };
            let msg = match msg {
                None => {
                    return SessionEnd::Lost {
                        error: None,
                        subscribed,
                    }
                }
                Some(Err(e)) => {
                    let e = AlpacaError::WebSocket(e.to_string());
                    return if subscribed {
                        SessionEnd::Lost {
                            error: Some(e),
                            subscribed,
                        }
                    } else {
                        early(e)
                    };
                }
                Some(Ok(msg)) => msg,
            };
            let receipt = monitor.frame(&msg);
            match &msg {
                Message::Ping(data) => {
                    if let Err(e) = write.send(Message::Pong(data.clone())).await {
                        warn!(error = %e, "failed to send Pong");
                    }
                    continue;
                }
                Message::Close(frame) => {
                    debug!(frame = ?frame, "stream closed by server");
                    return SessionEnd::Lost {
                        error: None,
                        subscribed,
                    };
                }
                _ => {}
            }
            let Some(messages) = decode_frame(&msg) else {
                if msg.is_text() || msg.is_binary() {
                    monitor.notify(StreamNotice::DecodeFailure);
                }
                continue;
            };
            for message in messages {
                let event = match message {
                    Lenient::Bad(raw) => {
                        monitor.notify(StreamNotice::DecodeFailure);
                        let reason = serde_json::from_value::<WireMessage>(raw.clone())
                            .err()
                            .map(|e| e.to_string())
                            .unwrap_or_default();
                        warn!(%raw, %reason, "failed to decode stream message");
                        continue;
                    }
                    Lenient::Msg(WireMessage::Success { msg }) => {
                        debug!(%msg, "data stream status");
                        continue;
                    }
                    Lenient::Msg(WireMessage::Subscription { channels }) => {
                        let requested = serde_json::to_value(&self.subscribe_msg)
                            .expect("subscription strings");
                        for (name, symbols) in requested.as_object().unwrap() {
                            if let Some(wanted) = symbols.as_array() {
                                if !channels
                                    .get(name)
                                    .and_then(|v| v.as_array())
                                    .is_some_and(|got| wanted.iter().all(|s| got.contains(s)))
                                {
                                    return SessionEnd::Fatal(AlpacaError::Stream {
                                        code: 0,
                                        msg: format!("incomplete subscription for {name}"),
                                    });
                                }
                            }
                        }
                        debug!("subscription confirmed");
                        if !subscribed {
                            subscribed = true;
                            monitor.notify(StreamNotice::Ready);
                            if let Some(attempts) = reconnect {
                                let event = ConnectionEvent::Reconnected { attempts };
                                if !forward(
                                    tx,
                                    Item::Event(DataStreamEvent::Connection(event)),
                                    stop,
                                )
                                .await
                                {
                                    close_gracefully(&mut write, &mut read).await;
                                    return SessionEnd::Done;
                                }
                            }
                        }
                        continue;
                    }
                    Lenient::Msg(WireMessage::Error { code, msg }) => {
                        error!(code, %msg, "Alpaca stream error");
                        let e = AlpacaError::Stream { code, msg };
                        if subscribed {
                            if !forward(tx, Item::Error(e), stop).await {
                                close_gracefully(&mut write, &mut read).await;
                                return SessionEnd::Done;
                            }
                            continue;
                        }
                        close_gracefully(&mut write, &mut read).await;
                        return if reconnect.is_some() && !PERMANENT_ERRORS.contains(&code) {
                            SessionEnd::Lost {
                                error: Some(e),
                                subscribed: false,
                            }
                        } else {
                            SessionEnd::Fatal(e)
                        };
                    }
                    Lenient::Msg(WireMessage::Unknown) => {
                        debug!("ignoring stream message of an unknown type");
                        continue;
                    }
                    Lenient::Msg(WireMessage::Trade(v)) => DataStreamEvent::Trade(v),
                    Lenient::Msg(WireMessage::Quote(v)) => DataStreamEvent::Quote(v),
                    Lenient::Msg(WireMessage::Bar(v)) => DataStreamEvent::Bar(v),
                    Lenient::Msg(WireMessage::UpdatedBar(v)) => DataStreamEvent::UpdatedBar(v),
                    Lenient::Msg(WireMessage::DailyBar(v)) => DataStreamEvent::DailyBar(v),
                    Lenient::Msg(WireMessage::TradingStatus(v)) => {
                        DataStreamEvent::TradingStatus(v)
                    }
                    Lenient::Msg(WireMessage::TradeCancel(v)) => DataStreamEvent::TradeCancel(v),
                    Lenient::Msg(WireMessage::TradeCorrection(v)) => {
                        DataStreamEvent::TradeCorrection(v)
                    }
                    Lenient::Msg(WireMessage::Orderbook(v)) => DataStreamEvent::Orderbook(v),
                    Lenient::Msg(WireMessage::News(v)) => DataStreamEvent::News(v),
                };
                if tx.capacity() == 0 {
                    monitor.notify(StreamNotice::Backpressure {
                        capacity: tx.max_capacity(),
                    });
                }
                if !forward(tx, Item::Received(event, receipt), stop).await {
                    close_gracefully(&mut write, &mut read).await;
                    return SessionEnd::Done;
                }
            }
        }
    }
}

async fn connect(url: &str, encoding: Encoding) -> Result<Socket, AlpacaError> {
    debug!(%url, ?encoding, "connecting to data stream");
    let mut request = url
        .into_client_request()
        .map_err(|e| AlpacaError::WebSocket(e.to_string()))?;
    if encoding == Encoding::Msgpack {
        request.headers_mut().insert(
            "Content-Type",
            HeaderValue::from_static("application/msgpack"),
        );
    }
    let (ws, _) = connect_async(request)
        .await
        .map_err(|e| AlpacaError::WebSocket(e.to_string()))?;
    Ok(ws)
}

async fn send_frame<S, T>(write: &mut S, encoding: Encoding, frame: &T) -> Result<(), AlpacaError>
where
    S: SinkExt<Message> + Unpin,
    S::Error: std::fmt::Display,
    T: Serialize,
{
    let msg = match encoding {
        Encoding::Json => Message::Text(serde_json::to_string(frame)?.into()),
        Encoding::Msgpack => Message::Binary(
            rmp_serde::to_vec_named(frame)
                .map_err(|e| AlpacaError::Msgpack(e.to_string()))?
                .into(),
        ),
    };
    write
        .send(msg)
        .await
        .map_err(|e| AlpacaError::WebSocket(e.to_string()))
}

/// How long to wait for the server's reply to our Close frame.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(1);

/// Closes a socket with the closing handshake: sends Close, then reads until the server's
/// Close (or the end) for at most [`CLOSE_TIMEOUT`]. Dropping the socket right after sending
/// Close makes Windows reset the connection, which discards the Close frame unread.
pub(crate) async fn close_gracefully<W, R, E>(write: &mut W, read: &mut R)
where
    W: SinkExt<Message> + Unpin,
    R: Stream<Item = Result<Message, E>> + Unpin,
{
    let _ = write.send(Message::Close(None)).await;
    let _ = tokio::time::timeout(CLOSE_TIMEOUT, async {
        while let Some(Ok(msg)) = read.next().await {
            if msg.is_close() {
                break;
            }
        }
    })
    .await;
}

/// Sends an item, giving up if the stream is stopped or the consumer is gone.
async fn forward(
    tx: &mpsc::Sender<Item>,
    item: Item,
    stop: &mut Option<watch::Receiver<bool>>,
) -> bool {
    tokio::select! {
        sent = tx.send(item) => sent.is_ok(),
        _ = stop_requested(stop) => false,
    }
}

/// Resolves once `stop()` has been called. Never resolves without a stop signal, or once the
/// stream that owned the signal is gone (`into_stream` consumed it).
async fn stop_requested(stop: &mut Option<watch::Receiver<bool>>) {
    if let Some(rx) = stop {
        if rx.wait_for(|stopped| *stopped).await.is_ok() {
            return;
        }
    }
    std::future::pending::<()>().await
}

pub(crate) type Handler<T> = Arc<dyn Fn(T) + Send + Sync + 'static>;

/// The parts every asset-class stream shares: credentials, the URL override, reconnect, stop,
/// and the error and connection handlers.
pub(crate) struct StreamCore {
    pub(crate) api_key: String,
    pub(crate) secret_key: String,
    pub(crate) url_override: Option<String>,
    pub(crate) reconnect: Option<ReconnectPolicy>,
    pub(crate) monitor: Monitor,
    pub(crate) capacity: std::num::NonZeroUsize,
    pub(crate) stop: watch::Sender<bool>,
    pub(crate) error_handler: Option<Handler<AlpacaError>>,
    pub(crate) connection_handler: Option<Handler<ConnectionEvent>>,
}

impl StreamCore {
    pub(crate) fn new(api_key: &str, secret_key: &str) -> Self {
        Self {
            api_key: api_key.to_string(),
            secret_key: secret_key.to_string(),
            url_override: None,
            reconnect: None,
            monitor: Monitor::default(),
            capacity: std::num::NonZeroUsize::new(EVENT_BUFFER).unwrap(),
            stop: watch::channel(false).0,
            error_handler: None,
            connection_handler: None,
        }
    }

    pub(crate) fn connection(
        &self,
        default_url: String,
        sub: SubscribeMsg,
        encoding: Encoding,
    ) -> DataStreamConnection {
        let url = self.url_override.clone().unwrap_or(default_url);
        let mut conn =
            DataStreamConnection::new(url, self.api_key.clone(), self.secret_key.clone(), sub)
                .with_encoding(encoding);
        if let Some(policy) = &self.reconnect {
            conn = conn.with_reconnect(policy.clone());
        }
        conn.capacity = self.capacity;
        conn
    }

    /// Runs `conn` and hands each event to `dispatch` on this task, not the socket's.
    pub(crate) async fn run(
        &self,
        conn: DataStreamConnection,
        dispatch: impl Fn(DataStreamEvent),
    ) -> Result<(), AlpacaError> {
        let mut rx = conn.spawn(self.monitor.clone(), Some(self.stop.subscribe()));
        while let Some(item) = rx.recv().await {
            match item {
                Item::Event(DataStreamEvent::Connection(event)) => {
                    if let Some(h) = &self.connection_handler {
                        h(event);
                    }
                }
                Item::Event(event) | Item::Received(event, _) => dispatch(event),
                Item::Error(e) => match &self.error_handler {
                    Some(h) => h(e),
                    None => error!(error = %e, "unhandled stream error"),
                },
                Item::Fatal(e) => return Err(e),
            }
        }
        Ok(())
    }
}

/// Adds the methods every asset-class stream shares. The type needs a `core: StreamCore`
/// field and a `fn connection(&self) -> DataStreamConnection`.
macro_rules! shared_stream_methods {
    () => {
        /// Set a bounded queue. The producer waits when full.
        pub fn with_event_capacity(mut self, capacity: std::num::NonZeroUsize) -> Self {
            self.core.capacity = capacity;
            self
        }
        /// Observe frame receipts, pressure and connection state on the socket task.
        pub fn with_monitor(
            mut self,
            f: impl Fn($crate::common::monitor::StreamNotice<'_>) + Send + Sync + 'static,
        ) -> Self {
            self.core.monitor = $crate::common::monitor::Monitor::new(f);
            self
        }
        /// Reconnect, re-authenticate and resubscribe after the socket is lost. Off by
        /// default: without it `run` returns once the connection drops.
        pub fn with_reconnect(
            mut self,
            policy: $crate::data::live::websocket::ReconnectPolicy,
        ) -> Self {
            self.core.reconnect = Some(policy);
            self
        }

        /// Called with each error Alpaca reports after the subscription; the stream goes on.
        /// Without a handler they are logged. Errors that end the stream are returned by
        /// `run` instead.
        pub fn on_error<F>(&mut self, handler: F)
        where
            F: Fn($crate::error::AlpacaError) + Send + Sync + 'static,
        {
            self.core.error_handler = Some(std::sync::Arc::new(handler));
        }

        /// Called when the connection is lost and when it comes back; needs
        /// [`with_reconnect`](Self::with_reconnect).
        pub fn on_connection<F>(&mut self, handler: F)
        where
            F: Fn($crate::data::live::websocket::ConnectionEvent) + Send + Sync + 'static,
        {
            self.core.connection_handler = Some(std::sync::Arc::new(handler));
        }

        /// Ends a `run` in progress, which then returns `Ok(())`. A stopped stream stays
        /// stopped: a later `run` returns at once. To stop from another task, share the
        /// stream in an `Arc`.
        pub fn stop(&self) {
            self.core.stop.send_replace(true);
        }

        /// Connects and runs until the stream ends, `stop` is called, or an error ends it.
        ///
        /// The socket is read on its own task; the handlers run on this one, in order. They
        /// should still return quickly: while they run, events queue up (up to
        /// [`EVENT_BUFFER`](crate::data::live::websocket::EVENT_BUFFER)), and on a
        /// current-thread runtime a handler that blocks stalls the socket too. For async
        /// processing, use [`into_stream`](Self::into_stream).
        pub async fn run(&self) -> Result<(), $crate::error::AlpacaError> {
            self.core
                .run(self.connection(), |event| self.dispatch(event))
                .await
        }

        /// Connects and returns the events as a [`futures_util::Stream`], in place of the
        /// handlers. Dropping the stream closes the connection.
        pub fn into_stream(self) -> $crate::data::live::websocket::DataEventStream {
            self.connection()
                .into_stream_with_monitor(self.core.monitor)
        }
    };
}
pub(crate) use shared_stream_methods;
