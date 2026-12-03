use anchor_lang::prelude::*;

use crate::clob;
use crate::constants::*;
use crate::errors::PerpsError;
use crate::events::PositionLiquidated;
use crate::funding;
use crate::insurance;
use crate::margin;
use crate::math;
use crate::positions;
use crate::settlement::{self, ExecutionRecord};
use crate::state::{Market, Side, Trader};

pub fn execute(
    market: &mut Market,
    market_key: Pubkey,
    trader: &mut Trader,
    trader_key: Pubkey,
    liquidator: Pubkey,
    quantity: u64,
    reference_price: u64,
    now: i64,
) -> Result<u64> {
    funding::settle_trader(
        trader,
        trader_key,
        market,
    )?;

    require!(
        trader.position != 0,
        PerpsError::NoPosition
    );

    require!(
        margin::is_liquidatable(
            trader,
            reference_price,
        )?,
        PerpsError::NotLiquidatable
    );

    let position_size = trader.absolute_position();

    require!(
        quantity > 0 && quantity <= position_size,
        PerpsError::InvalidQuantity
    );

    // Remove resting exposure before liquidating.
    if trader.active_order != NO_ORDER {
        let order_id = trader.active_order;

        clob::cancel_order(
            market,
            market_key,
            trader,
            trader_key,
            order_id,
            true,
        )?;
    }

    let side = if trader.position > 0 {
        Side::Sell
    } else {
        Side::Buy
    };

    let quote = math::notional(
        quantity,
        reference_price,
    )?;

    let previous_position = trader.position;

    // The AMM explicitly assumes the opposite position.
    // This is a separate oracle-priced backstop operation,
    // not a virtual constant-product swap.
    positions::apply_fill(
        trader,
        side,
        quantity,
        quote,
    )?;

    positions::apply_amm_fill(
        market,
        side.opposite(),
        quantity,
        quote,
    )?;

    positions::update_open_interest(
        market,
        previous_position,
        trader.position,
    )?;

    let maximum_penalty = math::bps_ceil(
        quote,
        LIQUIDATION_FEE_BPS,
    )?;

    let equity_before_penalty = margin::equity(
        trader.cash,
        trader.position,
        reference_price,
    )?;

    let available_equity =
        equity_before_penalty.max(0) as u128;

    let penalty =
        maximum_penalty.min(available_equity);

    settlement::charge_fee(
        market,
        trader,
        penalty,
    )?;

    if trader.position != 0 {
        // A partial liquidation must restore
        // maintenance margin after its penalty.
        require!(
            !margin::is_liquidatable(
                trader,
                reference_price,
            )?,
            PerpsError::InsufficientLiquidation
        );
    }

    insurance::normalize_flat_trader(
        market,
        trader,
    )?;

    insurance::normalize_flat_amm(
        market,
    )?;

    let amm_equity = margin::amm_equity(
        market,
        reference_price,
    )?;

    let amm_maintenance = margin::maintenance_margin(
        market.amm_position,
        reference_price,
    )?;

    if amm_equity < math::to_signed(amm_maintenance)? {
        market.paused = true;
    }

    settlement::verify_clearing(
        market,
    )?;

    let execution_id = settlement::record(
        market,
        market_key,
        ExecutionRecord {
            trader: trader_key,
            counterparty: market_key,
            venue: VENUE_LIQUIDATION,
            order_id: NO_ORDER,
            side,
            quantity,
            quote_amount: quote,
            fee: penalty,
            position_after: trader.position,
            reference_price,
            timestamp: now,
        },
    )?;

    emit!(PositionLiquidated {
        market: market_key,
        trader: trader_key,
        liquidator,
        quantity,
        reference_price,
        penalty,
        remaining_position: trader.position,
        bad_debt: market.bad_debt,
    });

    insurance::emit_state(
        market,
        market_key,
    );

    Ok(execution_id)
}