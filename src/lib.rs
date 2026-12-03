use anchor_lang::prelude::*;

pub mod contexts;
pub mod agents;
pub mod clob;
pub mod collateral;
pub mod constants;
pub mod errors;
pub mod events;
pub mod funding;
pub mod insurance;
pub mod liquidation;
pub mod margin;
pub mod matching;
pub mod math;
pub mod oracle;
pub mod positions;
pub mod risk;
pub mod routing;
pub mod security;
pub mod settlement;
pub mod state;
pub mod vamm;

pub use contexts::*;
pub use state::Side;

use constants::*;
use errors::PerpsError;
use events::*;

// Replace with your Solana Playground program ID.
declare_id!("7bJANd5y46TBkahH8FbjfV511aL3ZS7k6PKNygKXnpd4");

#[program]
pub mod vector_perps {
    use super::*;

    // =====================================================
    // MARKET INITIALIZATION
    // =====================================================

    pub fn initialize_market(
        ctx: Context<InitializeMarket>,
        market_id: u64,
        initial_price: u64,
        confidence_bps: u16,
    ) -> Result<()> {
        security::validate_price(initial_price)?;

        require!(
            ctx.accounts.mint.decimals == QUOTE_DECIMALS,
            PerpsError::InvalidMint
        );

        let clock = Clock::get()?;

        let market_key = ctx.accounts.market.key();
        let oracle_key = ctx.accounts.oracle.key();
        let admin_key = ctx.accounts.admin.key();
        let mint_key = ctx.accounts.mint.key();
        let vault_key = ctx.accounts.vault.key();

        ctx.accounts.market.initialize(
            ctx.bumps.market,
            market_id,
            admin_key,
            mint_key,
            vault_key,
            oracle_key,
            initial_price,
            clock.unix_timestamp,
        );

        oracle::initialize(
            &mut ctx.accounts.oracle,
            market_key,
            admin_key,
            ctx.bumps.oracle,
            initial_price,
            confidence_bps,
            &clock,
        )?;

        emit!(MarketInitialized {
            market: market_key,
            admin: admin_key,
            mint: mint_key,
            oracle: oracle_key,
            initial_price,
            timestamp: clock.unix_timestamp,
        });

        Ok(())
    }

    // =====================================================
    // TRADER INITIALIZATION
    // =====================================================

    pub fn initialize_trader(
        ctx: Context<InitializeTrader>,
    ) -> Result<()> {
        let market_key = ctx.accounts.market.key();
        let owner_key = ctx.accounts.owner.key();

        ctx.accounts.trader.initialize(
            ctx.bumps.trader,
            market_key,
            owner_key,
            ctx.accounts.market.funding_index,
        );

        Ok(())
    }

    // =====================================================
    // MOCK ORACLE
    // =====================================================

    pub fn update_oracle(
        ctx: Context<AdminMarketOracle>,
        price: u64,
        confidence_bps: u16,
    ) -> Result<()> {
        let clock = Clock::get()?;

        oracle::update(
            &mut ctx.accounts.oracle,
            ctx.accounts.admin.key(),
            price,
            confidence_bps,
            &clock,
        )
    }

    // =====================================================
    // COLLATERAL DEPOSITS
    // =====================================================

    pub fn deposit_collateral(
        ctx: Context<TraderCollateral>,
        amount: u64,
    ) -> Result<()> {
        let trader_key = ctx.accounts.trader.key();
        let market_key = ctx.accounts.market.key();

        funding::settle_trader(
            &mut ctx.accounts.trader,
            trader_key,
            &ctx.accounts.market,
        )?;

        collateral::transfer_in(
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.user_token_account
                .to_account_info(),
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.owner.to_account_info(),
            amount,
            ctx.accounts.mint.decimals,
        )?;

        collateral::credit_trader(
            &mut ctx.accounts.trader,
            amount,
        )?;

        emit!(CollateralChanged {
            market: market_key,
            trader: trader_key,
            amount,
            deposit: true,
            cash_after: ctx.accounts.trader.cash,
        });

        Ok(())
    }

    // =====================================================
    // COLLATERAL WITHDRAWALS
    // =====================================================

    pub fn withdraw_collateral(
        ctx: Context<TraderCollateral>,
        amount: u64,
    ) -> Result<()> {
        let trader_key = ctx.accounts.trader.key();
        let market_key = ctx.accounts.market.key();

        funding::settle_trader(
            &mut ctx.accounts.trader,
            trader_key,
            &ctx.accounts.market,
        )?;

        collateral::validate_withdrawal(
            &ctx.accounts.market,
            &ctx.accounts.trader,
            amount,
            ctx.accounts.vault.amount,
        )?;

        collateral::transfer_out(
            &ctx.accounts.market,
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.user_token_account
                .to_account_info(),
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.market.to_account_info(),
            amount,
            ctx.accounts.mint.decimals,
        )?;

        collateral::debit_trader(
            &mut ctx.accounts.trader,
            amount,
        )?;

        emit!(CollateralChanged {
            market: market_key,
            trader: trader_key,
            amount,
            deposit: false,
            cash_after: ctx.accounts.trader.cash,
        });

        Ok(())
    }

