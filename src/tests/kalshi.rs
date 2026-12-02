use crate::{ContractDelta, Contracts, Dollars, Kalshi, Price, WireError};

#[test]
fn kalshi_contracts_are_fixed_at_two_decimals() {
    let count = Contracts::<Kalshi>::from_wire("1.5").unwrap();
    assert_eq!(count.hundredths(), 150);
    assert_eq!(count.to_wire().unwrap(), "1.50");

    let whole = Contracts::<Kalshi>::from_whole(2).unwrap();
    assert_eq!(whole.to_wire().unwrap(), "2.00");

    assert!(Contracts::<Kalshi>::from_wire("1.501").is_err());
    assert!(Contracts::<Kalshi>::from_wire("-1.00").is_err());
}

#[test]
fn contract_deltas_deserialize_and_apply_across_venues() {
    let sold = ContractDelta::<Kalshi>::from_wire("-1.5").unwrap();
    assert_eq!(sold.hundredths(), -150);
    assert!(ContractDelta::<Kalshi>::from_wire("-1.501").is_err());

    struct Other;
    let position = Contracts::<Kalshi>::from_hundredths(200);
    let other = ContractDelta::<Other>::from_hundredths(-50);
    assert_eq!(position.apply_delta(other).unwrap().hundredths(), 150);
    assert_eq!(position.apply_delta(sold).unwrap().hundredths(), 50);
}

#[test]
fn kalshi_prices_are_fixed_at_four_decimals() {
    let price = Price::<Kalshi>::from_wire("0.55").unwrap();
    assert_eq!(price.microdollars(), 550_000);
    assert_eq!(price.to_wire().unwrap(), "0.5500");

    let exact = Price::<Kalshi>::from_wire("0.5500").unwrap();
    assert_eq!(exact, price);

    assert!(Price::<Kalshi>::from_wire("0.55001").is_err());
    assert!(Price::<Kalshi>::from_wire("-0.1000").is_err());
}

#[test]
fn kalshi_dollars_keep_up_to_six_decimals() {
    let notional = Dollars::<Kalshi>::from_wire("1.25").unwrap();
    assert_eq!(notional.microdollars(), 1_250_000);
    assert_eq!(notional.to_wire().unwrap(), "1.25");

    let padded = Dollars::<Kalshi>::from_wire("1.250000").unwrap();
    assert_eq!(padded, notional);

    let fee = Dollars::<Kalshi>::from_wire("0.012345").unwrap();
    assert_eq!(fee.microdollars(), 12_345);
    assert_eq!(fee.to_wire().unwrap(), "0.012345");

    let whole = Dollars::<Kalshi>::from_wire("2").unwrap();
    assert_eq!(whole.to_wire().unwrap(), "2");

    let loss = Dollars::<Kalshi>::from_wire("-0.5").unwrap();
    assert_eq!(loss.microdollars(), -500_000);
    assert_eq!(loss.to_wire().unwrap(), "-0.5");

    assert!(Dollars::<Kalshi>::from_wire("0.0000001").is_err());
}

#[test]
fn sub_wire_price_cannot_be_emitted() {
    let price = Price::<Kalshi>::from_num(1);
    assert_eq!(price.to_wire(), Err(WireError::Inexact));
}
