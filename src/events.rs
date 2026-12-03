use anchor_lang::prelude::*;
use crate::state::Side;

#[event]
pub struct MarketInitialized {
    pub market: Pubkey,
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub oracle: Pubkey,
    pub initial_price: u64,
    pub timestamp: i64,
}

#[event]
pub struct OracleUpdated {
    pub market: Pubkey,
    pub publisher: Pubkey,
    pub price: u64,
    pub confidence_bps: u16,
    pub slot: u64,
    pub timestamp: i64,
    pub mock: bool,
}

#[event]
pub struct CollateralChanged {
    pub market: Pubkey,
    pub trader: Pubkey,
    pub amount: u64,
    pub deposit: bool,
    pub cash_after: i128,
}

#[event]
pub struct OrderPlaced {
    pub market: Pubkey,
    pub trader: Pubkey,
    pub order_id: u64,
    pub side: Side,
    pub price: u64,
    pub quantity: u64,
    pub expires_at: i64,
}

#[event]
pub struct OrderCanceled {
    pub market: Pubkey,
    pub trader: Pubkey,
    pub order_id: u64,
    pub remaining: u64,
    pub pruned: bool,
}

#[event]
pub struct TradeExecuted {
    pub market: Pubkey,
    pub execution_id: u64,
    pub trader: Pubkey,
    pub counterparty: Pubkey,
    pub venue: u8,
    pub order_id: u64,
    pub side: Side,
    pub quantity: u64,
    pub quote_amount: u128,
    pub fee: u128,
    pub position_after: i64,
    pub reference_price: u64,
    pub timestamp: i64,
}

#[event]
pub struct FundingUpdated {
    pub market: Pubkey,
    pub mark_price: u64,
    pub index_price: u64,
    pub funding_per_lot: i128,
    pub cumulative_index: i128,
    pub timestamp: i64,
}

#[event]
pub struct FundingSettled {
    pub trader: Pubkey,
    pub payment: i128,
    pub cumulative_index: i128,
}

#[event]
pub struct PositionLiquidated {
    pub market: Pubkey,
    pub trader: Pubkey,
    pub liquidator: Pubkey,
    pub quantity: u64,
    pub reference_price: u64,
    pub penalty: u128,
    pub remaining_position: i64,
    pub bad_debt: u128,
}

#[event]
pub struct InsuranceUpdated {
    pub market: Pubkey,
    pub insurance_balance: u128,
    pub bad_debt: u128,
    pub amm_cash: i128,
}

#[event]
pub struct AgentConfigured {
    pub trader: Pubkey,
    pub delegate: Pubkey,
    pub expires_at: i64,
    pub max_trade: u64,
    pub max_position: u64,
    pub reduce_only: bool,
}

#[event]
pub struct MarketPauseChanged {
    pub market: Pubkey,
    pub paused: bool,
}