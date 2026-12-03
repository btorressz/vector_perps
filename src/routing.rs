use anchor_lang::prelude::*;

use crate::clob;
use crate::errors::PerpsError;
use crate::math;
use crate::risk;
use crate::state::{BookOrder, Market, Side};
use crate::vamm::{self, VammQuote};

pub fn book_is_better_or_equal(
    side: Side,
    book_quote: u128,
    amm_quote: u128,
) -> bool {
    match side {
        Side::Buy => book_quote <= amm_quote,
        Side::Sell => book_quote >= amm_quote,
    }
}

pub fn executable_vamm_quote(
    market: &Market,
    side: Side,
    quantity: u64,
    limit_price: u64,
    reference_price: u64,
) -> Result<VammQuote> {
    let execution = vamm::quote(
        market,
        side,
        quantity,
    )?;

    math::check_limit(
        side,
        quantity,
        execution.quote_amount,
        limit_price,
    )?;

    risk::check_execution_price(
        execution.quote_amount,
        quantity,
        reference_price,
    )?;

    risk::check_amm_fill(
        market,
        side.opposite(),
        quantity,
        execution.quote_amount,
        reference_price,
    )?;

    Ok(execution)
}

pub fn authorize_vamm_route(
    market: &Market,
    trader: Pubkey,
    side: Side,
    quantity: u64,
    limit_price: u64,
    reference_price: u64,
    now: i64,
) -> Result<VammQuote> {
    let execution = executable_vamm_quote(
        market,
        side,
        quantity,
        limit_price,
        reference_price,
    )?;

    if let Some(best) = clob::best_order(
        market,
        trader,
        side,
        limit_price,
        reference_price,
        now,
    ) {
        // Compare equal quantities. Larger orders are
        // split into independently authorized slices.
        require!(
            quantity <= best.remaining,
            PerpsError::RoutingSliceTooLarge
        );

        let book_quote = math::notional(
            quantity,
            best.price,
        )?;

        require!(
            !book_is_better_or_equal(
                side,
                book_quote,
                execution.quote_amount,
            ),
            PerpsError::BetterVenueAvailable
        );
    }

    Ok(execution)
}

pub fn authorize_book_route(
    market: &Market,
    trader: Pubkey,
    order_id: u64,
    side: Side,
    quantity: u64,
    limit_price: u64,
    reference_price: u64,
    now: i64,
) -> Result<BookOrder> {
    let best = clob::best_order(
        market,
        trader,
        side,
        limit_price,
        reference_price,
        now,
    )
    .ok_or_else(|| error!(PerpsError::OrderNotFound))?;

    require!(
        best.id == order_id,
        PerpsError::OrderPriority
    );

    require!(
        quantity <= best.remaining,
        PerpsError::RoutingSliceTooLarge
    );

    let book_quote = math::notional(
        quantity,
        best.price,
    )?;

    if let Ok(amm) = executable_vamm_quote(
        market,
        side,
        quantity,
        limit_price,
        reference_price,
    ) {
        require!(
            book_is_better_or_equal(
                side,
                book_quote,
                amm.quote_amount,
            ),
            PerpsError::BetterVenueAvailable
        );
    }

    Ok(best)
}