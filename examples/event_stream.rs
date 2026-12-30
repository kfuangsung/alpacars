//! Replay the last week of account activities on paper, then follow new ones for a minute.
//!
//! APCA_API_KEY_ID=<key> APCA_API_SECRET_KEY=<secret> cargo run --example event_stream

use alpacars::common::EventRange;
use alpacars::trading::client::TradingClient;
use futures_util::StreamExt;
use jiff::{SignedDuration, Timestamp};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key = std::env::var("APCA_API_KEY_ID")?;
    let secret = std::env::var("APCA_API_SECRET_KEY")?;
    let client = TradingClient::new(&key, &secret, true)?;

    let week_ago = Timestamp::now() - SignedDuration::from_hours(7 * 24);
    let mut events = client
        .get_account_activity_events(Some(&EventRange::since(week_ago)))
        .await?;
    println!("connected");

    let follow = async {
        while let Some(event) = events.next().await {
            match event {
                Ok(e) => println!(
                    "{} {} {:?} {:?}",
                    e.at, e.activity_type, e.asset, e.net_amount
                ),
                Err(e) => eprintln!("error: {e}"),
            }
        }
        println!("the stream ended");
    };
    if tokio::time::timeout(Duration::from_secs(60), follow)
        .await
        .is_err()
    {
        println!("done");
    }
    Ok(())
}
