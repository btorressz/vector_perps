use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::margin;
use crate::math;
use crate::state::{Market, Side, Trader};

pub fn check_execution_price(
    quote_amount: u128,
    quantity: u64,
    reference_price: u64,
) -> Result<()> {
    require!(
        quantity > 0 && reference_price > 0,
        PerpsError::InvalidQuantity
    );

    let fair_quote =
        math::notional(quantity, reference_price)?;

    let deviation =
        quote_amount.abs_diff(fair_quote);

    require!(
        math::umul(deviation, BPS)?
            <= math::umul(
                fair_quote,
                MAX_EXECUTION_DEVIATION_BPS
            )?,
        PerpsError::ExecutionDeviation
    );

    Ok(())
}

pub fn check_transition(
    old_position: i64,
    new_position: i64,
    new_cash: i128,
    reference_price: u64,
) -> Result<()> {
    require!(
        new_position.unsigned_abs() <= MAX_POSITION_LOTS,
        PerpsError::PositionLimit
    );

    let equity = margin::equity(
        new_cash,
        new_position,
        reference_price,
    )?;

    let required = if math::is_reducing(
        old_position,
        new_position,
    ) {
        margin::maintenance_margin(
            new_position,
            reference_price,
        )?
    } else {
        margin::initial_margin(
            new_position,
            reference_price,
        )?
    };

    require!(
        equity >= math::to_signed(required)?,
        PerpsError::InsufficientMargin
    );

    Ok(())
}

pub fn check_projected_fill(
    trader: &Trader,
    side: Side,
    quantity: u64,
    quote_amount: u128,
    fee: u128,
    reference_price: u64,
) -> Result<()> {
    let next_position = math::next_position(
        trader.position,
        side,
        quantity,
    )?;

    let next_cash = math::sub(
        math::cash_after_fill(
            trader.cash,
            side,
            quote_amount,
        )?,
        math::to_signed(fee)?,
    )?;

    check_transition(
        trader.position,
        next_position,
        next_cash,
        reference_price,
    )
}

pub fn check_market_exposure(
    market: &Market,
) -> Result<()> {
    require!(
        market.long_lots <= MAX_OPEN_INTEREST_LOTS
            && market.short_lots <= MAX_OPEN_INTEREST_LOTS,
        PerpsError::OpenInterestLimit
    );

    require!(
        market.amm_position.unsigned_abs()
            <= MAX_OPEN_INTEREST_LOTS,
        PerpsError::OpenInterestLimit
    );

    Ok(())
}

pub fn check_amm_fill(
    market: &Market,
    side: Side,
    quantity: u64,
    quote_amount: u128,
    reference_price: u64,
) -> Result<()> {
    let next_position = math::next_position(
        market.amm_position,
        side,
        quantity,
    )?;

    let next_cash = math::cash_after_fill(
        market.amm_cash,
        side,
        quote_amount,
    )?;

    let equity = margin::equity(
        next_cash,
        next_position,
        reference_price,
    )?;

    let required = margin::initial_margin(
        next_position,
        reference_price,
    )?;

    require!(
        next_position.unsigned_abs()
            <= MAX_OPEN_INTEREST_LOTS,
        PerpsError::OpenInterestLimit
    );

    require!(
        equity >= math::to_signed(required)?,
        PerpsError::AmmInsufficientMargin
    );

    Ok(())
}

pub fn taker_fee(quote_amount: u128) -> Result<u128> {
    math::bps_ceil(
        quote_amount,
        TAKER_FEE_BPS,
    )
}