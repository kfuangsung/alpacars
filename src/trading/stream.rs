use crate::common::client::base_url;
use crate::common::monitor::{Monitor, StreamNotice};
use crate::data::live::ReconnectPolicy;
use crate::error::AlpacaError;
use crate::trading::models::TradeUpdate;
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::watch;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{debug, info, warn};

/// `{"action": "auth", "key": ..., "secret": ...}`, per Alpaca's "Websocket Streaming" doc.
#[derive(Debug, Serialize)]
struct AuthMessage<'a> {
    action: &'a str,
    key: &'a str,
    secret: &'a str,
}

#[derive(Debug, Serialize)]
struct ListenMessage<'a> {
    action: &'a str,
    data: ListenData<'a>,
}

#[derive(Debug, Serialize)]
struct ListenData<'a> {
    streams: &'a [&'a str],
}

pub type TradeUpdateHandler = Arc<dyn Fn(TradeUpdate) + Send + Sync + 'static>;

/// Real-time WebSocket stream for trade updates.
///
/// Connect to the Alpaca trading stream to receive live order/fill notifications.
pub struct TradingStream {
    api_key: String,
    secret_key: String,
    paper: bool,
    url_override: Option<String>,
    trade_update_handler: Option<TradeUpdateHandler>,
    stop: watch::Sender<bool>,
    reconnect: Option<ReconnectPolicy>,
    monitor: Monitor,
}

impl TradingStream {
    pub fn new(api_key: &str, secret_key: &str, paper: bool) -> Self {
        Self {
            api_key: api_key.to_string(),
            secret_key: secret_key.to_string(),
            paper,
            url_override: None,
            trade_update_handler: None,
            stop: watch::channel(false).0,
            reconnect: None,
            monitor: Monitor::default(),
        }
    }

    /// Create a stream pointed at a custom WebSocket URL (for testing / mocking).
    #[doc(hidden)]
    pub fn new_with_url(api_key: &str, secret_key: &str, url: &str) -> Self {
        Self {
            url_override: Some(url.to_string()),
            ..Self::new(api_key, secret_key, true)
        }
    }

    /// Register a handler called for every trade update event.
    pub fn subscribe_trade_updates<F>(&mut self, handler: F)
    where
        F: Fn(TradeUpdate) + Send + Sync + 'static,
    {
        self.trade_update_handler = Some(Arc::new(handler));
    }

    fn stream_url(&self) -> &str {
        match &self.url_override {
            Some(url) => url,
            None if self.paper => base_url::TRADING_STREAM_PAPER,
            None => base_url::TRADING_STREAM_LIVE,
        }
    }

