use crate::common::client::base_url;
use crate::data::enums::OptionsFeed;
use crate::data::live::websocket::{
    shared_stream_methods, DataStreamConnection, DataStreamEvent, Encoding, StreamCore,
    SubscribeMsg,
};
use crate::data::models::{Quote, Trade};
use std::sync::Arc;

pub type Handler<T> = Arc<dyn Fn(T) + Send + Sync + 'static>;

/// Real-time WebSocket stream for options market data.
///
/// The option stream only speaks msgpack; this stream asks for it and sends msgpack frames.
pub struct OptionDataStream {
    core: StreamCore,
    feed: OptionsFeed,
    trade_syms: Vec<String>,
    quote_syms: Vec<String>,
    trade_handler: Option<Handler<Trade>>,
    quote_handler: Option<Handler<Quote>>,
}

impl OptionDataStream {
    /// A stream on the free `indicative` feed. Use [`with_feed`](Self::with_feed) for OPRA.
    pub fn new(api_key: &str, secret_key: &str) -> Self {
        Self {
            core: StreamCore::new(api_key, secret_key),
            feed: OptionsFeed::Indicative,
            trade_syms: Vec::new(),
            quote_syms: Vec::new(),
            trade_handler: None,
            quote_handler: None,
        }
    }

    /// Create a stream pointed at a custom WebSocket URL (for testing / mocking).
    #[doc(hidden)]
    pub fn new_with_url(api_key: &str, secret_key: &str, url: &str) -> Self {
        let mut stream = Self::new(api_key, secret_key);
        stream.core.url_override = Some(url.to_string());
        stream
    }

    /// The feed to stream: `Indicative` (the default, free) or `Opra` (needs a subscription).
    pub fn with_feed(mut self, feed: OptionsFeed) -> Self {
        self.feed = feed;
        self
    }

    pub fn subscribe_trades<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(Trade) + Send + Sync + 'static,
    {
        self.trade_syms.extend(symbols.into_iter().map(Into::into));
        self.trade_handler = Some(Arc::new(handler));
    }

    pub fn subscribe_quotes<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(Quote) + Send + Sync + 'static,
    {
        self.quote_syms.extend(symbols.into_iter().map(Into::into));
        self.quote_handler = Some(Arc::new(handler));
    }

    fn ws_url(&self) -> String {
        let feed = match self.feed {
            OptionsFeed::Opra => "opra",
            _ => "indicative",
        };
        format!("{}/v1beta1/{feed}", base_url::MARKET_DATA_STREAM)
    }

    fn connection(&self) -> DataStreamConnection {
        let sub = SubscribeMsg::subscribe(
            self.trade_syms.clone(),
            self.quote_syms.clone(),
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        );
        self.core.connection(self.ws_url(), sub, Encoding::Msgpack)
    }

    fn dispatch(&self, event: DataStreamEvent) {
        match event {
            DataStreamEvent::Trade(v) => {
                if let Some(h) = &self.trade_handler {
                    h(v);
                }
            }
            DataStreamEvent::Quote(v) => {
                if let Some(h) = &self.quote_handler {
                    h(v);
                }
            }
            _ => {}
        }
    }

    shared_stream_methods!();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Alpaca's "Real-time Option Data" doc: `wss://stream.data.alpaca.markets/v1beta1/{feed}`.
    #[test]
    fn test_option_stream_url_per_feed() {
        let stream = OptionDataStream::new("k", "s");
        assert_eq!(
            stream.ws_url(),
            "wss://stream.data.alpaca.markets/v1beta1/indicative"
        );
        let stream = stream.with_feed(OptionsFeed::Opra);
        assert_eq!(
            stream.ws_url(),
            "wss://stream.data.alpaca.markets/v1beta1/opra"
        );
    }
}
