use crate::common::client::base_url;
use crate::data::live::websocket::{
    shared_stream_methods, DataStreamConnection, DataStreamEvent, Encoding, StreamCore,
    SubscribeMsg,
};
use crate::data::models::News;
use std::sync::Arc;

pub type NewsHandler = Arc<dyn Fn(News) + Send + Sync + 'static>;

/// Real-time WebSocket stream for news events.
pub struct NewsDataStream {
    core: StreamCore,
    symbols: Vec<String>,
    news_handler: Option<NewsHandler>,
}

impl NewsDataStream {
    pub fn new(api_key: &str, secret_key: &str) -> Self {
        Self {
            core: StreamCore::new(api_key, secret_key),
            symbols: Vec::new(),
            news_handler: None,
        }
    }

    /// Create a stream pointed at a custom WebSocket URL (for testing / mocking).
    #[doc(hidden)]
    pub fn new_with_url(api_key: &str, secret_key: &str, url: &str) -> Self {
        let mut stream = Self::new(api_key, secret_key);
        stream.core.url_override = Some(url.to_string());
        stream
    }

    /// Subscribe to news for the given symbols. Use `["*"]` for all symbols.
    pub fn subscribe_news<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(News) + Send + Sync + 'static,
    {
        self.symbols.extend(symbols.into_iter().map(Into::into));
        self.news_handler = Some(Arc::new(handler));
    }

    fn connection(&self) -> DataStreamConnection {
        let sub = SubscribeMsg::subscribe(
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
            self.symbols.clone(),
        );
        let url = format!("{}/v1beta1/news", base_url::MARKET_DATA_STREAM);
        self.core.connection(url, sub, Encoding::Json)
    }

    fn dispatch(&self, event: DataStreamEvent) {
        if let (DataStreamEvent::News(v), Some(h)) = (event, &self.news_handler) {
            h(v);
        }
    }

    shared_stream_methods!();
}
