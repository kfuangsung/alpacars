//! Optional, synchronous instrumentation for a single socket. Observers run on
//! the I/O task. Copy into a bounded queue with try_send and return immediately.
use std::{
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use tokio_tungstenite::tungstenite::Message;

/// Application-level frame arrival, before decoding. Excludes kernel timestamps.
#[derive(Debug, Clone, Copy)]
pub struct Receipt {
    pub wall: SystemTime,
    pub monotonic: Instant,
}

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum StreamNotice<'a> {
    /// Only inbound text and binary messages. One frame may contain many updates.
    Frame {
        received: Receipt,
        bytes: &'a [u8],
        binary: bool,
    },
    /// Subscription confirmed. Reconcile state independently before enabling orders.
    Ready,
    /// Producer must wait for capacity. No silent drop or inferred count of missed events.
    Backpressure {
        capacity: usize,
    },
    DecodeFailure,
    Disconnected,
    Retrying {
        attempt: u32,
        delay: Duration,
    },
    Ended,
}

type Observer = Arc<dyn Fn(StreamNotice<'_>) + Send + Sync>;

#[derive(Clone, Default)]
pub(crate) struct Monitor(Option<Observer>);

impl Monitor {
    pub(crate) fn new(f: impl Fn(StreamNotice<'_>) + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(f)))
    }
    pub(crate) fn notify(&self, event: StreamNotice<'_>) {
        if let Some(f) = &self.0 {
            f(event)
        }
    }
    pub(crate) fn frame(&self, msg: &Message) -> Receipt {
        let received = Receipt {
            monotonic: Instant::now(),
            wall: SystemTime::now(),
        };
        match msg {
            Message::Text(t) => self.notify(StreamNotice::Frame {
                received,
                bytes: t.as_bytes(),
                binary: false,
            }),
            Message::Binary(b) => self.notify(StreamNotice::Frame {
                received,
                bytes: b,
                binary: true,
            }),
            _ => {}
        }
        received
    }
}