    // =====================================================
    // AMM AND INSURANCE BACKSTOP FUNDING
    // =====================================================

    pub fn fund_market(
        ctx: Context<FundMarket>,
        amount: u64,
        fund_amm: bool,
    ) -> Result<()> {
        collateral::transfer_in(
            ctx.accounts.token_program.to_account_info(),
            ctx.accounts.source.to_account_info(),
            ctx.accounts.vault.to_account_info(),
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.contributor.to_account_info(),
            amount,
            ctx.accounts.mint.decimals,
        )?;

        insurance::fund_backstop(
            &mut ctx.accounts.market,
            amount,
            fund_amm,
        )?;

        insurance::emit_state(
            &ctx.accounts.market,
            ctx.accounts.market.key(),
        );

        Ok(())
    }

    // =====================================================
    // MARKET CIRCUIT BREAKER
    // =====================================================

    pub fn set_market_paused(
        ctx: Context<AdminMarketOracle>,
        paused: bool,
    ) -> Result<()> {
        if !paused {
            require!(
                ctx.accounts.market.bad_debt == 0,
                PerpsError::UnresolvedBadDebt
            );

            let clock = Clock::get()?;

            let reference_price = oracle::read(
                &ctx.accounts.oracle,
                &clock,
            )?;

            let equity = margin::amm_equity(
                &ctx.accounts.market,
                reference_price,
            )?;

            let required = margin::initial_margin(
                ctx.accounts.market.amm_position,
                reference_price,
            )?;

            require!(
                equity >= math::to_signed(required)?,
                PerpsError::AmmInsufficientMargin
            );
        }

        ctx.accounts.market.paused = paused;

        emit!(MarketPauseChanged {
            market: ctx.accounts.market.key(),
            paused,
        });

        Ok(())
    }

    // =====================================================
    // VIRTUAL RESERVE RECENTERING
    // =====================================================

    pub fn recenter_vamm(
        ctx: Context<AdminMarketOracle>,
    ) -> Result<()> {
        let clock = Clock::get()?;

        let reference_price = oracle::read(
            &ctx.accounts.oracle,
            &clock,
        )?;

        vamm::recenter(
            &mut ctx.accounts.market,
            reference_price,
        )
    }

    // =====================================================
    // READ-ONLY VAMM QUOTING
    // =====================================================

    pub fn quote_vamm(
        ctx: Context<ReadMarket>,
        side: Side,
        quantity: u64,
        limit_price: u64,
    ) -> Result<u128> {
        let clock = Clock::get()?;

        security::require_active_market(
            &ctx.accounts.market,
        )?;

        security::validate_price(limit_price)?;

        let reference_price = oracle::read(
            &ctx.accounts.oracle,
            &clock,
        )?;

        let quote = routing::executable_vamm_quote(
            &ctx.accounts.market,
            side,
            quantity,
            limit_price,
            reference_price,
        )?;

        Ok(quote.quote_amount)
    }

    // =====================================================
    // VIRTUAL AMM EXECUTION
    // =====================================================

    pub fn trade_vamm(
        ctx: Context<TradeVamm>,
        side: Side,
        quantity: u64,
        limit_price: u64,
    ) -> Result<()> {
        let clock = Clock::get()?;

        let market_key = ctx.accounts.market.key();
        let trader_key = ctx.accounts.trader.key();
        let authority = ctx.accounts.authority.key();

        let reference_price = oracle::read(
            &ctx.accounts.oracle,
            &clock,
        )?;

        matching::execute_vamm(
            &mut ctx.accounts.market,
            market_key,
            &mut ctx.accounts.trader,
            trader_key,
            authority,
            side,
            quantity,
            limit_price,
            reference_price,
            clock.unix_timestamp,
        )?;

        Ok(())
    }

    // =====================================================
    // LIMIT ORDER PLACEMENT
    // =====================================================

    pub fn place_limit_order(
        ctx: Context<OwnerTraderOracle>,
        side: Side,
        price: u64,
        quantity: u64,
        expires_at: i64,
    ) -> Result<()> {
        let clock = Clock::get()?;

        let market_key = ctx.accounts.market.key();
        let trader_key = ctx.accounts.trader.key();

        let reference_price = oracle::read(
            &ctx.accounts.oracle,
            &clock,
        )?;

        funding::settle_trader(
            &mut ctx.accounts.trader,
            trader_key,
            &ctx.accounts.market,
        )?;

        clob::place_order(
            &mut ctx.accounts.market,
            market_key,
            &mut ctx.accounts.trader,
            trader_key,
            side,
            price,
            quantity,
            expires_at,
            reference_price,
            clock.unix_timestamp,
        )?;

        Ok(())
    }

    // =====================================================
    // CENTRAL LIMIT ORDER BOOK EXECUTION
    // =====================================================

