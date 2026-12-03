use anchor_lang::prelude::*;

use anchor_spl::token::{
    self,
    TransferChecked,
};

use crate::constants::*;
use crate::errors::PerpsError;
use crate::math;
use crate::security;
use crate::state::{Market, Trader};

pub fn transfer_in<'info>(
    token_program: AccountInfo<'info>,
    source: AccountInfo<'info>,
    vault: AccountInfo<'info>,
    mint: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    amount: u64,
    decimals: u8,
) -> Result<()> {
    require!(
        amount > 0,
        PerpsError::InvalidQuantity
    );

    require!(
        decimals == QUOTE_DECIMALS,
        PerpsError::InvalidMint
    );

    let accounts = TransferChecked {
        from: source,
        mint,
        to: vault,
        authority,
    };

    token::transfer_checked(
        CpiContext::new(
            token_program.key(),
            accounts,
        ),
        amount,
        decimals,
    )
}

pub fn transfer_out<'info>(
    market: &Market,
    token_program: AccountInfo<'info>,
    vault: AccountInfo<'info>,
    destination: AccountInfo<'info>,
    mint: AccountInfo<'info>,
    market_authority: AccountInfo<'info>,
    amount: u64,
    decimals: u8,
) -> Result<()> {
    require!(
        amount > 0,
        PerpsError::InvalidQuantity
    );

    require!(
        decimals == QUOTE_DECIMALS,
        PerpsError::InvalidMint
    );

    let market_id = market.market_id.to_le_bytes();
    let bump = [market.bump];

    let market_seeds: &[&[u8]] = &[
        MARKET_SEED,
        market.admin.as_ref(),
        market_id.as_ref(),
        bump.as_ref(),
    ];

    let signer_seeds: &[&[&[u8]]] = &[
        market_seeds,
    ];

    let accounts = TransferChecked {
        from: vault,
        mint,
        to: destination,
        authority: market_authority,
    };

    token::transfer_checked(
        CpiContext::new(
            token_program.key(),
            accounts,
        ).with_signer(signer_seeds),
        amount,
        decimals,
    )
}

pub fn credit_trader(
    trader: &mut Trader,
    amount: u64,
) -> Result<()> {
    require!(
        amount > 0,
        PerpsError::InvalidQuantity
    );

    trader.cash = math::add(
        trader.cash,
        i128::from(amount),
    )?;

    Ok(())
}

pub fn validate_withdrawal(
    market: &Market,
    trader: &Trader,
    amount: u64,
    vault_balance: u64,
) -> Result<()> {
    require!(
        amount > 0,
        PerpsError::InvalidQuantity
    );

    require!(
        market.bad_debt == 0,
        PerpsError::UnresolvedBadDebt
    );

    require!(
        market.is_flat() && trader.position == 0,
        PerpsError::MarketNotFlat
    );

    security::require_no_active_order(trader)?;

    require!(
        trader.cash >= i128::from(amount),
        PerpsError::InsufficientCollateral
    );

    require!(
        vault_balance >= amount,
        PerpsError::InsufficientVaultBalance
    );

    Ok(())
}

pub fn debit_trader(
    trader: &mut Trader,
    amount: u64,
) -> Result<()> {
    require!(
        trader.cash >= i128::from(amount),
        PerpsError::InsufficientCollateral
    );

    trader.cash = math::sub(
        trader.cash,
        i128::from(amount),
    )?;

    Ok(())
}
