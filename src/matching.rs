use anchor_lang::prelude::*;

use crate::agents;
use crate::clob;
use crate::constants::*;
use crate::errors::PerpsError;
use crate::funding;
use crate::math;
use crate::positions;
use crate::risk;
use crate::routing;
use crate::security;
use crate::settlement::{self, ExecutionRecord};
use crate::state::{Market, Side, Trader};
use crate::vamm;

pub fn execute_vamm(
    market: &mut Market,
    market_key: Pubkey,
    trader: &mut Trader,
    trader_key: Pubkey,
    authority: Pubkey,
    side: Side,
    quantity: u64,
    limit_price: u64,
    reference_price: u64,
    now: i64,
) -> Result<u64> {
    security::require_active_market(market)?;
    security::require_no_active_order(trader)?;
    security::validate_quantity(quantity)?;
    security::validate_price(limit_price)?;

    funding::settle_trader(
        trader,
        trader_key,
        market,
    )?;

    agents::authorize_trade(
        trader,
        authority,
        side,
        quantity,
        now,
    )?;

    let execution = routing::authorize_vamm_route(
        market,
        trader_key,
        side,
        quantity,
        limit_price,
        reference_price,
        now,
    )?;

    let quote = execution.quote_amount;
    let fee = risk::taker_fee(quote)?;

    risk::check_projected_fill(
        trader,
        side,
        quantity,
        quote,
        fee,
        reference_price,
    )?;

    let previous = trader.position;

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

    vamm::apply_quote(
        market,
        &execution,
    )?;

    positions::update_open_interest(
        market,
        previous,
        trader.position,
    )?;

    settlement::charge_fee(
        market,
        trader,
        fee,
    )?;

    settlement::verify_clearing(
        market,
    )?;

    settlement::record(
        market,
        market_key,
        ExecutionRecord {
            trader: trader_key,
            counterparty: market_key,
            venue: VENUE_VAMM,
            order_id: NO_ORDER,
            side,
            quantity,
            quote_amount: quote,
            fee,
            position_after: trader.position,
            reference_price,
            timestamp: now,
        },
    )
}

pub fn execute_book(
    market: &mut Market,
    market_key: Pubkey,
    taker: &mut Trader,
    taker_key: Pubkey,
    maker: &mut Trader,
    maker_key: Pubkey,
    authority: Pubkey,
    order_id: u64,
    side: Side,
    quantity: u64,
    limit_price: u64,
    reference_price: u64,
    now: i64,
) -> Result<u64> {
    security::require_active_market(market)?;
    security::require_no_active_order(taker)?;
    security::validate_quantity(quantity)?;
    security::validate_price(limit_price)?;

    security::validate_counterparty(
        taker_key,
        maker_key,
    )?;

    // Also prevents one owner trading against
    // another trader account they control.
    security::validate_counterparty(
        taker.owner,
        maker.owner,
    )?;

    funding::settle_trader(
        taker,
        taker_key,
        market,
    )?;

    funding::settle_trader(
        maker,
        maker_key,
        market,
    )?;

    agents::authorize_trade(
        taker,
        authority,
        side,
        quantity,
        now,
    )?;

    let order = routing::authorize_book_route(
        market,
        taker_key,
        order_id,
        side,
        quantity,
        limit_price,
        reference_price,
        now,
    )?;

    require_keys_eq!(
        order.trader,
        maker_key,
        PerpsError::InvalidAccount
    );

    require!(
        maker.active_order == order_id,
        PerpsError::InvalidAccount
    );

    require!(
        order.side == side.opposite(),
        PerpsError::InvalidAccount
    );

    let quote = math::notional(
        quantity,
        order.price,
    )?;

    let fee = risk::taker_fee(quote)?;

    risk::check_projected_fill(
        taker,
        side,
        quantity,
        quote,
        fee,
        reference_price,
    )?;

    risk::check_projected_fill(
        maker,
        order.side,
        quantity,
        quote,
        0,
        reference_price,
    )?;

    let taker_previous = taker.position;
    let maker_previous = maker.position;

    positions::apply_fill(
        taker,
        side,
        quantity,
        quote,
    )?;

    positions::apply_fill(
        maker,
        order.side,
        quantity,
        quote,
    )?;

    positions::update_open_interest(
        market,
        taker_previous,
        taker.position,
    )?;

    positions::update_open_interest(
        market,
        maker_previous,
        maker.position,
    )?;

    clob::consume_order(
        market,
        maker,
        maker_key,
        order_id,
        quantity,
    )?;

    settlement::charge_fee(
        market,
        taker,
        fee,
    )?;

    settlement::verify_clearing(
        market,
    )?;

    settlement::record(
        market,
        market_key,
        ExecutionRecord {
            trader: taker_key,
            counterparty: maker_key,
            venue: VENUE_CLOB,
            order_id,
            side,
            quantity,
            quote_amount: quote,
            fee,
            position_after: taker.position,
            reference_price,
            timestamp: now,
        },
    )
}