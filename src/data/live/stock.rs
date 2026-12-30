use crate::common::client::base_url;
use crate::data::enums::DataFeed;
use crate::data::live::websocket::{
    shared_stream_methods, DataStreamConnection, DataStreamEvent, Encoding, StreamCore,
    SubscribeMsg,
};
use crate::data::models::{Bar, Quote, Trade, TradeCancel, TradeCorrection, TradingStatus};
use std::sync::Arc;

pub type Handler<T> = Arc<dyn Fn(T) + Send + Sync + 'static>;

/// Real-time WebSocket stream for US equity market data.
pub struct StockDataStream {
    core: StreamCore,
    feed: DataFeed,
    // Subscriptions
    trade_syms: Vec<String>,
    quote_syms: Vec<String>,
    bar_syms: Vec<String>,
    updated_bar_syms: Vec<String>,
    daily_bar_syms: Vec<String>,
    status_syms: Vec<String>,
    // Handlers
    trade_handler: Option<Handler<Trade>>,
    quote_handler: Option<Handler<Quote>>,
    bar_handler: Option<Handler<Bar>>,
    updated_bar_handler: Option<Handler<Bar>>,
    daily_bar_handler: Option<Handler<Bar>>,
    trading_status_handler: Option<Handler<TradingStatus>>,
    trade_cancel_handler: Option<Handler<TradeCancel>>,
    trade_correction_handler: Option<Handler<TradeCorrection>>,
}

impl StockDataStream {
    pub fn new(api_key: &str, secret_key: &str, feed: DataFeed) -> Self {
        Self {
            core: StreamCore::new(api_key, secret_key),
            feed,
            trade_syms: Vec::new(),
            quote_syms: Vec::new(),
            bar_syms: Vec::new(),
            updated_bar_syms: Vec::new(),
            daily_bar_syms: Vec::new(),
            status_syms: Vec::new(),
            trade_handler: None,
            quote_handler: None,
            bar_handler: None,
            updated_bar_handler: None,
            daily_bar_handler: None,
            trading_status_handler: None,
            trade_cancel_handler: None,
            trade_correction_handler: None,
        }
    }

    /// Create a stream pointed at a custom WebSocket URL (for testing / mocking).
    #[doc(hidden)]
    pub fn new_with_url(api_key: &str, secret_key: &str, url: &str) -> Self {
        let mut stream = Self::new(api_key, secret_key, DataFeed::Iex);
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

    pub fn subscribe_trading_statuses<F>(
        &mut self,
        symbols: impl IntoIterator<Item = impl Into<String>>,
        handler: F,
    ) where
        F: Fn(TradingStatus) + Send + Sync + 'static,
    {
        self.status_syms.extend(symbols.into_iter().map(Into::into));
        self.trading_status_handler = Some(Arc::new(handler));
    }

    pub fn register_trade_cancels<F>(&mut self, handler: F)
    where
        F: Fn(TradeCancel) + Send + Sync + 'static,
    {
        self.trade_cancel_handler = Some(Arc::new(handler));
    }

    pub fn register_trade_corrections<F>(&mut self, handler: F)
    where
        F: Fn(TradeCorrection) + Send + Sync + 'static,
    {
        self.trade_correction_handler = Some(Arc::new(handler));
    }

    fn ws_url(&self) -> String {
        let path = match self.feed {
            DataFeed::Iex => "v2/iex",
            DataFeed::Sip => "v2/sip",
            DataFeed::DelayedSip => "v2/delayed_sip",
            DataFeed::Otc => "v2/otc",
            DataFeed::Boats => "v1beta1/boats",
            DataFeed::Overnight => "v1beta1/overnight",
            DataFeed::Bruce => "v1beta1/bruce",
            // Not a feed: Alpaca refuses it, which beats silently streaming another one.
            DataFeed::Unknown => "v2/unknown",
        };
        format!("{}/{path}", base_url::MARKET_DATA_STREAM)
    }

    fn connection(&self) -> DataStreamConnection {
        let sub = SubscribeMsg::subscribe(
            self.trade_syms.clone(),
            self.quote_syms.clone(),
            self.bar_syms.clone(),
            self.updated_bar_syms.clone(),
            self.daily_bar_syms.clone(),
            self.status_syms.clone(),
            vec![],
            vec![],
        );
        self.core.connection(self.ws_url(), sub, Encoding::Json)
    }

    fn dispatch(&self, event: DataStreamEvent) {
        match event {
            DataStreamEvent::Trade(v) => call(&self.trade_handler, v),
            DataStreamEvent::Quote(v) => call(&self.quote_handler, v),
            DataStreamEvent::Bar(v) => call(&self.bar_handler, v),
            DataStreamEvent::UpdatedBar(v) => call(&self.updated_bar_handler, v),
            DataStreamEvent::DailyBar(v) => call(&self.daily_bar_handler, v),
            DataStreamEvent::TradingStatus(v) => call(&self.trading_status_handler, v),
            DataStreamEvent::TradeCancel(v) => call(&self.trade_cancel_handler, v),
            DataStreamEvent::TradeCorrection(v) => call(&self.trade_correction_handler, v),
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Alpaca's "Real-time Stock Data" doc: `v2/{sip,iex,delayed_sip}`, but
    /// `v1beta1/{boats,overnight}`. `v1beta1/bruce` is not in the doc yet; the server accepts it.
    #[test]
    fn test_stock_stream_url_per_feed() {
        for (feed, path) in [
            (DataFeed::Sip, "v2/sip"),
            (DataFeed::Iex, "v2/iex"),
            (DataFeed::DelayedSip, "v2/delayed_sip"),
            (DataFeed::Boats, "v1beta1/boats"),
            (DataFeed::Overnight, "v1beta1/overnight"),
            (DataFeed::Bruce, "v1beta1/bruce"),
        ] {
            assert_eq!(
                StockDataStream::new("k", "s", feed).ws_url(),
                format!("wss://stream.data.alpaca.markets/{path}")
            );
        }
    }
}