    pub fn trade_book(
        ctx: Context<TradeBook>,
        order_id: u64,
        side: Side,
        quantity: u64,
        limit_price: u64,
    ) -> Result<()> {
        let clock = Clock::get()?;

        let market_key = ctx.accounts.market.key();
        let trader_key = ctx.accounts.trader.key();
        let maker_key = ctx.accounts.maker.key();
        let authority = ctx.accounts.authority.key();

        let reference_price = oracle::read(
            &ctx.accounts.oracle,
            &clock,
        )?;

        matching::execute_book(
            &mut ctx.accounts.market,
            market_key,
            &mut ctx.accounts.trader,
            trader_key,
            &mut ctx.accounts.maker,
            maker_key,
            authority,
            order_id,
            side,
            quantity,
            limit_price,
            reference_price,
            clock.unix_timestamp,
        )?;

        Ok(())
    }

    // =====================================================
    // ORDER CANCELLATION
    // =====================================================

    pub fn cancel_order(
        ctx: Context<OwnerTrader>,
        order_id: u64,
    ) -> Result<()> {
        let market_key = ctx.accounts.market.key();
        let trader_key = ctx.accounts.trader.key();

        clob::cancel_order(
            &mut ctx.accounts.market,
            market_key,
            &mut ctx.accounts.trader,
            trader_key,
            order_id,
            false,
        )
    }

    // =====================================================
    // PERMISSIONLESS INVALID ORDER PRUNING
    // =====================================================

    pub fn prune_order(
        ctx: Context<KeeperTrader>,
    ) -> Result<()> {
        let clock = Clock::get()?;

        let market_key = ctx.accounts.market.key();
        let trader_key = ctx.accounts.trader.key();
        let order_id = ctx.accounts.trader.active_order;

        let order = clob::get_order(
            &ctx.accounts.market,
            order_id,
        )?;

        // Expired orders can be removed even when
        // the oracle is temporarily unavailable.
        if order.expires_at > clock.unix_timestamp {
            let reference_price = oracle::read(
                &ctx.accounts.oracle,
                &clock,
            )?;

            funding::settle_trader(
                &mut ctx.accounts.trader,
                trader_key,
                &ctx.accounts.market,
            )?;

            require!(
                clob::can_prune(
                    &ctx.accounts.market,
                    &ctx.accounts.trader,
                    trader_key,
                    reference_price,
                    clock.unix_timestamp,
                )?,
                PerpsError::OrderStillValid
            );
        }

        clob::cancel_order(
            &mut ctx.accounts.market,
            market_key,
            &mut ctx.accounts.trader,
            trader_key,
            order_id,
            true,
        )
    }

    // =====================================================
    // MARKET FUNDING INDEX UPDATE
    // =====================================================

    pub fn update_funding(
        ctx: Context<MarketOracle>,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let market_key = ctx.accounts.market.key();

        let reference_price = oracle::read(
            &ctx.accounts.oracle,
            &clock,
        )?;

        funding::update(
            &mut ctx.accounts.market,
            market_key,
            reference_price,
            clock.unix_timestamp,
        )?;

        Ok(())
    }

    // =====================================================
    // TRADER FUNDING SETTLEMENT
    // =====================================================

    pub fn settle_funding(
        ctx: Context<KeeperTrader>,
    ) -> Result<()> {
        let trader_key = ctx.accounts.trader.key();

        funding::settle_trader(
            &mut ctx.accounts.trader,
            trader_key,
            &ctx.accounts.market,
        )?;

        Ok(())
    }

    // =====================================================
    // PERMISSIONLESS POSITION LIQUIDATION
    // =====================================================

    pub fn liquidate(
        ctx: Context<KeeperTrader>,
        quantity: u64,
    ) -> Result<()> {
        let clock = Clock::get()?;

        let market_key = ctx.accounts.market.key();
        let trader_key = ctx.accounts.trader.key();
        let liquidator_key = ctx.accounts.keeper.key();

        let reference_price = oracle::read(
            &ctx.accounts.oracle,
            &clock,
        )?;

        liquidation::execute(
            &mut ctx.accounts.market,
            market_key,
            &mut ctx.accounts.trader,
            trader_key,
            liquidator_key,
            quantity,
            reference_price,
            clock.unix_timestamp,
        )?;

        Ok(())
    }

    // =====================================================
    // AUTONOMOUS AGENT AUTHORIZATION
    // =====================================================

    pub fn configure_agent(
        ctx: Context<OwnerTrader>,
        delegate: Pubkey,
        expires_at: i64,
        max_trade: u64,
        max_position: u64,
        reduce_only: bool,
    ) -> Result<()> {
        let clock = Clock::get()?;

        let trader_key = ctx.accounts.trader.key();
        let owner_key = ctx.accounts.owner.key();

        agents::configure(
            &mut ctx.accounts.trader,
            trader_key,
            owner_key,
            delegate,
            expires_at,
            max_trade,
            max_position,
            reduce_only,
            clock.unix_timestamp,
        )
    }

    // =====================================================
    // AGENT REVOCATION
    // =====================================================

    pub fn revoke_agent(
        ctx: Context<OwnerTrader>,
    ) -> Result<()> {
        let trader_key = ctx.accounts.trader.key();
        let owner_key = ctx.accounts.owner.key();

        agents::revoke(
            &mut ctx.accounts.trader,
            trader_key,
            owner_key,
        )
    }
}
