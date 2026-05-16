# Stock Tracker

A Rust command-line tool that fetches real-time stock prices and recent news for a curated list of dividend-focused stock symbols using the Yahoo Finance API.

## Tracked Symbols

TGT, MDT, JNJ, KO, PG, MO, VZ, ABBV, O, T

## Tech Stack

- Rust (Edition 2024)
- `tokio` — async runtime
- `reqwest` — HTTP client
- `serde` / `serde_json` — JSON deserialization
- `chrono` — timestamp formatting

## Build & Run

```bash
cargo build --release
cargo run
```

Or run the debug build:

```bash
cargo run
```

## Output

For each symbol the tool displays:

- Current market price
- Previous close price
- Price change and percentage change
- Exchange name and currency
- Recent news headlines with publisher and link
