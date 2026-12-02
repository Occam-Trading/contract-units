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

`checked_add` and `checked_sub` take `Self`. `Contracts<Kalshi> - Contracts<Polymarket>` does not compile, which keeps a Kalshi order quantity from being passed where a Polymarket one is required. The stored numbers are still both hundredths, so cross-venue exposure is that integer difference. A fill is a `ContractDelta`, and `apply_delta` accepts a delta from the other venue. The position that comes back keeps its own venue.

```rust
use contract_units::{ContractDelta, Contracts, Kalshi, Polymarket};

fn net() -> Result<(i64, Option<Contracts<Kalshi>>), contract_units::WireError> {
    let kalshi = Contracts::<Kalshi>::from_wire("10.00")?;
    let polymarket = Contracts::<Polymarket>::from_wire("2.50")?;

    // 1000 hundredths minus 250. The venue tag is not part of the number.
    let net_hundredths = i64::from(kalshi.hundredths()) - i64::from(polymarket.hundredths());

    // Polymarket sell applied to the Kalshi position. The result stays Kalshi.
    let sold_on_polymarket = ContractDelta::<Polymarket>::from_wire("-2.50")?;
    let still_kalshi = kalshi.apply_delta(sold_on_polymarket);

    Ok((net_hundredths, still_kalshi))
}
```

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
