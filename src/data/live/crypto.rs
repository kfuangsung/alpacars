use crate::common::client::base_url;
use crate::data::live::websocket::{
    shared_stream_methods, DataStreamConnection, DataStreamEvent, Encoding, StreamCore,
    SubscribeMsg,
};
use crate::data::models::{Bar, Orderbook, Quote, Trade};
use std::sync::Arc;

pub type Handler<T> = Arc<dyn Fn(T) + Send + Sync + 'static>;

/// Real-time WebSocket stream for cryptocurrency market data.
pub struct CryptoDataStream {
    core: StreamCore,
    trade_syms: Vec<String>,
    quote_syms: Vec<String>,
    bar_syms: Vec<String>,
    updated_bar_syms: Vec<String>,
    daily_bar_syms: Vec<String>,
    orderbook_syms: Vec<String>,
    trade_handler: Option<Handler<Trade>>,
    quote_handler: Option<Handler<Quote>>,
    bar_handler: Option<Handler<Bar>>,
    updated_bar_handler: Option<Handler<Bar>>,
    daily_bar_handler: Option<Handler<Bar>>,
    orderbook_handler: Option<Handler<Orderbook>>,
}

impl CryptoDataStream {
    pub fn new(api_key: &str, secret_key: &str) -> Self {
        Self {
            core: StreamCore::new(api_key, secret_key),
            trade_syms: Vec::new(),
            quote_syms: Vec::new(),
            bar_syms: Vec::new(),
            updated_bar_syms: Vec::new(),
            daily_bar_syms: Vec::new(),
            orderbook_syms: Vec::new(),
            trade_handler: None,
            quote_handler: None,
            bar_handler: None,
            updated_bar_handler: None,
            daily_bar_handler: None,
            orderbook_handler: None,
        }
    }

    /// Create a stream pointed at a custom WebSocket URL (for testing / mocking).
    #[doc(hidden)]
    pub fn new_with_url(api_key: &str, secret_key: &str, url: &str) -> Self {
        let mut stream = Self::new(api_key, secret_key);
        stream.core.url_override = Some(url.to_string());
        stream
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

    pub fn subscribe_bars<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(Bar) + Send + Sync + 'static,
    {
        self.bar_syms.extend(symbols.into_iter().map(Into::into));
        self.bar_handler = Some(Arc::new(handler));
    }

    pub fn subscribe_updated_bars<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(Bar) + Send + Sync + 'static,
    {
        self.updated_bar_syms
            .extend(symbols.into_iter().map(Into::into));
        self.updated_bar_handler = Some(Arc::new(handler));
    }

    pub fn subscribe_daily_bars<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(Bar) + Send + Sync + 'static,
    {
        self.daily_bar_syms
            .extend(symbols.into_iter().map(Into::into));
        self.daily_bar_handler = Some(Arc::new(handler));
    }

    pub fn subscribe_orderbooks<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(Orderbook) + Send + Sync + 'static,
    {
        self.orderbook_syms
            .extend(symbols.into_iter().map(Into::into));
        self.orderbook_handler = Some(Arc::new(handler));
    }

    fn connection(&self) -> DataStreamConnection {
        let sub = SubscribeMsg::subscribe(
            self.trade_syms.clone(),
            self.quote_syms.clone(),
            self.bar_syms.clone(),
            self.updated_bar_syms.clone(),
            self.daily_bar_syms.clone(),
            vec![],
            self.orderbook_syms.clone(),
            vec![],
        );
        let url = format!("{}/v1beta3/crypto/us", base_url::MARKET_DATA_STREAM);
        self.core.connection(url, sub, Encoding::Json)
    }

    fn dispatch(&self, event: DataStreamEvent) {
        match event {
            DataStreamEvent::Trade(v) => call(&self.trade_handler, v),
            DataStreamEvent::Quote(v) => call(&self.quote_handler, v),
            DataStreamEvent::Bar(v) => call(&self.bar_handler, v),
            DataStreamEvent::UpdatedBar(v) => call(&self.updated_bar_handler, v),
            DataStreamEvent::DailyBar(v) => call(&self.daily_bar_handler, v),
            DataStreamEvent::Orderbook(v) => call(&self.orderbook_handler, v),
            _ => {}
        }
    }

    shared_stream_methods!();
}

fn call<T>(handler: &Option<Handler<T>>, value: T) {
    if let Some(h) = handler {
        h(value);
    }
}
