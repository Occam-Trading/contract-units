# contract-units — fixed-point units for event contracts
 
## Purpose
 
contract-units is a Rust library of strongly typed, fixed-point units for event contracts: prices, contract quantities, and the arithmetic between them. It was extracted from the systems we run in production at Flux Technologies, where it sits under both our Kalshi market-data ingestion and our execution stack. A few of its design goals are:
 
**Exact arithmetic, no floats:** every unit is a newtype over a fixed-point integer. A price is never an `f64`, a contract count is never a `String`, and you can't add a price to a quantity by accident. Rounding only happens where you ask for it, so P&L and position math reconcile exactly instead of drifting.
 
**One canonical type, many wire formats:** each exchange encodes the same concepts differently: strings or numbers, cents or dollars, different tick sizes. contract-units keeps one canonical type per unit (e.g. `Contracts`) with the same methods everywhere, and each venue gets its own wire type (e.g. `KalshiContractCount`) that owns serialization and converts into the canonical one. Your strategy code depends on the canonical types and doesn't care which venue a number came from.
 
**Parse at the boundary:** wire types implement `serde` directly, so malformed or out-of-range values are rejected during deserialization, not three function calls later. Once a value is inside your system it is valid by construction.
 
## Motivating example
 
The snippet below deserializes a batch of Kalshi fills and sums the total filled quantity. Kalshi sends quantities as strings, and those strings are parsed and validated exactly once, at the serde boundary. Everything after that is integer math on a canonical type.
 
```rust
use contract_units::{kalshi::ContractCountKalshi, Contracts};
use serde::Deserialize;
 
#[derive(Deserialize)]
struct Fill {
    ticker: String,
    // Parsed and validated here; never handled as a raw string again.
    count: ContractCountKalshi,
}
 
fn total_filled(raw: &str) -> Result<Contracts, serde_json::Error> {
    let fills: Vec<Fill> = serde_json::from_str(raw)?;
    Ok(fills.into_iter().map(|f| Contracts::from(f.count)).sum())
}
```
 
As more venues land, the same function shape works across them: a Polymarket fill and a Kalshi fill both convert into `Contracts`, so cross-venue exposure is a plain sum rather than a units-conversion exercise.
 
## Installation
 
```toml
[dependencies]
contract-units = { version = "0.0.1", features = ["kalshi"] }
```
 
| Feature      | Venue                          | Status    |
|--------------|--------------------------------|-----------|
| `kalshi`     | Kalshi                         | Available |
| `polymarket` | Polymarket                     | Planned   |
| `novig`      | Novig                          | Planned   |
| `ibkr`       | Interactive Brokers (ForecastEx event contracts) | Planned   |
 
## Status
 
This is an early release. The canonical `Contracts` type and Kalshi's wire format are in place; prices and additional venues are in progress. The canonical types are designed to stay stable across venues, so expect additions rather than breaking changes, however, nothing is guaranteed before the official v1.0 release.
