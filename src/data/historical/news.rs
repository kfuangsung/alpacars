use crate::common::client::{base_url, RestClient};
use crate::common::enums::Sort;
use crate::data::models::{News, NewsSet};
use crate::error::AlpacaError;
use jiff::Timestamp;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct NewsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbols: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_contentless: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
}

#[derive(serde::Deserialize)]
struct NewsResponse {
    news: Option<Vec<News>>,
    next_page_token: Option<String>,
}

/// Async client for the Alpaca News API.
#[derive(Clone)]
pub struct NewsClient {
    client: RestClient,
}

impl NewsClient {
    pub fn new(api_key: Option<&str>, secret_key: Option<&str>) -> Result<Self, AlpacaError> {
        Ok(Self {
            client: RestClient::new(
                api_key.map(str::to_string),
                secret_key.map(str::to_string),
                None,
                base_url::DATA.to_string(),
                "v1beta1".to_string(),
                false,
            )?,
        })
    }

    /// Create a client pointed at a custom base URL (for testing / mocking).
    #[doc(hidden)]
    pub fn new_with_url(
        api_key: &str,
        secret_key: &str,
        base_url: &str,
    ) -> Result<Self, AlpacaError> {
        Ok(Self {
            client: RestClient::new(
                Some(api_key.to_string()),
                Some(secret_key.to_string()),
                None,
                base_url.to_string(),
                "v1beta1".to_string(),
                false,
            )?,
        })
    }

    /// Fetch news articles (auto-paginated).
    pub async fn get_news(&self, req: &NewsRequest) -> Result<NewsSet, AlpacaError> {
        let mut params = req.clone();
        let mut all_news: NewsSet = Vec::new();

        let mut seen = std::collections::HashSet::new();
        loop {
            let page = self.get_news_page(&params).await?;
            all_news.extend(page.data);
            let Some(next) = page.next_page_token else {
                return Ok(all_news);
            };
            if !seen.insert(next.clone()) {
                return Err(AlpacaError::RepeatedCursor);
            }
            params.page_token = Some(next);
        }
    }
    /// Read exactly one page. Resume by setting the request's page_token.
    pub async fn get_news_page(
        &self,
        req: &NewsRequest,
    ) -> Result<super::Page<NewsSet>, AlpacaError> {
        let resp: NewsResponse = self.client.get("/news", Some(req)).await?;
        super::Page::new(
            resp.news.unwrap_or_default(),
            resp.next_page_token,
            req.page_token.as_deref(),
        )
    }
}
