use thiserror::Error;

/// Every error this crate returns. `#[non_exhaustive]`: match it with a `_` arm, so a new
/// failure mode can be added without breaking callers.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AlpacaError {
    #[error("invalid order: {0}")]
    InvalidOrder(&'static str),
    #[error("pagination cursor repeated")]
    RepeatedCursor,
    /// A write may have reached Alpaca. Reconcile by client ID before another order.
    #[error("unknown submission outcome for {client_order_id}: {source}")]
    SubmissionUnknown {
        client_order_id: String,
        #[source]
        source: Box<AlpacaError>,
    },

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("API error (status={status_code}, code={code}): {message}")]
    Api {
        status_code: u16,
        code: u32,
        message: String,
    },

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("WebSocket error: {0}")]
    WebSocket(String),

    #[error("Invalid credentials: {0}")]
    InvalidCredentials(String),

    #[error("Msgpack error: {0}")]
    Msgpack(String),

    /// An error message from a market data stream: `[{"T":"error","code":…,"msg":…}]`, with
    /// the code and message from Alpaca's error table (for example `402 auth failed`,
    /// `406 connection limit exceeded`, `409 insufficient subscription`). Code 0 is a notice on
    /// an [`EventStream`](crate::common::events::EventStream), which has no codes.
    #[error("stream error {code}: {msg}")]
    Stream { code: u16, msg: String },
}
