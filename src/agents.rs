use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::events::AgentConfigured;
use crate::math;
use crate::security;
use crate::state::{Side, Trader};

pub fn configure(
    trader: &mut Trader,
    trader_key: Pubkey,
    owner: Pubkey,
    delegate: Pubkey,
    expires_at: i64,
    max_trade: u64,
    max_position: u64,
    reduce_only: bool,
    now: i64,
) -> Result<()> {
    security::require_owner(trader, owner)?;

    require!(
        delegate != Pubkey::default()
            && delegate != owner,
        PerpsError::InvalidAgent
    );

    require!(
        max_trade > 0
            && max_trade <= MAX_TRADE_LOTS
            && max_position > 0
            && max_position <= MAX_POSITION_LOTS,
        PerpsError::InvalidAgent
    );

    security::validate_expiration(
        now,
        expires_at,
        MAX_AGENT_LIFETIME_SECONDS,
    )?;

    trader.delegate = delegate;
    trader.delegate_expires_at = expires_at;
    trader.delegate_max_trade = max_trade;
    trader.delegate_max_position = max_position;
    trader.delegate_reduce_only = reduce_only;

    emit!(AgentConfigured {
        trader: trader_key,
        delegate,
        expires_at,
        max_trade,
        max_position,
        reduce_only,
    });

    Ok(())
}

pub fn revoke(
    trader: &mut Trader,
    trader_key: Pubkey,
    owner: Pubkey,
) -> Result<()> {
    security::require_owner(
        trader,
        owner,
    )?;

    trader.delegate = Pubkey::default();
    trader.delegate_expires_at = 0;
    trader.delegate_max_trade = 0;
    trader.delegate_max_position = 0;
    trader.delegate_reduce_only = false;

    emit!(AgentConfigured {
        trader: trader_key,
        delegate: Pubkey::default(),
        expires_at: 0,
        max_trade: 0,
        max_position: 0,
        reduce_only: false,
    });

    Ok(())
}

pub fn authorize_trade(
    trader: &Trader,
    authority: Pubkey,
    side: Side,
    quantity: u64,
    now: i64,
) -> Result<()> {
    security::validate_quantity(quantity)?;

    if authority == trader.owner {
        return Ok(());
    }

    require!(
        trader.delegate != Pubkey::default(),
        PerpsError::Unauthorized
    );

    require_keys_eq!(
        trader.delegate,
        authority,
        PerpsError::Unauthorized
    );

    require!(
        now < trader.delegate_expires_at,
        PerpsError::AgentExpired
    );

    require!(
        quantity <= trader.delegate_max_trade,
        PerpsError::AgentTradeLimit
    );

    let next_position = math::next_position(
        trader.position,
        side,
        quantity,
    )?;

    require!(
        next_position.unsigned_abs()
            <= trader.delegate_max_position,
        PerpsError::AgentPositionLimit
    );

    if trader.delegate_reduce_only {
        require!(
            math::is_reducing(
                trader.position,
                next_position,
            ),
            PerpsError::AgentReduceOnly
        );
    }

    Ok(())
}