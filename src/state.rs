use anchor_lang::prelude::*;
use crate::constants::*;

#[derive(
    AnchorSerialize,
    AnchorDeserialize,
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq
)]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    pub fn opposite(self) -> Self {
        match self {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        }
    }

    pub fn sign(self) -> i128 {
        match self {
            Side::Buy => 1,
            Side::Sell => -1,
        }
    }
}

#[derive(
    AnchorSerialize,
    AnchorDeserialize,
    Clone,
    Copy,
    Debug
)]
pub struct BookOrder {
    pub id: u64,
    pub trader: Pubkey,
    pub side: Side,
    pub price: u64,
    pub remaining: u64,
    pub created_at: i64,
    pub expires_at: i64,
}

#[account]
pub struct Market {
    pub version: u8,
    pub bump: u8,
    pub market_id: u64,

    pub admin: Pubkey,
    pub mint: Pubkey,
    pub vault: Pubkey,
    pub oracle: Pubkey,

    pub paused: bool,

    // Virtual pricing reserves, not physical assets.
    pub virtual_base: u64,
    pub virtual_quote: u128,

    // Explicit AMM counterparty accounting.
    pub amm_position: i64,
    pub amm_cash: i128,

    pub insurance_balance: u128,
    pub bad_debt: u128,

    // Aggregate trader exposure.
    pub long_lots: u64,
    pub short_lots: u64,

    pub funding_index: i128,
    pub last_funding_ts: i64,

    pub next_order_id: u64,
    pub next_execution_id: u64,

    pub orders: Vec<BookOrder>,
}

impl Market {
    pub const SPACE: usize = 8 + 8_192;

    pub fn initialize(
        &mut self,
        bump: u8,
        market_id: u64,
        admin: Pubkey,
        mint: Pubkey,
        vault: Pubkey,
        oracle: Pubkey,
        price: u64,
        now: i64,
    ) {
        self.version = PROTOCOL_VERSION;
        self.bump = bump;
        self.market_id = market_id;
        self.admin = admin;
        self.mint = mint;
        self.vault = vault;
        self.oracle = oracle;
        self.paused = false;

        self.virtual_base = INITIAL_VIRTUAL_BASE;
        self.virtual_quote =
            u128::from(INITIAL_VIRTUAL_BASE)
            * u128::from(price);

        self.amm_position = 0;
        self.amm_cash = 0;
        self.insurance_balance = 0;
        self.bad_debt = 0;

        self.long_lots = 0;
        self.short_lots = 0;

        self.funding_index = 0;
        self.last_funding_ts = now;

        self.next_order_id = 1;
        self.next_execution_id = 1;
        self.orders = Vec::new();
    }

    pub fn is_flat(&self) -> bool {
        self.long_lots == 0
            && self.short_lots == 0
            && self.amm_position == 0
    }
}

#[account]
pub struct Trader {
    pub version: u8,
    pub bump: u8,

    pub market: Pubkey,
    pub owner: Pubkey,

    // Signed clearing cash.
    // Equity = cash + signed position * reference price.
    pub cash: i128,

    // Positive = long, negative = short.
    pub position: i64,

    // Absolute quote cost basis of the remaining position.
    pub entry_quote: u128,

    pub realized_pnl: i128,
    pub funding_paid: i128,
    pub fees_paid: u128,
    pub funding_checkpoint: i128,

    pub active_order: u64,

    // Restricted trading delegation.
    pub delegate: Pubkey,
    pub delegate_expires_at: i64,
    pub delegate_max_trade: u64,
    pub delegate_max_position: u64,
    pub delegate_reduce_only: bool,
}

impl Trader {
    pub const SPACE: usize = 8 + 512;

    pub fn initialize(
        &mut self,
        bump: u8,
        market: Pubkey,
        owner: Pubkey,
        funding_index: i128,
    ) {
        self.version = PROTOCOL_VERSION;
        self.bump = bump;
        self.market = market;
        self.owner = owner;

        self.cash = 0;
        self.position = 0;
        self.entry_quote = 0;
        self.realized_pnl = 0;
        self.funding_paid = 0;
        self.fees_paid = 0;
        self.funding_checkpoint = funding_index;

        self.active_order = NO_ORDER;

        self.delegate = Pubkey::default();
        self.delegate_expires_at = 0;
        self.delegate_max_trade = 0;
        self.delegate_max_position = 0;
        self.delegate_reduce_only = false;
    }

    pub fn absolute_position(&self) -> u64 {
        self.position.unsigned_abs()
    }
}

#[account]
pub struct Oracle {
    pub market: Pubkey,
    pub publisher: Pubkey,
    pub bump: u8,

    pub price: u64,
    pub confidence_bps: u16,

    pub last_updated_slot: u64,
    pub last_updated_ts: i64,

    // This prototype deliberately does not claim
    // independently verified reference prices.
    pub mock: bool,
}

impl Oracle {
    pub const SPACE: usize = 8 + 160;
}