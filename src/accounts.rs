/* use anchor_lang::prelude::*;

use anchor_spl::token::{
    Mint,
    Token,
    TokenAccount,
};

use crate::constants::*;
use crate::errors::PerpsError;
use crate::state::{Market, Oracle, Trader};

#[derive(Accounts)]
#[instruction(market_id: u64)]
pub struct InitializeMarket<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    pub mint: Account<'info, Mint>,

    #[account(
        init,
        payer = admin,
        space = Market::SPACE,
        seeds = [
            MARKET_SEED,
            admin.key().as_ref(),
            &market_id.to_le_bytes()
        ],
        bump
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(
        init,
        payer = admin,
        space = Oracle::SPACE,
        seeds = [
            ORACLE_SEED,
            market.key().as_ref()
        ],
        bump
    )]
    pub oracle: Account<'info, Oracle>,

    #[account(
        init,
        payer = admin,
        seeds = [
            VAULT_SEED,
            market.key().as_ref()
        ],
        bump,
        token::mint = mint,
        token::authority = market
    )]
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct InitializeTrader<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    pub market: Box<Account<'info, Market>>,

    #[account(
        init,
        payer = owner,
        space = Trader::SPACE,
        seeds = [
            TRADER_SEED,
            market.key().as_ref(),
            owner.key().as_ref()
        ],
        bump
    )]
    pub trader: Account<'info, Trader>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AdminMarketOracle<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        has_one = admin,
        has_one = oracle
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(
        mut,
        has_one = market
    )]
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct MarketOracle<'info> {
    pub keeper: Signer<'info>,

    #[account(
        mut,
        has_one = oracle
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(has_one = market)]
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct ReadMarket<'info> {
    #[account(has_one = oracle)]
    pub market: Box<Account<'info, Market>>,

    #[account(has_one = market)]
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct OwnerTrader<'info> {
    pub owner: Signer<'info>,

    #[account(mut)]
    pub market: Box<Account<'info, Market>>,

    #[account(
        mut,
        has_one = owner,
        has_one = market
    )]
    pub trader: Account<'info, Trader>,
}

#[derive(Accounts)]
pub struct OwnerTraderOracle<'info> {
    pub owner: Signer<'info>,

    #[account(
        mut,
        has_one = oracle
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(
        mut,
        has_one = owner,
        has_one = market
    )]
    pub trader: Account<'info, Trader>,

    #[account(has_one = market)]
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct KeeperTrader<'info> {
    pub keeper: Signer<'info>,

    #[account(
        mut,
        has_one = oracle
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(
        mut,
        has_one = market
    )]
    pub trader: Account<'info, Trader>,

    #[account(has_one = market)]
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct TraderCollateral<'info> {
    pub owner: Signer<'info>,

    #[account(
        has_one = mint,
        has_one = vault
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(
        mut,
        has_one = market,
        has_one = owner
    )]
    pub trader: Account<'info, Trader>,

    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = owner
    )]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = market,
        constraint =
            vault.key() != user_token_account.key()
                @ PerpsError::InvalidAccount
    )]
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct FundMarket<'info> {
    pub contributor: Signer<'info>,

    #[account(
        mut,
        has_one = mint,
        has_one = vault
    )]
    pub market: Box<Account<'info, Market>>,

    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = contributor
    )]
    pub source: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = market,
        constraint =
            vault.key() != source.key()
                @ PerpsError::InvalidAccount
    )]
    pub vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct TradeVamm<'info> {
    // Either the owner or an approved trading agent.
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = oracle
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(
        mut,
        has_one = market
    )]
    pub trader: Account<'info, Trader>,

    #[account(has_one = market)]
    pub oracle: Account<'info, Oracle>,
}

#[derive(Accounts)]
pub struct TradeBook<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = oracle
    )]
    pub market: Box<Account<'info, Market>>,

    #[account(
        mut,
        has_one = market
    )]
    pub trader: Box<Account<'info, Trader>>,

    #[account(
        mut,
        has_one = market,
        constraint =
            maker.key() != trader.key()
                @ PerpsError::SelfTrade
    )]
    pub maker: Box<Account<'info, Trader>>,

    #[account(has_one = market)]
    pub oracle: Account<'info, Oracle>, 
    } */






