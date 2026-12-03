use anchor_lang::prelude::*;

use crate::errors::PerpsError;
use crate::math;
use crate::state::{Market, Side, Trader};

pub fn apply_fill(
    trader: &mut Trader,
    side: Side,
    quantity: u64,
    quote_amount: u128,
) -> Result<()> {
    require!(
        quantity > 0 && quote_amount > 0,
        PerpsError::InvalidQuantity
    );

    let old_position = trader.position;

    let new_position = math::next_position(
        old_position,
        side,
        quantity,
    )?;

    let same_direction =
        old_position == 0
        || i128::from(old_position.signum()) == side.sign();

    if same_direction {
        trader.entry_quote = math::uadd(
            trader.entry_quote,
            quote_amount,
        )?;
    } else {
        let old_size = old_position.unsigned_abs();
        let closed_size = old_size.min(quantity);

        let closed_entry = if closed_size == old_size {
            trader.entry_quote
        } else {
            math::mul_div(
                trader.entry_quote,
                u128::from(closed_size),
                u128::from(old_size),
            )?
        };

        let closed_quote = if closed_size == quantity {
            quote_amount
        } else {
            math::mul_div(
                quote_amount,
                u128::from(closed_size),
                u128::from(quantity),
            )?
        };

        let entry = math::to_signed(closed_entry)?;
        let exit = math::to_signed(closed_quote)?;

        let realized = if old_position > 0 {
            math::sub(exit, entry)?
        } else {
            math::sub(entry, exit)?
        };

        trader.realized_pnl = math::add(
            trader.realized_pnl,
            realized,
        )?;

        if quantity > old_size {
            // The fill closed the previous position and
            // opened a new position in the opposite direction.
            trader.entry_quote = math::usub(
                quote_amount,
                closed_quote,
            )?;
        } else {
            trader.entry_quote = math::usub(
                trader.entry_quote,
                closed_entry,
            )?;
        }
    }

    trader.cash = math::cash_after_fill(
        trader.cash,
        side,
        quote_amount,
    )?;

    trader.position = new_position;

    if trader.position == 0 {
        trader.entry_quote = 0;
    }

    Ok(())
}

pub fn unrealized_pnl(
    trader: &Trader,
    reference_price: u64,
) -> Result<i128> {
    if trader.position == 0 {
        return Ok(0);
    }

    let current_quote = math::notional(
        trader.absolute_position(),
        reference_price,
    )?;

    let current = math::to_signed(current_quote)?;
    let entry = math::to_signed(trader.entry_quote)?;

    if trader.position > 0 {
        math::sub(current, entry)
    } else {
        math::sub(entry, current)
    }
}

pub fn update_open_interest(
    market: &mut Market,
    previous: i64,
    next: i64,
) -> Result<()> {
    let previous_long =
        if previous > 0 { previous as u64 } else { 0 };

    let previous_short =
        if previous < 0 {
            previous.unsigned_abs()
        } else {
            0
        };

    let next_long =
        if next > 0 { next as u64 } else { 0 };

    let next_short =
        if next < 0 {
            next.unsigned_abs()
        } else {
            0
        };

    market.long_lots = market.long_lots
        .checked_sub(previous_long)
        .and_then(|v| v.checked_add(next_long))
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    market.short_lots = market.short_lots
        .checked_sub(previous_short)
        .and_then(|v| v.checked_add(next_short))
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    Ok(())
}

pub fn apply_amm_fill(
    market: &mut Market,
    side: Side,
    quantity: u64,
    quote_amount: u128,
) -> Result<()> {
    market.amm_position = math::next_position(
        market.amm_position,
        side,
        quantity,
    )?;

    market.amm_cash = math::cash_after_fill(
        market.amm_cash,
        side,
        quote_amount,
    )?;

    Ok(())
}

pub fn validate_position_conservation(
    market: &Market,
) -> Result<()> {
    let trader_net = math::sub(
        i128::from(market.long_lots),
        i128::from(market.short_lots),
    )?;

    let system_net = math::add(
        trader_net,
        i128::from(market.amm_position),
    )?;

    require!(
        system_net == 0,
        PerpsError::InvalidAccount
    );

    Ok(())
}