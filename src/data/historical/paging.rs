//! Shared by the event contract and index clients, whose responses all have one shape: a map
//! keyed by symbol under a single key.

use crate::common::client::{RestClient, DATA_V2_MAX_LIMIT};
use crate::data::models::{with_symbols, SetSymbol};
use crate::error::AlpacaError;
use serde::{de::DeserializeOwned, Deserialize, Serialize, Serializer};
use std::collections::HashMap;

#[derive(Serialize)]
struct Paged<'a, R> {
    #[serde(flatten)]
    request: &'a R,
    #[serde(skip_serializing_if = "Option::is_none")]
    page_token: Option<String>,
}

#[derive(Deserialize)]
struct BySymbol<T> {
    #[serde(
        rename = "bars",
        alias = "quotes",
        alias = "trades",
        alias = "values",
        alias = "snapshots"
    )]
    items: HashMap<String, T>,
    next_page_token: Option<String>,
}

/// Fetches every page of a historical endpoint.
pub(super) async fn get_all<T>(
    client: &RestClient,
    path: &str,
    request: &impl Serialize,
) -> Result<HashMap<String, Vec<T>>, AlpacaError>
where
    T: DeserializeOwned + SetSymbol,
{
    let mut params = Paged {
        request,
        page_token: None,
    };
    let mut result: HashMap<String, Vec<T>> = HashMap::new();
    loop {
        let page: BySymbol<Vec<T>> = client.get(path, Some(&params)).await?;
        for (symbol, items) in page.items {
            result.entry(symbol).or_default().extend(items);
        }
        match page.next_page_token {
            Some(token) if !token.is_empty() => params.page_token = Some(token),
            _ => return Ok(with_symbols(result)),
        }
    }
}

/// Fetches an endpoint that returns one item per symbol.
pub(super) async fn get_latest<T>(
    client: &RestClient,
    path: &str,
    request: &impl Serialize,
) -> Result<HashMap<String, T>, AlpacaError>
where
    T: DeserializeOwned + SetSymbol,
{
    let resp: BySymbol<T> = client.get(path, Some(request)).await?;
    Ok(with_symbols(resp.items))
}

/// Serializes an unset page size as the largest allowed, so a range takes the fewest requests.
pub(super) fn limit_or_max<S: Serializer>(limit: &Option<u32>, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_u32(limit.unwrap_or(DATA_V2_MAX_LIMIT))
}
