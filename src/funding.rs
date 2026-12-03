use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::events::{FundingSettled, FundingUpdated};
use crate::math;
use crate::state::{Market, Trader};
use crate::vamm;

pub fn funding_per_lot(
    mark_price: u64,
    index_price: u64,
) -> Result<i128> {
    let premium = math::sub(
        i128::from(mark_price),
        i128::from(index_price),
    )?;

    let dampened = premium / FUNDING_DAMPENER;

    let cap = math::to_signed(
        math::mul_div(
            u128::from(index_price),
            MAX_FUNDING_BPS,
            BPS,
        )?
    )?;

    Ok(dampened.clamp(-cap, cap))
}

pub fn pending_payment(
    trader: &Trader,
    market: &Market,
) -> Result<i128> {
    let index_delta = math::sub(
        market.funding_index,
        trader.funding_checkpoint,
    )?;

    math::mul(
        i128::from(trader.position),
        index_delta,
    )
}

pub fn settle_trader(
    trader: &mut Trader,
    trader_key: Pubkey,
    market: &Market,
) -> Result<i128> {
    let payment = pending_payment(
        trader,
        market,
    )?;

    trader.cash = math::sub(
        trader.cash,
        payment,
    )?;

    trader.funding_paid = math::add(
        trader.funding_paid,
        payment,
    )?;

    trader.funding_checkpoint = market.funding_index;

    if payment != 0 {
        emit!(FundingSettled {
            trader: trader_key,
            payment,
            cumulative_index: market.funding_index,
        });
    }

    Ok(payment)
}

pub fn update(
    market: &mut Market,
    market_key: Pubkey,
    index_price: u64,
    now: i64,
) -> Result<i128> {
    let elapsed = now
        .checked_sub(market.last_funding_ts)
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    require!(
        elapsed >= FUNDING_INTERVAL_SECONDS,
        PerpsError::FundingTooEarly
    );

    let mark_price = vamm::mark_price(market)?;

    let delta = funding_per_lot(
        mark_price,
        index_price,
    )?;

    // The AMM counterparty settles immediately.
    // Trader accounts settle lazily before their next action.
    let amm_payment = math::mul(
        i128::from(market.amm_position),
        delta,
    )?;

    market.amm_cash = math::sub(
        market.amm_cash,
        amm_payment,
    )?;

    market.funding_index = math::add(
        market.funding_index,
        delta,
    )?;

    // One observation per update; no retroactive
    // multiplication of an unobserved funding rate.
    market.last_funding_ts = now;

    emit!(FundingUpdated {
        market: market_key,
        mark_price,
        index_price,
        funding_per_lot: delta,
        cumulative_index: market.funding_index,
        timestamp: now,
    });

    Ok(delta)
}