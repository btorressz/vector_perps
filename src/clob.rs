use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::events::{OrderCanceled, OrderPlaced};
use crate::math;
use crate::risk;
use crate::security;
use crate::state::{BookOrder, Market, Side, Trader};

fn price_is_better(
    taker_side: Side,
    candidate: &BookOrder,
    current: &BookOrder,
) -> bool {
    if candidate.price == current.price {
        return candidate.id < current.id;
    }

    match taker_side {
        Side::Buy => candidate.price < current.price,
        Side::Sell => candidate.price > current.price,
    }
}

pub fn best_order(
    market: &Market,
    taker: Pubkey,
    taker_side: Side,
    limit_price: u64,
    reference_price: u64,
    now: i64,
) -> Option<BookOrder> {
    let mut best: Option<BookOrder> = None;

    for order in market.orders.iter() {
        if order.side != taker_side.opposite()
            || order.trader == taker
            || order.remaining == 0
            || order.expires_at <= now
        {
            continue;
        }

        let within_limit = match taker_side {
            Side::Buy => order.price <= limit_price,
            Side::Sell => order.price >= limit_price,
        };

        if !within_limit {
            continue;
        }

        if risk::check_execution_price(
            u128::from(order.price),
            1,
            reference_price,
        ).is_err() {
            continue;
        }

        if best.as_ref().map_or(
            true,
            |current| {
                price_is_better(
                    taker_side,
                    order,
                    current,
                )
            },
        ) {
            best = Some(*order);
        }
    }

    best
}

pub fn place_order(
    market: &mut Market,
    market_key: Pubkey,
    trader: &mut Trader,
    trader_key: Pubkey,
    side: Side,
    price: u64,
    quantity: u64,
    expires_at: i64,
    reference_price: u64,
    now: i64,
) -> Result<u64> {
    security::require_active_market(market)?;
    security::require_no_active_order(trader)?;
    security::validate_price(price)?;
    security::validate_quantity(quantity)?;

    security::validate_expiration(
        now,
        expires_at,
        MAX_ORDER_LIFETIME_SECONDS,
    )?;

    require!(
        market.orders.len() < MAX_BOOK_ORDERS,
        PerpsError::BookFull
    );

    // Resting orders are post-only.
    for existing in market.orders.iter() {
        if existing.side == side.opposite()
            && existing.remaining > 0
            && existing.expires_at > now
        {
            let crosses = match side {
                Side::Buy => price >= existing.price,
                Side::Sell => price <= existing.price,
            };

            require!(
                !crosses,
                PerpsError::PostOnlyWouldCross
            );
        }
    }

    let quote = math::notional(quantity, price)?;

    risk::check_execution_price(
        quote,
        quantity,
        reference_price,
    )?;

    // Validate the entire potential maker fill.
    // Resting makers pay no fee in this version.
    risk::check_projected_fill(
        trader,
        side,
        quantity,
        quote,
        0,
        reference_price,
    )?;

    let order_id = market.next_order_id;

    market.next_order_id = order_id
        .checked_add(1)
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    market.orders.push(BookOrder {
        id: order_id,
        trader: trader_key,
        side,
        price,
        remaining: quantity,
        created_at: now,
        expires_at,
    });

    trader.active_order = order_id;

    emit!(OrderPlaced {
        market: market_key,
        trader: trader_key,
        order_id,
        side,
        price,
        quantity,
        expires_at,
    });

    Ok(order_id)
}

pub fn get_order(
    market: &Market,
    order_id: u64,
) -> Result<BookOrder> {
    market.orders
        .iter()
        .find(|order| order.id == order_id)
        .copied()
        .ok_or_else(|| error!(PerpsError::OrderNotFound))
}

pub fn consume_order(
    market: &mut Market,
    maker: &mut Trader,
    maker_key: Pubkey,
    order_id: u64,
    quantity: u64,
) -> Result<()> {
    let index = market.orders
        .iter()
        .position(|order| order.id == order_id)
        .ok_or_else(|| error!(PerpsError::OrderNotFound))?;

    let order = market.orders[index];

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
        quantity > 0 && quantity <= order.remaining,
        PerpsError::InvalidQuantity
    );

    let remaining = order.remaining
        .checked_sub(quantity)
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    if remaining == 0 {
        market.orders.remove(index);
        maker.active_order = NO_ORDER;
    } else {
        market.orders[index].remaining = remaining;
    }

    Ok(())
}

pub fn cancel_order(
    market: &mut Market,
    market_key: Pubkey,
    trader: &mut Trader,
    trader_key: Pubkey,
    order_id: u64,
    pruned: bool,
) -> Result<()> {
    require!(
        trader.active_order == order_id
            && order_id != NO_ORDER,
        PerpsError::OrderNotFound
    );

    let index = market.orders
        .iter()
        .position(|order| order.id == order_id)
        .ok_or_else(|| error!(PerpsError::OrderNotFound))?;

    let order = market.orders[index];

    require_keys_eq!(
        order.trader,
        trader_key,
        PerpsError::Unauthorized
    );

    market.orders.remove(index);
    trader.active_order = NO_ORDER;

    emit!(OrderCanceled {
        market: market_key,
        trader: trader_key,
        order_id,
        remaining: order.remaining,
        pruned,
    });

    Ok(())
}

pub fn can_prune(
    market: &Market,
    maker: &Trader,
    maker_key: Pubkey,
    reference_price: u64,
    now: i64,
) -> Result<bool> {
    let order = get_order(
        market,
        maker.active_order,
    )?;

    require_keys_eq!(
        order.trader,
        maker_key,
        PerpsError::InvalidAccount
    );

    if order.expires_at <= now {
        return Ok(true);
    }

    let quote = math::notional(
        order.remaining,
        order.price,
    )?;

    if risk::check_execution_price(
        quote,
        order.remaining,
        reference_price,
    ).is_err() {
        return Ok(true);
    }

    Ok(
        risk::check_projected_fill(
            maker,
            order.side,
            order.remaining,
            quote,
            0,
            reference_price,
        ).is_err()
    )
}