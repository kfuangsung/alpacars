# 🦙 alpacars

> An async-first Rust SDK for the [Alpaca Markets](https://alpaca.markets) API — a Rust equivalent of the official [alpaca-py](https://github.com/alpacahq/alpaca-py) Python SDK.

[![CI](https://github.com/kfuangsung/alpacars/actions/workflows/ci.yml/badge.svg)](https://github.com/kfuangsung/alpacars/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/alpacars.svg)](https://crates.io/crates/alpacars)
[![docs.rs](https://img.shields.io/docsrs/alpacars)](https://docs.rs/alpacars)
[![Rust](https://img.shields.io/badge/rust-1.89%2B-orange?logo=rust)](https://www.rust-lang.org)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#-license)

---

## 📚 Table of Contents

- [About](#about)
- [✨ Features](#-features)
- [📦 Installation](#-installation)
- [🔑 API Keys](#-api-keys)
- [🚀 Usage](#-usage)
  - [Trading API](#trading-api)
    - [Order submission and recovery](#order-submission-and-recovery)
  - [Broker API](#broker-api)
  - [Market Data — Historical](#market-data--historical)
    - [Resumable downloads](#resumable-downloads)
  - [Market Data — Live Streaming](#market-data--live-streaming)
    - [Timing and recovery](#timing-and-recovery)
  - [Event Streams (SSE)](#event-streams-sse)
- [▶️ Examples](#️-examples)
- [🧪 Running Tests](#-running-tests)
- [🗂️ Supported Clients](#️-supported-clients)
- [🤖 MCP Server](#-mcp-server)
- [📝 Changelog](CHANGELOG.md)
- [📄 License](#-license)

---

## About

`alpacars` provides a fully async interface to all Alpaca API products — **Trading**, **Broker**, and **Market Data** (historical + live streaming). Every network call is `async` and returns a `Result<T, AlpacaError>`, making it easy to integrate into any `tokio`-based application.

The design mirrors `alpaca-py` closely so that anyone familiar with the Python SDK can pick up the Rust SDK immediately, while taking full advantage of Rust's **type system**, **ownership model**, and **zero-cost abstractions**.

---

## ✨ Features

| | Feature | Details |
|---|---|---|
| ⚡ | **Async by default** | Built on `tokio` and `reqwest` — no blocking calls |
| 📈 | **Trading API** | Orders (market, limit, stop, bracket, OTO, OCO, trailing-stop, multi-leg, DMA routing), positions, assets, watchlists, options contracts, locates (hard-to-borrow), tokenization |
| 🏦 | **Broker API** | Account management, agreements, documents, ACH/bank transfers, journals, portfolio rebalancing, subscriptions, tokenization, ACATS transfers (Beta) |
| 🪙 | **Tokenization** | Mint tokenized assets and look up requests by Alpaca, client, or issuer ID — on both Trading and Broker |
| 🕰️ | **Historical market data** | US and non-US stocks, crypto, options, event contracts, indices, news, screener (most actives, movers) — bars, quotes and trades auto-paginate |
| 📡 | **Live streaming** | Stocks, crypto, options, and news WebSocket streams, as per-event-type handlers or a `Stream`; opt-in reconnects; JSON and msgpack frames |
| 📬 | **Event streams** | Server-Sent Events as a typed `Stream`, with replay: account activities, corporate actions, and the Broker API's account, transfer, journal, trade, IPO, rebalancer and system events |
| 🔐 | **Three auth modes** | API key headers, OAuth Bearer token, HTTP Basic (Broker) |
| 🔄 | **Retry with exponential backoff** | GET-only retry on HTTP 429 / 504 — wait doubles each attempt (3 s → 6 s → 12 s), capped at 60 s |
| 🔍 | **Structured observability** | `tracing`-instrumented throughout — attach any `tracing-subscriber` to get request logs, retry events, and stream warnings |
| 🧪 | **Paper & live** | Single flag switches between paper trading and live environments |

---

## 📦 Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
alpacars = "0.12"
```

The [unreleased changes](CHANGELOG.md#unreleased) require a source checkout until published.
The source checkout defaults to **Rustls** for HTTPS and secure WebSockets.
Both transports use the same TLS implementation across Linux, macOS and Windows.
Linux builds avoid target OpenSSL headers and libraries, which simplifies ARM64
cross-compilation. The default AWS-LC provider still requires a C toolchain.

HTTPS uses the platform certificate verifier. WebSockets use bundled WebPKI
roots, so a private CA installed on the host may work for HTTPS alone. To keep
the platform TLS backend for both transports, adjust the checkout path and use

```toml
[dependencies]
alpacars = { path = "../alpacars", default-features = false, features = ["native-tls"] }
```

Cargo combines features across dependencies. If both backends appear, inspect
`cargo tree -e features -i native-tls` and `cargo tree -e features -i rustls`.

> **Minimum Rust version:** 1.89 — enforced by a dedicated CI job.

> **Pre-1.0 versioning:** a `0.x` **minor** bump is the breaking-change bump. Check [CHANGELOG.md](CHANGELOG.md) before upgrading across one.

---

## 🔑 API Keys

Set your credentials as environment variables:

```bash
export APCA_API_KEY_ID="your-api-key"
export APCA_API_SECRET_KEY="your-secret-key"
```

> For Broker API, use your Broker API key and secret. For OAuth, pass the token directly to the client constructor.

Obtain API keys from the [Alpaca dashboard](https://app.alpaca.markets). 🖥️

---

## 🚀 Usage

### Trading API

```rust,no_run
use alpacars::trading::client::TradingClient;
use alpacars::trading::enums::{OrderSide, TimeInForce};
use alpacars::trading::requests::OrderRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TradingClient::new("API_KEY", "SECRET_KEY", true)?; // paper = true

    // 💰 Account info
    let account = client.get_account().await?;
    println!("Buying power: {:?}", account.buying_power);

    // 📬 Submit a market order
    let order = client
        .submit_order(&OrderRequest::market("SPY", OrderSide::Buy, "5"))
        .await?;
    println!("Order ID: {}", order.id);

    // 📋 Submit a limit order
    let limit = client
        .submit_order(&OrderRequest::limit(
            "AAPL", OrderSide::Buy, "10", "175.00", TimeInForce::Day,
        ))
        .await?;
    println!("Limit order status: {:?}", limit.status);

    // 📊 List open positions
    let positions = client.get_all_positions().await?;
    println!("Open positions: {}", positions.len());

    // 🗑️ Cancel all open orders
    client.cancel_orders().await?;

    Ok(())
}
```

#### Order submission and recovery

The REST client retries GET requests on HTTP 429 and 504. Writes never follow
redirects or retry automatically. A timeout can still mean the broker accepted
an order before the response was lost.

For recoverable submissions, persist the order and a unique `client_order_id`
before calling `TradingClient::submit_order_once`. This method rejects blank IDs.
The application owns uniqueness across processes. If you get
`AlpacaError::SubmissionUnknown`, cancel the future, or restart with a pending
order, look it up with `get_order_by_client_id`. Reconcile fills, positions and
open orders before deciding whether to submit again. A single 404 cannot rule
out acceptance. The existing `submit_order` keeps its original error handling.

Use `fixed_order_value` to format positive integer units with up to 19 decimal
places. Supply the applicable increment in the same units. The helper rejects
off-grid values without rounding.

```rust
use alpacars::trading::requests::fixed_order_value;

assert_eq!(fixed_order_value(3815, 2, 5).unwrap(), "38.15");
assert!(fixed_order_value(3816, 2, 5).is_err());
```

### Broker API

```rust,no_run
use alpacars::broker::client::BrokerClient;
use alpacars::broker::requests::ListAccountsRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 🏦 Broker API uses HTTP Basic auth
    let client = BrokerClient::new("BROKER_KEY", "BROKER_SECRET", true)?; // sandbox = true

    let accounts = client.list_accounts(Some(&ListAccountsRequest::default())).await?;
    println!("Accounts: {}", accounts.len());

    Ok(())
}
```

### Market Data — Historical

```rust,no_run
use alpacars::data::historical::stock::{StockBarsRequest, StockHistoricalDataClient};
use alpacars::data::historical::crypto::{CryptoBarsRequest, CryptoHistoricalDataClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 📈 Stock bars
    let stock = StockHistoricalDataClient::new(Some("KEY"), Some("SECRET"), false)?;

    let bars = stock
        .get_stock_bars(&StockBarsRequest {
            symbols: vec!["AAPL".to_string(), "TSLA".to_string()],
            ..Default::default()
        })
        .await?;

    for (symbol, sym_bars) in &bars {
        println!("{}: {} bars, latest close = {}",
            symbol, sym_bars.len(),
            sym_bars.last().map(|b| b.close).unwrap_or(0.0));
    }

    // ₿ Crypto bars
    let crypto = CryptoHistoricalDataClient::new(Some("KEY"), Some("SECRET"))?;

    let crypto_bars = crypto
        .get_crypto_bars(&CryptoBarsRequest {
            symbols: vec!["BTC/USD".to_string()],
            ..Default::default()
        })
        .await?;

    println!("BTC/USD bars: {}",
        crypto_bars.get("BTC/USD").map(|b| b.len()).unwrap_or(0));

    Ok(())
}
```

#### Resumable downloads

The convenience methods collect all pages. To bound memory or checkpoint a
download, use `get_stock_bars_page`, `get_stock_trades_page` or `get_stock_quotes_page`.
Start with `None` and pass the returned token unchanged. For `get_news_page`,
put the token in `NewsRequest.page_token`.

```rust,no_run
use alpacars::data::historical::stock::{StockHistoricalDataClient, StockQuotesRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = StockHistoricalDataClient::new(Some("KEY"), Some("SECRET"), false)?;
    let request = StockQuotesRequest {
        symbols: vec!["AAPL".into()],
        start: Some("2025-01-02T15:00:00Z".parse()?),
        end: Some("2025-01-02T16:00:00Z".parse()?),
        limit: Some(1000),
        ..Default::default()
    };
    let page = client.get_stock_quotes_page(&request, None).await?;
    // Store page.data and the next token together before advancing.
    if let Some(token) = page.next_page_token.as_deref() {
        let next = client.get_stock_quotes_page(&request, Some(token)).await?;
        println!("Symbols on page two: {}", next.data.len());
    }
    Ok(())
}
```

Only a missing next token marks completion. An empty page can still have a
successor. Keep time bounds, feed, sort order and other filters fixed when
resuming. Track previously used tokens across checkpoints to detect cycles.

### Market Data — Live Streaming

```rust,no_run
use alpacars::data::live::stock::StockDataStream;
use alpacars::data::enums::DataFeed;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 📡 Connect to live stock stream
    let mut stream = StockDataStream::new("API_KEY", "SECRET_KEY", DataFeed::Iex);

    stream.subscribe_trades(["AAPL", "TSLA"], |trade| {
        println!("🔔 Trade: {} @ ${} x {}", trade.symbol, trade.price, trade.size);
    });

    stream.subscribe_quotes(["AAPL"], |quote| {
        println!("💬 Quote: {} bid={} ask={}", quote.symbol, quote.bid_price, quote.ask_price);
    });

    stream.run().await?; // blocks until stream ends or error

    Ok(())
}
```

Without reconnects, errors Alpaca reports at startup (bad keys, `406 connection limit exceeded`, `409 insufficient subscription`) end `run()` with `AlpacaError::Stream`; later ones go to `on_error`. `stop()` ends a running stream. For async processing, take the events as a `Stream` instead, and opt in to reconnects:

```rust,no_run
use alpacars::data::enums::DataFeed;
use alpacars::data::live::{ConnectionEvent, DataStreamEvent, ReconnectPolicy, StockDataStream};
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = StockDataStream::new("API_KEY", "SECRET_KEY", DataFeed::Iex);
    stream.subscribe_trades(["AAPL"], |_| {}); // the handler is unused with into_stream
    let mut events = stream
        .with_reconnect(ReconnectPolicy::default()) // 1s, 2s, 4s, … up to 60s
        .into_stream();

    while let Some(event) = events.next().await {
        match event? {
            DataStreamEvent::Trade(trade) => println!("{} @ {}", trade.symbol, trade.price),
            DataStreamEvent::Connection(ConnectionEvent::Reconnected { .. }) => {
                // backfill the gap from the historical API
            }
            _ => {}
        }
    }
    Ok(())
}
```

`OptionDataStream` uses the free `indicative` feed unless given `.with_feed(OptionsFeed::Opra)`, and speaks msgpack, the only encoding Alpaca's option stream accepts.

Real-time trade updates (fills, order status changes):

```rust,no_run
use alpacars::trading::stream::TradingStream;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TradingStream::new("API_KEY", "SECRET_KEY", true); // paper

    stream.subscribe_trade_updates(|update| {
        println!("⚡ Event: {:?}", update.event);
    });

    stream.run().await?;

    Ok(())
}
```

#### Timing and recovery

Use `next_timed()` in place of `next()` to read each data event with its
receipt time. Events decoded from the same WebSocket message share a receipt.
Lifecycle events have no receipt. The wall clock and monotonic instant measure
when the SDK read the assembled message, independently of the exchange timestamp.

```rust,no_run
use alpacars::data::live::{ReconnectPolicy, StockDataStream};
use std::num::NonZeroUsize;

async fn consume(stream: StockDataStream) -> Result<(), alpacars::AlpacaError> {
    let mut events = stream
        .with_event_capacity(NonZeroUsize::new(512).unwrap())
        .with_reconnect(ReconnectPolicy { max_attempts: Some(5), ..Default::default() })
        .into_stream();
    while let Some(item) = events.next_timed().await {
        let (_event, receipt) = item?;
        if let Some(time) = receipt {
            println!("Elapsed since receipt: {:?}", time.monotonic.elapsed());
        }
        // Process the event here.
    }
    Ok(())
}
```

Both data streams and `TradingStream` accept `with_monitor`. The callback runs
on the socket task. Keep it nonblocking and avoid logging private trading frames.
`common::monitor::StreamNotice::Frame` borrows the raw message before decoding.
A full data queue reports `Backpressure` and pauses reads, which can delay
heartbeats. Track any drops in your own queues separately.

`with_reconnect` retries transient startup failures and restores subscriptions
after disconnects. The default policy retries indefinitely when enabled.
`Ready` confirms the subscription. After a gap or decode failure, backfill and
deduplicate market data or reconcile orders with the REST API before relying on
the stream again. Monitor each task's exit independently and use `stop()` for
callback streams on shutdown. Quiet news or fill streams have no implicit
inactivity timeout.

### Event Streams (SSE)

Account activities, corporate actions and the Broker API's events come as a `Stream` that can replay the past before going live:

```rust,no_run
use alpacars::common::EventRange;
use alpacars::trading::client::TradingClient;
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = TradingClient::new("API_KEY", "SECRET_KEY", true)?; // paper

    // `None` streams live events only.
    let range = EventRange::since("2026-12-01".parse::<jiff::civil::Date>()?);
    let mut events = client.get_account_activity_events(Some(&range)).await?;

    while let Some(event) = events.next().await {
        match event {
            Ok(event) => println!("{} {:?}", event.activity_type, event.net_amount),
            Err(e) => eprintln!("{e}"), // the stream goes on until it returns `None`
        }
    }
    Ok(())
}
```

An event stream does not reconnect: when it ends, resume with `EventRange::after(event_id)`.

---

## ▶️ Examples

Five runnable examples are in `examples/`. Set your credentials, then:

```bash
# 📈 Stock trading — orders, positions, historical data
APCA_API_KEY_ID=<key> APCA_API_SECRET_KEY=<secret> cargo run --example stocks_trading_basic

# ₿ Crypto trading — BTC/USD orders, positions, crypto data
APCA_API_KEY_ID=<key> APCA_API_SECRET_KEY=<secret> cargo run --example crypto_trading_basic

# 🎯 Options trading — contract discovery, orders, exercise, snapshots
APCA_API_KEY_ID=<key> APCA_API_SECRET_KEY=<secret> cargo run --example options_trading_basic

# 🦋 Multi-leg options — straddle and iron condor
APCA_API_KEY_ID=<key> APCA_API_SECRET_KEY=<secret> cargo run --example options_trading_mleg

# 📬 Event stream — replay a week of account activities, then follow live
APCA_API_KEY_ID=<key> APCA_API_SECRET_KEY=<secret> cargo run --example event_stream
```

---

## 🧪 Running Tests

The tests use local HTTP and WebSocket servers. No Alpaca credentials are required.

```bash
cargo test --locked
cargo test --locked --no-default-features --features native-tls
```

CI tests both TLS backends on Linux (x86-64 and ARM64), macOS and Windows.
It also cross-links ARM64 tests with Rustls, repeats socket recovery tests,
and checks formatting, Clippy, docs, packaging, dependencies and public API
compatibility. See [CLAUDE.md](CLAUDE.md#reproducing-ci-locally) for local commands.

---

## 🗂️ Supported Clients

| Client | Domain | Description |
|---|---|---|
| 📊 `TradingClient` | Trading | Orders, positions, assets, watchlists, options, locates, tokenization, corporate actions |
| 🔔 `TradingStream` | Trading | Real-time trade updates via WebSocket |
| 🏦 `BrokerClient` | Broker | Account management, agreements, funding, journals, rebalancing, tokenization, ACATS (Beta) |
| 📈 `StockHistoricalDataClient` | Data | Bars, quotes, trades, snapshots (auto-paginated) |
| 🌍 `GlobalStockHistoricalDataClient` | Data | Stocks on non-US exchanges: bars, quotes, trades, snapshots |
| ₿ `CryptoHistoricalDataClient` | Data | Bars, quotes, trades, orderbook, snapshots |
| 🎯 `OptionHistoricalDataClient` | Data | Bars, trades, quotes, snapshots, option chains |
| 🔮 `EventContractHistoricalDataClient` | Data | Event contract series, events, contracts; bars, quotes, trades, snapshots |
| 📉 `IndexHistoricalDataClient` | Data | Index bars and values, historical and latest (beta at Alpaca) |
| 📰 `NewsClient` | Data | News articles with optional full content |
| 🔍 `ScreenerClient` | Data | Most actives, market movers |
| 🏢 `CorporateActionsClient` | Data | Splits, dividends, spin-offs, and an event stream of changes |
| 📡 `StockDataStream` | Streaming | Real-time stock trades, quotes, bars, statuses |
| 📡 `CryptoDataStream` | Streaming | Real-time crypto trades, quotes, bars, orderbooks |
| 📡 `OptionDataStream` | Streaming | Real-time options trades and quotes |
| 📡 `NewsDataStream` | Streaming | Real-time news events |

---

## 🤖 MCP Server

[**alpacars-mcp**](https://github.com/kfuangsung/alpacars-mcp) is a [Model Context Protocol](https://modelcontextprotocol.io) server built on `alpacars`. It lets Claude and other MCP clients read your Alpaca account and market data, and place orders. It runs locally over stdio, uses paper trading by default (live trading needs an explicit `--live`), and has a `--read-only` mode that removes every tool that places, changes or cancels orders. Installation and client setup are covered in its [README](https://github.com/kfuangsung/alpacars-mcp#readme).

---

## ⚠️ Disclaimer

**PLEASE READ CAREFULLY BEFORE USE.**

`alpacars` is an **independent, unofficial, community-maintained** Rust SDK. It is not affiliated with, endorsed by, sponsored by, or in any way officially connected to [Alpaca Markets](https://alpaca.markets) or any of its subsidiaries. All trademarks, service marks, and brand names are the property of their respective owners.

### No Financial Advice

Nothing in this software, its documentation, or its source code constitutes financial, investment, legal, or tax advice. This library is provided for **educational and informational purposes only**. Any trading strategies or examples shown are purely illustrative and do not represent a recommendation to trade any particular instrument or strategy.

### Risk Warning

Trading financial instruments — including equities, options, cryptocurrencies, and other derivatives — involves **substantial risk of loss** and is not appropriate for all investors. Automated trading systems can malfunction, execute unintended orders, or behave unexpectedly under real market conditions.

**You may lose some or all of your invested capital. Past performance is not indicative of future results.**

### No Warranty or Liability

This software is provided **"as is"**, without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, or non-infringement. In no event shall the authors or contributors be liable for any direct, indirect, incidental, special, exemplary, or consequential damages (including but not limited to loss of profits, loss of data, missed trades, or financial loss) arising out of or in connection with the use of this software, even if advised of the possibility of such damages.

### Your Responsibility

By using this software you acknowledge that:

- You are solely responsible for all trading decisions and their outcomes.
- You have read and agree to [Alpaca's Terms of Service](https://alpaca.markets/terms) and all applicable regulations in your jurisdiction.
- You will **paper-trade thoroughly** and validate all behaviour before deploying with real capital.
- Automated trading may be subject to regulatory requirements in your country — it is your responsibility to ensure compliance.

---

## 📄 License

Licensed under either of

- [Apache License, Version 2.0](LICENSE-APACHE)
- [MIT license](LICENSE-MIT)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
