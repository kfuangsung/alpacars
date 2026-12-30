//! Alpaca's event streams: Server-Sent Events (SSE) over a long-lived HTTP response.
//!
//! The clients' `get_*_events` methods return an [`EventStream`]. Pick what it delivers with an
//! [`EventRange`]: nothing set streams live events only; a start replays history first and then
//! goes on live; a start and an end replay that range and finish.
//!
//! An `EventStream` does not reconnect. A stream without an end that finishes, or fails with
//! [`AlpacaError::Http`], has lost its connection: call the method again with
//! [`EventRange::after`] and the ID of the last event you handled. Some streams send that event
//! again, so skip an ID you have already handled.

use crate::error::AlpacaError;
use futures_util::{stream, stream::BoxStream, Stream, StreamExt};
use jiff::{civil::Date, Timestamp};
use serde::{de::DeserializeOwned, Serialize};
use std::collections::VecDeque;
use std::pin::Pin;
use std::task::{Context, Poll};
use tracing::debug;

/// A day or an instant, for the ends of an [`EventRange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum EventTime {
    /// Sent as `YYYY-MM-DD`. Every event stream documents this format except corporate
    /// actions.
    Date(Date),
    /// Sent as RFC 3339. Documented for the account activity, rebalancer and corporate action
    /// streams; the others document dates only.
    Timestamp(Timestamp),
}

impl From<Date> for EventTime {
    fn from(date: Date) -> Self {
        Self::Date(date)
    }
}

impl From<Timestamp> for EventTime {
    fn from(timestamp: Timestamp) -> Self {
        Self::Timestamp(timestamp)
    }
}

/// Which events a stream delivers. The default is live events only, from now on.
///
/// Start with either `since` or `since_id`, not both. `until` requires `since`, and `until_id`
/// requires `since_id`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct EventRange {
    /// Replay events from here, then continue live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<EventTime>,
    /// End the stream here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until: Option<EventTime>,
    /// Replay events from this event ID (a ULID), then continue live.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since_id: Option<String>,
    /// End the stream at this event ID (a ULID).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub until_id: Option<String>,
}

impl EventRange {
    /// Replay from `time`, then continue live.
    pub fn since(time: impl Into<EventTime>) -> Self {
        Self {
            since: Some(time.into()),
            ..Self::default()
        }
    }

    /// Resume from an event ID (a ULID), then continue live. Some streams deliver the event
    /// with this ID again.
    pub fn after(event_id: impl Into<String>) -> Self {
        Self {
            since_id: Some(event_id.into()),
            ..Self::default()
        }
    }
}

/// A live [`futures_util::Stream`] of events. Dropping it closes the connection.
///
/// An `Err` item does not end the stream by itself, so keep polling until `None`:
///
/// - [`AlpacaError::Stream`] is a notice from the server, with code 0. Either it dropped events
///   because they were read too slowly, or it is closing the stream after an internal error.
/// - [`AlpacaError::Json`] is one event this version of the crate could not parse.
/// - [`AlpacaError::Http`] is a lost connection. Nothing follows it.
///
/// See the [module docs](self) for resuming.
pub struct EventStream<T> {
    messages: BoxStream<'static, Result<Message, AlpacaError>>,
    ready: VecDeque<Result<T, AlpacaError>>,
}

impl<T> std::fmt::Debug for EventStream<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventStream").finish_non_exhaustive()
    }
}

// `ready` is never pinned, so moving the stream is always fine.
impl<T> Unpin for EventStream<T> {}

impl<T: DeserializeOwned> EventStream<T> {
    pub(crate) fn new(response: reqwest::Response) -> Self {
        let state = (Some(response), Decoder::default());
        let messages = stream::unfold(state, |(mut response, mut decoder)| async move {
            loop {
                if let Some(message) = decoder.messages.pop_front() {
                    return Some((Ok(message), (response, decoder)));
                }
                match response.as_mut()?.chunk().await {
                    Ok(Some(chunk)) => decoder.push(&chunk),
                    Ok(None) => {
                        response = None;
                        decoder.finish();
                        if decoder.messages.is_empty() {
                            return None;
                        }
                    }
                    Err(e) => return Some((Err(e.into()), (None, decoder))),
                }
            }
        });
        Self {
            messages: messages.boxed(),
            ready: VecDeque::new(),
        }
    }

