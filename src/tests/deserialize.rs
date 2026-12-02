use serde::Deserialize;

use crate::{ContractDelta, Contracts, Dollars, Kalshi, Price};

#[derive(Deserialize)]
struct Fill {
    count: Contracts<Kalshi>,
    delta: ContractDelta<Kalshi>,
    price: Price<Kalshi>,
    fee: Dollars<Kalshi>,
}

const RAW: &str = r#"{ "count": "100.53", "delta": "-1.50", "price": "0.55", "fee": "0.012345" }"#;

fn assert_fill(fill: Fill) {
    assert_eq!(fill.count.hundredths(), 10_053);
    assert_eq!(fill.delta.hundredths(), -150);
    assert_eq!(fill.price.microdollars(), 550_000);
    assert_eq!(fill.fee.microdollars(), 12_345);
}

#[test]
fn from_str_parses_every_unit() {
    assert_fill(serde_json::from_str(RAW).unwrap());
}

#[test]
fn from_reader_parses_every_unit() {
    assert_fill(serde_json::from_reader(RAW.as_bytes()).unwrap());
}

#[test]
fn from_value_parses_every_unit() {
    let value: serde_json::Value = serde_json::from_str(RAW).unwrap();
    assert_fill(serde_json::from_value(value).unwrap());
}

#[test]
fn escaped_string_parses() {
    let raw = r#"{ "count": "100.5\u0033", "delta": "-1.50", "price": "0.55", "fee": "0.012345" }"#;
    assert_fill(serde_json::from_str(raw).unwrap());
}

#[test]
fn json_number_is_rejected() {
    let raw = r#"{ "count": 100.53, "delta": "-1.50", "price": "0.55", "fee": "0.012345" }"#;
    assert!(serde_json::from_str::<Fill>(raw).is_err());
    assert!(serde_json::from_reader::<_, Fill>(raw.as_bytes()).is_err());

    let value: serde_json::Value = serde_json::from_str(raw).unwrap();
    assert!(serde_json::from_value::<Fill>(value).is_err());
}

#[test]
fn wire_error_survives_owned_path() {
    let raw = r#"{ "count": "100.531", "delta": "-1.50", "price": "0.55", "fee": "0.012345" }"#;
    let value: serde_json::Value = serde_json::from_str(raw).unwrap();
    let err = serde_json::from_value::<Fill>(value).err().unwrap();
    assert!(err.to_string().contains("more than 2 decimal places"));
}
