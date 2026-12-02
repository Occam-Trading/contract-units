# contract-units

Fixed-point prices, contract quantities, and dollar amounts for prediction-market venues. Values are integer newtypes. Decimal strings are parsed at the boundary and never pass through `f64`.

The crate is used at Occam Trading for market-data ingest and order entry. Rust 1.85 or newer. Licensed under MIT.

## Storage

The venue parameter selects the decimal string. It is not stored, and it does not change the unit. `Contracts<Kalshi>` and `Contracts<Polymarket>` are different types, so a Kalshi quantity does not type-check on a Polymarket order path. Both are hundredths of a contract.

| Type | Stored as | Wire, Kalshi and Polymarket |
| --- | --- | --- |
| `Contracts<E>` | `u64` hundredths of a contract | Exactly 2 decimal places. No leading minus. `"1.5"` is written back as `"1.50"`. |
| `ContractDelta<E>` | `i64` hundredths of a contract | Same 2 places, sign allowed. Inbound only: there is no `to_wire` and no `Serialize`. |
| `Price<E>` | `u64` microdollars (1 dollar = 1,000,000) | Exactly 4 decimal places. `"0.55"` is written back as `"0.5500"`. |
| `Dollars<E>` | `i64` microdollars | At most 6 decimal places. Output keeps only the digits the value needs. |

One dollar is `1_000_000` microdollars. One cent is `10_000`. One contract is `100` hundredths. Kalshi and Polymarket declare the same widths today. A later venue with a different width is a new `Exchange` impl, not a new storage type.

`Dollars` is one type for fees and notionals. `"0.012345"` stays six places. `"1.250000"` is written `"1.25"`. The sign is the caller's convention.

## What is rejected

Parsing and arithmetic fail closed. Nothing is rounded to make a value fit.

- A string with too many fractional digits, an exponent, a leading `+`, or surrounding whitespace returns `WireError`. Trailing zeros count: `"1.500"` is three places.
- `Contracts` and `Price` reject a leading minus. `Dollars` and `ContractDelta` accept one.
- `Price::to_wire` returns `WireError::Inexact` when the price is finer than the venue tick. On Kalshi and Polymarket that tick is `$0.0001` (100 microdollars). `Price::from_num` can build such a value. An order path should use `from_wire`, `from_cents`, or `from_dollars`.
- `checked_add`, `checked_sub`, and `Dollars::add` return `None` on overflow. They do not wrap.
- `Contracts::apply_delta` returns `None` when the position would go negative. It does not floor at zero. The delta's venue does not have to match the position's venue, because both sides are hundredths. The result keeps the position's venue.
- `Contracts::whole` and `Price::cents` truncate toward zero.
- A price is not clamped to `$0`–`$1`. `Price::complement` returns `None` above one dollar. The market's band and tick are the caller's check.
- With serde enabled, a field must be a JSON string. A JSON number is rejected, so a float cannot arrive through `serde_json`.

## Example

Compare a Kalshi fill against a Polymarket fill:

```rust
use contract_units::{Contracts, Kalshi, Polymarket};
use serde::Deserialize;

#[derive(Deserialize)]
struct KalshiFill {
    count: Contracts<Kalshi>,
}

#[derive(Deserialize)]
struct PolymarketFill {
    size: Contracts<Polymarket>,
}

fn main() -> Result<(), serde_json::Error> {
    let kalshi_example = r#"{ "count": "100.53" }"#; // Example fill message over the wire.
    let poly_example = r#"{ "size": "96.33" }"#; // Example fill message over the wire.
    
    let kalshi: KalshiFill = serde_json::from_str(kalshi_example)?;
    let poly: PolymarketFill = serde_json::from_str(poly_example)?;

    let k = kalshi.count.hundredths(); // 1250
    let p = poly.size.hundredths(); // 800

    println!("Kalshi filled more: {}", k > p); // true
    println!("Difference: {} hundredths", k.abs_diff(p)); // 450, i.e. 4.50 contracts

    Ok(())
}
```

Requires the `kalshi` and `polymarket` features, plus `serde` and `serde_json` in your own crate.

## Install

```toml
[dependencies]
contract-units = { version = "1.0.0", features = ["kalshi", "polymarket"] }
```

Venue types and `from_wire` / `to_wire` are always available. The `kalshi` and `polymarket` features turn on `Serialize` and `Deserialize`. Either feature compiles those impls for every venue.

| Feature | Effect |
| --- | --- |
| `kalshi` | serde for the unit types |
| `polymarket` | serde for the unit types |

Novig is not in this release. Adding it is an `Exchange` implementation with its own three wire widths.