    fn accept(&mut self, message: Message) {
        match message {
            Message::Comment(text) => {
                let lower = text.to_ascii_lowercase();
                if lower.contains("too slowly") || lower.contains("internal server error") {
                    self.ready
                        .push_back(Err(AlpacaError::Stream { code: 0, msg: text }));
                } else {
                    debug!(comment = %text, "event stream comment");
                }
            }
            // The reference describes each payload as an array of events, but shows bare
            // events in most examples. Accept both.
            Message::Data(data) => match serde_json::from_str(&data) {
                Ok(serde_json::Value::Array(events)) => self.ready.extend(
                    events
                        .into_iter()
                        .map(|event| serde_json::from_value(event).map_err(AlpacaError::from)),
                ),
                Ok(event) => self
                    .ready
                    .push_back(serde_json::from_value(event).map_err(AlpacaError::from)),
                Err(e) => self.ready.push_back(Err(e.into())),
            },
        }
    }
}

impl<T: DeserializeOwned> Stream for EventStream<T> {
    type Item = Result<T, AlpacaError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if let Some(item) = this.ready.pop_front() {
                return Poll::Ready(Some(item));
            }
            match std::task::ready!(this.messages.poll_next_unpin(cx)) {
                Some(Ok(message)) => this.accept(message),
                Some(Err(e)) => return Poll::Ready(Some(Err(e))),
                None => return Poll::Ready(None),
            }
        }
    }
}

#[derive(Debug, PartialEq)]
enum Message {
    Data(String),
    Comment(String),
}

/// Splits an SSE byte stream into messages. Lines are decoded only once complete, so a chunk
/// may end anywhere, including inside a UTF-8 character or a CRLF.
#[derive(Debug, Default)]
struct Decoder {
    line: Vec<u8>,
    after_cr: bool,
    data: Option<String>,
    messages: VecDeque<Message>,
}

impl Decoder {
    fn push(&mut self, chunk: &[u8]) {
        for &byte in chunk {
            let after_cr = std::mem::take(&mut self.after_cr);
            match byte {
                b'\n' if after_cr => {}
                b'\n' => self.end_line(),
                b'\r' => {
                    self.after_cr = true;
                    self.end_line();
                }
                _ => self.line.push(byte),
            }
        }
    }

    /// The response ended: deliver an event even if its closing blank line is missing.
    fn finish(&mut self) {
        if !self.line.is_empty() {
            self.end_line();
        }
        self.dispatch();
    }

    fn end_line(&mut self) {
        let bytes = std::mem::take(&mut self.line);
        let line = String::from_utf8_lossy(&bytes);
        let line = line.trim_start_matches('\u{feff}');
        if line.is_empty() {
            self.dispatch();
        } else if let Some(comment) = line.strip_prefix(':') {
            self.messages
                .push_back(Message::Comment(comment.trim().to_string()));
        } else if let Some(value) = line.strip_prefix("data:") {
            let value = value.strip_prefix(' ').unwrap_or(value);
            match &mut self.data {
                Some(data) => {
                    data.push('\n');
                    data.push_str(value);
                }
                None => self.data = Some(value.to_string()),
            }
        }
        // `event`, `id` and `retry` carry nothing that is not in the payload.
    }

    fn dispatch(&mut self) {
        if let Some(data) = self.data.take().filter(|data| !data.trim().is_empty()) {
            self.messages.push_back(Message::Data(data));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = ": héllo\n\nid: 1\nevent: x\ndata: {\"a\":\ndata: \"é\"}\n\n\
                         data:[1]\r\n\r\ndata: 2\r\rdata\n\ndata: 3";

    fn expected() -> Vec<Message> {
        vec![
            Message::Comment("héllo".into()),
            Message::Data("{\"a\":\n\"é\"}".into()),
            Message::Data("[1]".into()),
            Message::Data("2".into()),
            Message::Data("3".into()),
        ]
    }

    #[test]
    fn test_decoder_accepts_any_chunk_boundary() {
        for size in 1..=INPUT.len() {
            let mut decoder = Decoder::default();
            for chunk in INPUT.as_bytes().chunks(size) {
                decoder.push(chunk);
            }
            decoder.finish();
            assert_eq!(Vec::from(decoder.messages), expected(), "chunks of {size}");
        }
    }

    #[test]
    fn test_event_is_delivered_at_its_blank_line() {
        let mut decoder = Decoder::default();
        decoder.push(b"data: 1\n");
        assert!(decoder.messages.is_empty());
        decoder.push(b"\n");
        assert_eq!(
            decoder.messages.pop_front(),
            Some(Message::Data("1".into()))
        );
    }
}
