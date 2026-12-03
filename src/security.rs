use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::state::{Market, Trader};

pub fn require_owner(
    trader: &Trader,
    authority: Pubkey,
) -> Result<()> {
    require_keys_eq!(
        trader.owner,
        authority,
        PerpsError::Unauthorized
    );

    Ok(())
}

pub fn require_admin(
    market: &Market,
    authority: Pubkey,
) -> Result<()> {
    require_keys_eq!(
        market.admin,
        authority,
        PerpsError::Unauthorized
    );

    Ok(())
}

pub fn require_active_market(market: &Market) -> Result<()> {
    require!(
        !market.paused,
        PerpsError::MarketPaused
    );

    require!(
        market.bad_debt == 0,
        PerpsError::UnresolvedBadDebt
    );

    Ok(())
}

pub fn validate_price(price: u64) -> Result<()> {
    require!(
        price >= MIN_PRICE && price <= MAX_PRICE,
        PerpsError::InvalidPrice
    );

    Ok(())
}

pub fn validate_quantity(quantity: u64) -> Result<()> {
    require!(
        quantity > 0 && quantity <= MAX_TRADE_LOTS,
        PerpsError::InvalidQuantity
    );

    Ok(())
}

pub fn require_no_active_order(
    trader: &Trader,
) -> Result<()> {
    require!(
        trader.active_order == NO_ORDER,
        PerpsError::ActiveOrderExists
    );

    Ok(())
}

pub fn validate_expiration(
    now: i64,
    expires_at: i64,
    maximum_lifetime: i64,
) -> Result<()> {
    let lifetime = expires_at
        .checked_sub(now)
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    require!(
        lifetime > 0 && lifetime <= maximum_lifetime,
        PerpsError::InvalidExpiration
    );

    Ok(())
}

pub fn validate_counterparty(
    trader: Pubkey,
    maker: Pubkey,
) -> Result<()> {
    require!(
        trader != maker,
        PerpsError::SelfTrade
    );

    Ok(())
}