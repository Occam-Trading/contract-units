use crate::{ContractDelta, Contracts, Dollars, Polymarket, Price, WireError};

#[test]
fn polymarket_contracts_are_fixed_at_two_decimals() {
    let count = Contracts::<Polymarket>::from_wire("1.5").unwrap();
    assert_eq!(count.hundredths(), 150);
    assert_eq!(count.to_wire().unwrap(), "1.50");

    let whole = Contracts::<Polymarket>::from_whole(2).unwrap();
    assert_eq!(whole.to_wire().unwrap(), "2.00");

    assert!(Contracts::<Polymarket>::from_wire("1.501").is_err());
    assert!(Contracts::<Polymarket>::from_wire("-1.00").is_err());
}

#[test]
fn contract_deltas_deserialize_and_apply_across_venues() {
    let sold = ContractDelta::<Polymarket>::from_wire("-1.5").unwrap();
    assert_eq!(sold.hundredths(), -150);
    assert!(ContractDelta::<Polymarket>::from_wire("-1.501").is_err());

    struct Other;
    let position = Contracts::<Polymarket>::from_hundredths(200);
    let other = ContractDelta::<Other>::from_hundredths(-50);
    assert_eq!(position.apply_delta(other).unwrap().hundredths(), 150);
    assert_eq!(position.apply_delta(sold).unwrap().hundredths(), 50);
}

#[test]
fn polymarket_prices_are_fixed_at_four_decimals() {
    let price = Price::<Polymarket>::from_wire("0.55").unwrap();
    assert_eq!(price.microdollars(), 550_000);
    assert_eq!(price.to_wire().unwrap(), "0.5500");

    let exact = Price::<Polymarket>::from_wire("0.5500").unwrap();
    assert_eq!(exact, price);

    assert!(Price::<Polymarket>::from_wire("0.55001").is_err());
    assert!(Price::<Polymarket>::from_wire("-0.1000").is_err());
}

#[test]
fn polymarket_dollars_keep_up_to_six_decimals() {
    let notional = Dollars::<Polymarket>::from_wire("1.25").unwrap();
    assert_eq!(notional.microdollars(), 1_250_000);
    assert_eq!(notional.to_wire().unwrap(), "1.25");

    let padded = Dollars::<Polymarket>::from_wire("1.250000").unwrap();
    assert_eq!(padded, notional);

    let fee = Dollars::<Polymarket>::from_wire("0.012345").unwrap();
    assert_eq!(fee.microdollars(), 12_345);
    assert_eq!(fee.to_wire().unwrap(), "0.012345");

    let whole = Dollars::<Polymarket>::from_wire("2").unwrap();
    assert_eq!(whole.to_wire().unwrap(), "2");

    let loss = Dollars::<Polymarket>::from_wire("-0.5").unwrap();
    assert_eq!(loss.microdollars(), -500_000);
    assert_eq!(loss.to_wire().unwrap(), "-0.5");

    assert!(Dollars::<Polymarket>::from_wire("0.0000001").is_err());
}

#[test]
fn sub_wire_price_cannot_be_emitted() {
    let price = Price::<Polymarket>::from_num(1);
    assert_eq!(price.to_wire(), Err(WireError::Inexact));
}
