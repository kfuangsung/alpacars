pub mod corporate_actions;
pub mod crypto;
pub mod event_contract;
pub mod global_stock;
pub mod index;
pub mod news;
pub mod option;
mod paging;
pub mod screener;
pub mod stock;

pub use corporate_actions::CorporateActionsClient;
pub use crypto::CryptoHistoricalDataClient;
pub use event_contract::EventContractHistoricalDataClient;
pub use global_stock::GlobalStockHistoricalDataClient;
pub use index::IndexHistoricalDataClient;
pub use news::NewsClient;
pub use option::OptionHistoricalDataClient;
pub use screener::ScreenerClient;
pub use stock::StockHistoricalDataClient;

/// A single response. Commit the data before persisting the opaque continuation token.
#[derive(Debug)]
pub struct Page<T> {
    pub data: T,
    pub next_page_token: Option<String>,
}

impl<T> Page<T> {
    fn new(
        data: T,
        next: Option<String>,
        current: Option<&str>,
    ) -> Result<Self, crate::AlpacaError> {
        let next_page_token = next.filter(|t| !t.is_empty());
        if next_page_token.is_some() && next_page_token.as_deref() == current {
            return Err(crate::AlpacaError::RepeatedCursor);
        }
        Ok(Self {
            data,
            next_page_token,
        })
    }
}
