use anchor_lang::prelude::*;

use crate::errors::PerpsError;
use crate::events::InsuranceUpdated;
use crate::math;
use crate::state::{Market, Trader};

pub fn credit_insurance(
    market: &mut Market,
    amount: u128,
) -> Result<()> {
    // Recapitalization and insurance revenue first
    // repair any previously recorded uncovered loss.
    let debt_repayment = amount.min(market.bad_debt);

    market.bad_debt = math::usub(
        market.bad_debt,
        debt_repayment,
    )?;

    let remainder = math::usub(
        amount,
        debt_repayment,
    )?;

    market.insurance_balance = math::uadd(
        market.insurance_balance,
        remainder,
    )?;

    Ok(())
}

pub fn fund_backstop(
    market: &mut Market,
    amount: u64,
    fund_amm: bool,
) -> Result<()> {
    require!(
        amount > 0,
        PerpsError::InvalidQuantity
    );

    if fund_amm {
        market.amm_cash = math::add(
            market.amm_cash,
            i128::from(amount),
        )?;
    } else {
        credit_insurance(
            market,
            u128::from(amount),
        )?;
    }

    Ok(())
}

pub fn absorb_loss(
    market: &mut Market,
    loss: u128,
) -> Result<u128> {
    if loss == 0 {
        return Ok(0);
    }

    let covered = market.insurance_balance.min(loss);

    market.insurance_balance = math::usub(
        market.insurance_balance,
        covered,
    )?;

    let uncovered = math::usub(
        loss,
        covered,
    )?;

    market.bad_debt = math::uadd(
        market.bad_debt,
        uncovered,
    )?;

    if uncovered > 0 {
        // Remains paused until an administrator
        // explicitly resumes the market.
        market.paused = true;
    }

    Ok(uncovered)
}

pub fn normalize_flat_trader(
    market: &mut Market,
    trader: &mut Trader,
) -> Result<u128> {
    if trader.position != 0 || trader.cash >= 0 {
        return Ok(0);
    }

    let loss = trader.cash.unsigned_abs();

    let uncovered = absorb_loss(
        market,
        loss,
    )?;

    trader.cash = 0;

    Ok(uncovered)
}

pub fn normalize_flat_amm(
    market: &mut Market,
) -> Result<u128> {
    if market.amm_position != 0
        || market.amm_cash >= 0
    {
        return Ok(0);
    }

    let loss = market.amm_cash.unsigned_abs();

    let uncovered = absorb_loss(
        market,
        loss,
    )?;

    market.amm_cash = 0;

    Ok(uncovered)
}

pub fn emit_state(
    market: &Market,
    market_key: Pubkey,
) {
    emit!(InsuranceUpdated {
        market: market_key,
        insurance_balance: market.insurance_balance,
        bad_debt: market.bad_debt,
        amm_cash: market.amm_cash,
    });
}