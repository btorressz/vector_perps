use anchor_lang::prelude::*;

use crate::constants::*;
use crate::math;
use crate::state::{Market, Trader};

#[derive(Clone, Copy, Debug)]
pub struct MarginSnapshot {
    pub equity: i128,
    pub notional: u128,
    pub initial_margin: u128,
    pub maintenance_margin: u128,
    pub free_margin: i128,
}

pub fn equity(
    cash: i128,
    position: i64,
    reference_price: u64,
) -> Result<i128> {
    math::add(
        cash,
        math::signed_notional(
            position,
            reference_price,
        )?,
    )
}

pub fn requirement(
    position: i64,
    reference_price: u64,
    margin_bps: u128,
) -> Result<u128> {
    let notional = math::notional(
        position.unsigned_abs(),
        reference_price,
    )?;

    math::bps_ceil(notional, margin_bps)
}

pub fn initial_margin(
    position: i64,
    reference_price: u64,
) -> Result<u128> {
    requirement(
        position,
        reference_price,
        INITIAL_MARGIN_BPS,
    )
}

pub fn maintenance_margin(
    position: i64,
    reference_price: u64,
) -> Result<u128> {
    requirement(
        position,
        reference_price,
        MAINTENANCE_MARGIN_BPS,
    )
}

pub fn snapshot(
    trader: &Trader,
    reference_price: u64,
) -> Result<MarginSnapshot> {
    let equity = equity(
        trader.cash,
        trader.position,
        reference_price,
    )?;

    let notional = math::notional(
        trader.absolute_position(),
        reference_price,
    )?;

    let initial = initial_margin(
        trader.position,
        reference_price,
    )?;

    let maintenance = maintenance_margin(
        trader.position,
        reference_price,
    )?;

    let free_margin = math::sub(
        equity,
        math::to_signed(initial)?,
    )?;

    Ok(MarginSnapshot {
        equity,
        notional,
        initial_margin: initial,
        maintenance_margin: maintenance,
        free_margin,
    })
}

pub fn is_liquidatable(
    trader: &Trader,
    reference_price: u64,
) -> Result<bool> {
    if trader.position == 0 {
        return Ok(false);
    }

    let state = snapshot(
        trader,
        reference_price,
    )?;

    Ok(
        state.equity
            < math::to_signed(state.maintenance_margin)?
    )
}

pub fn leverage_bps(
    trader: &Trader,
    reference_price: u64,
) -> Result<Option<u128>> {
    let state = snapshot(trader, reference_price)?;

    if state.notional == 0 {
        return Ok(Some(0));
    }

    if state.equity <= 0 {
        return Ok(None);
    }

    Ok(Some(math::mul_div(
        state.notional,
        BPS,
        state.equity as u128,
    )?))
}

pub fn amm_equity(
    market: &Market,
    reference_price: u64,
) -> Result<i128> {
    equity(
        market.amm_cash,
        market.amm_position,
        reference_price,
    )
}