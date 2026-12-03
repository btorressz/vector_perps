use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::PerpsError;
use crate::events::OracleUpdated;
use crate::math;
use crate::security;
use crate::state::Oracle;

pub fn initialize(
    oracle: &mut Oracle,
    market: Pubkey,
    publisher: Pubkey,
    bump: u8,
    price: u64,
    confidence_bps: u16,
    clock: &Clock,
) -> Result<()> {
    security::validate_price(price)?;
    validate_confidence(confidence_bps)?;

    oracle.market = market;
    oracle.publisher = publisher;
    oracle.bump = bump;
    oracle.price = price;
    oracle.confidence_bps = confidence_bps;
    oracle.last_updated_slot = clock.slot;
    oracle.last_updated_ts = clock.unix_timestamp;
    oracle.mock = true;

    Ok(())
}

pub fn validate_confidence(
    confidence_bps: u16,
) -> Result<()> {
    require!(
        confidence_bps <= MAX_CONFIDENCE_BPS,
        PerpsError::OracleConfidence
    );

    Ok(())
}

pub fn read(
    oracle: &Oracle,
    clock: &Clock,
) -> Result<u64> {
    require!(oracle.mock, PerpsError::InvalidAccount);

    security::validate_price(oracle.price)?;
    validate_confidence(oracle.confidence_bps)?;

    require!(
        clock.slot >= oracle.last_updated_slot,
        PerpsError::OracleTimestamp
    );

    let age = clock.unix_timestamp
        .checked_sub(oracle.last_updated_ts)
        .ok_or_else(|| error!(PerpsError::MathOverflow))?;

    require!(
        age >= 0,
        PerpsError::OracleTimestamp
    );

    require!(
        age <= MAX_ORACLE_AGE_SECONDS,
        PerpsError::OracleStale
    );

    Ok(oracle.price)
}

pub fn update(
    oracle: &mut Oracle,
    publisher: Pubkey,
    price: u64,
    confidence_bps: u16,
    clock: &Clock,
) -> Result<()> {
    require_keys_eq!(
        oracle.publisher,
        publisher,
        PerpsError::Unauthorized
    );

    security::validate_price(price)?;
    security::validate_price(oracle.price)?;
    validate_confidence(confidence_bps)?;

    require!(
        clock.slot > oracle.last_updated_slot
            && clock.unix_timestamp >= oracle.last_updated_ts,
        PerpsError::OracleTimestamp
    );

    let difference =
        u128::from(price.abs_diff(oracle.price));

    let scaled_difference =
        math::umul(difference, BPS)?;

    let maximum_difference = math::umul(
        u128::from(oracle.price),
        MAX_ORACLE_CHANGE_BPS,
    )?;

    require!(
        scaled_difference <= maximum_difference,
        PerpsError::OracleDeviation
    );

    oracle.price = price;
    oracle.confidence_bps = confidence_bps;
    oracle.last_updated_slot = clock.slot;
    oracle.last_updated_ts = clock.unix_timestamp;

    emit!(OracleUpdated {
        market: oracle.market,
        publisher,
        price,
        confidence_bps,
        slot: clock.slot,
        timestamp: clock.unix_timestamp,
        mock: true,
    });

    Ok(())
}