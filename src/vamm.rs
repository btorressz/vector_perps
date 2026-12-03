use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::math;
use crate::security;
use crate::state::{Market, Side};

#[derive(Clone, Copy, Debug)]
pub struct VammQuote {
    pub quantity: u64,
    pub quote_amount: u128,
    pub new_virtual_base: u64,
    pub new_virtual_quote: u128,
}

pub fn invariant(market: &Market) -> Result<u128> {
    math::umul(
        u128::from(market.virtual_base),
        market.virtual_quote,
    )
}

pub fn mark_price(market: &Market) -> Result<u64> {
    require!(
        market.virtual_base > 0
            && market.virtual_quote > 0,
        PerpsError::InvalidReserves
    );

    math::to_u64(
        market.virtual_quote
            / u128::from(market.virtual_base)
    )
}

pub fn quote(
    market: &Market,
    side: Side,
    quantity: u64,
) -> Result<VammQuote> {
    security::validate_quantity(quantity)?;

    require!(
        market.virtual_base >= MIN_VIRTUAL_BASE
            && market.virtual_base <= MAX_VIRTUAL_BASE
            && market.virtual_quote > 0,
        PerpsError::InvalidReserves
    );

    let k = invariant(market)?;

    let next_base = match side {
        Side::Buy => market.virtual_base
            .checked_sub(quantity)
            .ok_or_else(|| {
                error!(PerpsError::InsufficientLiquidity)
            })?,

        Side::Sell => market.virtual_base
            .checked_add(quantity)
            .ok_or_else(|| {
                error!(PerpsError::MathOverflow)
            })?,
    };

    require!(
        next_base >= MIN_VIRTUAL_BASE
            && next_base <= MAX_VIRTUAL_BASE,
        PerpsError::InsufficientLiquidity
    );

    // Ceiling division prevents a rounded reserve update
    // from decreasing the constant-product invariant.
    let next_quote =
        math::ceil_div(k, u128::from(next_base))?;

    let quote_amount = match side {
        Side::Buy => math::usub(
            next_quote,
            market.virtual_quote,
        )?,

        Side::Sell => math::usub(
            market.virtual_quote,
            next_quote,
        )?,
    };

    require!(
        quote_amount > 0,
        PerpsError::InsufficientLiquidity
    );

    require!(
        math::umul(
            u128::from(next_base),
            next_quote
        )? >= k,
        PerpsError::InvalidReserves
    );

    Ok(VammQuote {
        quantity,
        quote_amount,
        new_virtual_base: next_base,
        new_virtual_quote: next_quote,
    })
}

pub fn apply_quote(
    market: &mut Market,
    execution: &VammQuote,
) -> Result<()> {
    let old_k = invariant(market)?;

    let new_k = math::umul(
        u128::from(execution.new_virtual_base),
        execution.new_virtual_quote,
    )?;

    require!(
        new_k >= old_k,
        PerpsError::InvalidReserves
    );

    market.virtual_base = execution.new_virtual_base;
    market.virtual_quote = execution.new_virtual_quote;

    Ok(())
}

pub fn price_impact_bps(
    market: &Market,
    execution: &VammQuote,
) -> Result<u128> {
    let mark = mark_price(market)?;

    let reference_quote =
        math::notional(execution.quantity, mark)?;

    require!(
        reference_quote > 0,
        PerpsError::InvalidPrice
    );

    math::mul_div(
        execution.quote_amount.abs_diff(reference_quote),
        BPS,
        reference_quote,
    )
}

pub fn recenter(
    market: &mut Market,
    reference_price: u64,
) -> Result<()> {
    require!(
        market.is_flat(),
        PerpsError::MarketNotFlat
    );

    require!(
        market.orders.is_empty(),
        PerpsError::ActiveOrderExists
    );

    require!(
        market.bad_debt == 0,
        PerpsError::UnresolvedBadDebt
    );

    security::validate_price(reference_price)?;

    market.virtual_base = INITIAL_VIRTUAL_BASE;

    market.virtual_quote = math::notional(
        INITIAL_VIRTUAL_BASE,
        reference_price,
    )?;

    Ok(())
}