    /// Opt into transport recovery. The caller must reconcile any missed fills.
    pub fn with_reconnect(mut self, policy: ReconnectPolicy) -> Self {
        self.reconnect = Some(policy);
        self
    }
    /// Observe incoming frames and lifecycle transitions synchronously. Do not block.
    pub fn with_monitor(mut self, f: impl Fn(StreamNotice<'_>) + Send + Sync + 'static) -> Self {
        self.monitor = Monitor::new(f);
        self
    }

    /// Run until stopped or a terminal error. Authentication and protocol failures
    /// are terminal. Only confirmed trade_updates subscriptions reset the retry budget.
    pub async fn run(&self) -> Result<(), AlpacaError> {
        let result = self.supervise().await;
        self.monitor.notify(StreamNotice::Ended);
        result
    }

    async fn supervise(&self) -> Result<(), AlpacaError> {
        let mut stop = self.stop.subscribe();
        let mut attempts = 0u32;
        loop {
            if *stop.borrow() {
                return Ok(());
            }
            let mut ready = false;
            let result = self.session(&mut stop, &mut ready).await;
            if *stop.borrow() {
                return Ok(());
            }
            self.monitor.notify(StreamNotice::Disconnected);
            if !matches!(result, Ok(()) | Err(AlpacaError::WebSocket(_))) {
                return result;
            }
            let Some(policy) = &self.reconnect else {
                return result;
            };
            if ready {
                attempts = 0;
            }
            if policy.max_attempts.is_some_and(|max| attempts >= max) {
                return result.and(Err(AlpacaError::WebSocket(
                    "trading reconnect budget exhausted".into(),
                )));
            }
            attempts = attempts.saturating_add(1);
            let delay = policy.backoff(attempts);
            self.monitor.notify(StreamNotice::Retrying {
                attempt: attempts,
                delay,
            });
            tokio::select! {
                _=stop.wait_for(|s|*s)=>return Ok(()),
                _=tokio::time::sleep(delay)=>{}
            }
        }
    }

    async fn session(
        &self,
        stop: &mut watch::Receiver<bool>,
        ready: &mut bool,
    ) -> Result<(), AlpacaError> {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
        let mut authorized = false;
        let url = self.stream_url();
        debug!(url, paper = self.paper, "connecting to trading stream");
        let (ws,_)=tokio::select!{
            _=stop.wait_for(|s|*s)=>return Ok(()),
            _=tokio::time::sleep_until(deadline)=>return Err(AlpacaError::WebSocket("connect timeout".into())),
            result=connect_async(url)=>result
        }
            .map_err(|e| AlpacaError::WebSocket(e.to_string()))?;

        let (mut write, mut read) = ws.split();

        debug!("authenticating trading stream");
        let auth = serde_json::to_string(&AuthMessage {
            action: "auth",
            key: &self.api_key,
            secret: &self.secret_key,
        })?;
        write
            .send(Message::Text(auth.into()))
            .await
            .map_err(|e| AlpacaError::WebSocket(e.to_string()))?;

        debug!("subscribing to trade_updates");
        let listen = serde_json::to_string(&ListenMessage {
            action: "listen",
            data: ListenData {
                streams: &["trade_updates"],
            },
        })?;
        write
            .send(Message::Text(listen.into()))
            .await
            .map_err(|e| AlpacaError::WebSocket(e.to_string()))?;

        let handler = self.trade_update_handler.clone();

        loop {
            let msg = tokio::select! {
                msg = read.next() => msg,
                _=tokio::time::sleep_until(deadline), if !*ready=>return Err(AlpacaError::WebSocket("listen timeout".into())),
                // `wait_for`'s guard is not `Send`; drop it inside so `run` can be spawned.
                _ = async { drop(stop.wait_for(|stopped| *stopped).await) } => {
                    debug!("trading stream stopped");
                    crate::data::live::websocket::close_gracefully(&mut write, &mut read).await;
                    return Ok(());
                }
            };
            let Some(msg) = msg else { break };
            let msg = msg.map_err(|e| AlpacaError::WebSocket(e.to_string()))?;
            self.monitor.frame(&msg);
            match msg {
                Message::Text(text) => match serde_json::from_str(&text) {
                    Ok(event) => Self::handle_event(
                        &event,
                        handler.as_ref(),
                        &mut authorized,
                        ready,
                        &self.monitor,
                    )?,
                    Err(e) => {
                        self.monitor.notify(StreamNotice::DecodeFailure);
                        return Err(e.into());
                    }
                },
                // The paper stream sends `trade_updates` in binary frames (Alpaca's
                // "Websocket Streaming" doc). They carry JSON, or MessagePack if negotiated.
                Message::Binary(bytes) => match serde_json::from_slice(&bytes)
                    .or_else(|_| rmp_serde::from_slice::<serde_json::Value>(&bytes))
                {
                    Ok(event) => Self::handle_event(
                        &event,
                        handler.as_ref(),
                        &mut authorized,
                        ready,
                        &self.monitor,
                    )?,
                    Err(e) => {
                        self.monitor.notify(StreamNotice::DecodeFailure);
                        return Err(AlpacaError::Msgpack(e.to_string()));
                    }
                },
                Message::Close(frame) => {
                    debug!(frame = ?frame, "trading stream closed by server");
                    break;
                }
                Message::Ping(data) => {
                    if let Err(e) = write.send(Message::Pong(data)).await {
                        warn!(error = %e, "failed to send Pong");
                    }
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn handle_event(
        event: &serde_json::Value,
        handler: Option<&TradeUpdateHandler>,
        authorized: &mut bool,
        ready: &mut bool,
        monitor: &Monitor,
    ) -> Result<(), AlpacaError> {
        let stream = event["stream"].as_str().unwrap_or("");
        if stream == "trade_updates" {
            if !*ready {
                return Err(AlpacaError::Stream {
                    code: 0,
                    msg: "update before confirmed subscription".into(),
                });
            }
            let event_type = event["data"]["event"].as_str().unwrap_or("unknown");
            info!(event_type, "trading stream: trade_updates event received");
            if let Some(h) = handler {
                match serde_json::from_value::<TradeUpdate>(event["data"].clone()) {
                    Ok(update) => h(update),
                    Err(e) => {
                        monitor.notify(StreamNotice::DecodeFailure);
                        return Err(e.into());
                    }
                }
            }
        } else if stream == "authorization" {
            let status = event["data"]["status"].as_str().unwrap_or("unknown");
            if status == "authorized" {
                *authorized = true;
                info!("trading stream authenticated successfully");
            } else {
                // `{"stream":"authorization","data":{"status":"unauthorized",…}}`, per the
                // "Websocket Streaming" doc: nothing will ever arrive, so end the stream.
                let action = event["data"]["action"].as_str().unwrap_or("authenticate");
                return Err(AlpacaError::InvalidCredentials(format!(
                    "trading stream {action}: {status}"
                )));
            }
        } else if stream == "listening" {
            if !*authorized
                || !event["data"]["streams"]
                    .as_array()
                    .is_some_and(|streams| streams.iter().any(|s| s == "trade_updates"))
            {
                return Err(AlpacaError::Stream {
                    code: 0,
                    msg: "trade_updates subscription not confirmed".into(),
                });
            }
            *ready = true;
            monitor.notify(StreamNotice::Ready);
            info!("trading stream subscription confirmed");
        } else if !stream.is_empty() {
            debug!(stream, "received message for unhandled stream");
        }
        Ok(())
    }

    /// Ends a [`run`](Self::run) in progress, which closes the socket and returns `Ok(())`.
    /// A stopped stream stays stopped: a later `run` returns at once. To stop from another
    /// task, share the stream in an `Arc`.
    pub fn stop(&self) {
        self.stop.send_replace(true);
    }
}
