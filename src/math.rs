use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::state::Side;

pub fn add(a: i128, b: i128) -> Result<i128> {
    a.checked_add(b)
        .ok_or_else(|| error!(PerpsError::MathOverflow))
}

pub fn sub(a: i128, b: i128) -> Result<i128> {
    a.checked_sub(b)
        .ok_or_else(|| error!(PerpsError::MathOverflow))
}

pub fn mul(a: i128, b: i128) -> Result<i128> {
    a.checked_mul(b)
        .ok_or_else(|| error!(PerpsError::MathOverflow))
}

pub fn uadd(a: u128, b: u128) -> Result<u128> {
    a.checked_add(b)
        .ok_or_else(|| error!(PerpsError::MathOverflow))
}

pub fn usub(a: u128, b: u128) -> Result<u128> {
    a.checked_sub(b)
        .ok_or_else(|| error!(PerpsError::MathOverflow))
}

pub fn umul(a: u128, b: u128) -> Result<u128> {
    a.checked_mul(b)
        .ok_or_else(|| error!(PerpsError::MathOverflow))
}

pub fn to_signed(value: u128) -> Result<i128> {
    i128::try_from(value)
        .map_err(|_| error!(PerpsError::MathOverflow))
}

pub fn to_u64(value: u128) -> Result<u64> {
    u64::try_from(value)
        .map_err(|_| error!(PerpsError::MathOverflow))
}

pub fn ceil_div(a: u128, b: u128) -> Result<u128> {
    require!(b != 0, PerpsError::DivisionByZero);

    let quotient = a / b;
    let remainder = a % b;

    if remainder == 0 {
        Ok(quotient)
    } else {
        uadd(quotient, 1)
    }
}

pub fn mul_div(
    a: u128,
    b: u128,
    denominator: u128,
) -> Result<u128> {
    require!(
        denominator != 0,
        PerpsError::DivisionByZero
    );

    Ok(umul(a, b)? / denominator)
}

pub fn bps_ceil(value: u128, bps: u128) -> Result<u128> {
    ceil_div(umul(value, bps)?, BPS)
}

pub fn notional(quantity: u64, price: u64) -> Result<u128> {
    umul(u128::from(quantity), u128::from(price))
}

pub fn signed_notional(
    position: i64,
    price: u64,
) -> Result<i128> {
    mul(i128::from(position), i128::from(price))
}

pub fn next_position(
    current: i64,
    side: Side,
    quantity: u64,
) -> Result<i64> {
    let delta = mul(
        side.sign(),
        i128::from(quantity),
    )?;

    let result = add(i128::from(current), delta)?;

    i64::try_from(result)
        .map_err(|_| error!(PerpsError::MathOverflow))
}

pub fn cash_after_fill(
    cash: i128,
    side: Side,
    quote: u128,
) -> Result<i128> {
    let signed_quote = mul(
        side.sign(),
        to_signed(quote)?,
    )?;

    sub(cash, signed_quote)
}

pub fn is_reducing(old: i64, new: i64) -> bool {
    old != 0
        && new.unsigned_abs() < old.unsigned_abs()
        && (new == 0 || old.signum() == new.signum())
}

pub fn check_limit(
    side: Side,
    quantity: u64,
    quote: u128,
    limit_price: u64,
) -> Result<()> {
    require!(
        quantity > 0,
        PerpsError::InvalidQuantity
    );

    let limit_quote = notional(quantity, limit_price)?;

    match side {
        Side::Buy => require!(
            quote <= limit_quote,
            PerpsError::SlippageExceeded
        ),
        Side::Sell => require!(
            quote >= limit_quote,
            PerpsError::SlippageExceeded
        ),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_rounding() {
        assert_eq!(ceil_div(10, 3).unwrap(), 4);
        assert_eq!(ceil_div(9, 3).unwrap(), 3);
        assert_eq!(bps_ceil(101, 10).unwrap(), 1);
    }

    #[test]
    fn signed_position_math() {
        assert_eq!(
            next_position(10, Side::Sell, 15).unwrap(),
            -5
        );

        assert!(is_reducing(10, 5));
        assert!(!is_reducing(10, -5));
    }

    #[test]
    fn opposite_cash_flows_conserve_quote() {
        let buyer =
            cash_after_fill(0, Side::Buy, 500).unwrap();

        let seller =
            cash_after_fill(0, Side::Sell, 500).unwrap();

        assert_eq!(buyer + seller, 0);
    }
}