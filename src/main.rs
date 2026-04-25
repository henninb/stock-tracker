use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;

const SYMBOLS: &[&str] = &[
    "TGT",  // Target
    "MDT",  // Medtronic
    "JNJ",  // Johnson & Johnson
    "KO",   // Coca-Cola
    "PG",   // Procter & Gamble
    "MO",   // Altria
    "VZ",   // Verizon
    "ABBV", // AbbVie
    "O",    // Realty Income
    "T",    // AT&T
];

// --- Yahoo Finance chart types ---

#[derive(Deserialize, Debug)]
struct ChartResponse {
    chart: ChartOuter,
}

#[derive(Deserialize, Debug)]
struct ChartOuter {
    result: Option<Vec<ChartResult>>,
}

#[derive(Deserialize, Debug)]
struct ChartResult {
    meta: ChartMeta,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct ChartMeta {
    #[allow(dead_code)]
    symbol: String,
    regular_market_price: Option<f64>,
    previous_close: Option<f64>,
    currency: Option<String>,
    exchange_name: Option<String>,
}

// --- Yahoo Finance news/search types ---

#[derive(Deserialize, Debug)]
struct SearchResponse {
    news: Option<Vec<NewsItem>>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct NewsItem {
    title: String,
    publisher: Option<String>,
    link: Option<String>,
    provider_publish_time: Option<i64>,
}

struct StockInfo {
    price: f64,
    prev_close: f64,
    currency: String,
    exchange: String,
}

async fn fetch_quote(client: &Client, symbol: &str) -> Result<StockInfo, Box<dyn std::error::Error>> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval=1d&range=1d",
        symbol
    );

    let resp: ChartResponse = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await?
        .json()
        .await?;

    let result = resp
        .chart
        .result
        .and_then(|mut v| if v.is_empty() { None } else { Some(v.remove(0)) })
        .ok_or(format!("No chart data for {symbol}"))?;

    let meta = result.meta;
    Ok(StockInfo {
        price: meta.regular_market_price.unwrap_or(0.0),
        prev_close: meta.previous_close.unwrap_or(0.0),
        currency: meta.currency.unwrap_or_else(|| "USD".into()),
        exchange: meta.exchange_name.unwrap_or_default(),
    })
}

async fn fetch_news(client: &Client, symbol: &str) -> Result<Vec<NewsItem>, Box<dyn std::error::Error>> {
    let url = format!(
        "https://query2.finance.yahoo.com/v1/finance/search?q={}&newsCount=5&enableFuzzyQuery=false",
        symbol
    );

    let resp: SearchResponse = client
        .get(&url)
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await?
        .json()
        .await?;

    Ok(resp.news.unwrap_or_default())
}

fn format_change(price: f64, prev: f64) -> String {
    if prev == 0.0 {
        return "N/A".into();
    }
    let change = price - prev;
    let pct = change / prev * 100.0;
    let sign = if change >= 0.0 { "+" } else { "" };
    format!("{sign}{change:.2} ({sign}{pct:.2}%)")
}

fn format_timestamp(ts: i64) -> String {
    DateTime::<Utc>::from_timestamp(ts, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|| "unknown".into())
}

#[tokio::main]
async fn main() {
    let client = Client::new();

    println!("=== Stock Tracker — Dividend Stocks ===\n");

    for symbol in SYMBOLS {
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("  {symbol}");

        match fetch_quote(&client, symbol).await {
            Ok(info) => {
                println!("  Price    : {:.2} {}", info.price, info.currency);
                println!("  Change   : {}", format_change(info.price, info.prev_close));
                println!("  Exchange : {}", info.exchange);
            }
            Err(e) => println!("  [quote error] {e}"),
        }

        println!("  News:");
        match fetch_news(&client, symbol).await {
            Ok(articles) if articles.is_empty() => println!("    (no news found)"),
            Ok(articles) => {
                for article in articles {
                    let when = article
                        .provider_publish_time
                        .map(format_timestamp)
                        .unwrap_or_default();
                    let publisher = article.publisher.as_deref().unwrap_or("Unknown");
                    println!("    • [{}] {} — {}", when, article.title, publisher);
                    if let Some(link) = &article.link {
                        println!("      {link}");
                    }
                }
            }
            Err(e) => println!("    [news error] {e}"),
        }

        println!();
    }
}
