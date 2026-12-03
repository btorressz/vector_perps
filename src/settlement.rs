use anchor_lang::prelude::*;

use crate::errors::PerpsError;
use crate::events::TradeExecuted;
use crate::insurance;
use crate::math;
use crate::positions;
use crate::risk;
use crate::state::{Market, Side, Trader};

pub struct ExecutionRecord {
    pub trader: Pubkey,
    pub counterparty: Pubkey,
    pub venue: u8,
    pub order_id: u64,
    pub side: Side,
    pub quantity: u64,
    pub quote_amount: u128,
    pub fee: u128,
    pub position_after: i64,
    pub reference_price: u64,
    pub timestamp: i64,
}

pub fn charge_fee(
    market: &mut Market,
    trader: &mut Trader,
    amount: u128,
) -> Result<()> {
    trader.cash = math::sub(
        trader.cash,
        math::to_signed(amount)?,
    )?;

    trader.fees_paid = math::uadd(
        trader.fees_paid,
        amount,
    )?;

    insurance::credit_insurance(
        market,
        amount,
    )?;

    Ok(())
}

pub fn verify_clearing(
    market: &Market,
) -> Result<()> {
    positions::validate_position_conservation(
        market,
    )?;

    risk::check_market_exposure(
        market,
    )?;

    Ok(())
}

pub fn record(
    market: &mut Market,
    market_key: Pubkey,
    execution: ExecutionRecord,
) -> Result<u64> {
    let execution_id = market.next_execution_id;

    market.next_execution_id = execution_id
        .checked_add(1)
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    emit!(TradeExecuted {
        market: market_key,
        execution_id,
        trader: execution.trader,
        counterparty: execution.counterparty,
        venue: execution.venue,
        order_id: execution.order_id,
        side: execution.side,
        quantity: execution.quantity,
        quote_amount: execution.quote_amount,
        fee: execution.fee,
        position_after: execution.position_after,
        reference_price: execution.reference_price,
        timestamp: execution.timestamp,
    });

    Ok(execution_id)
}