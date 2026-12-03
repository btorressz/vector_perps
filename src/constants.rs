pub const BPS: u128 = 10_000;
pub const QUOTE_DECIMALS: u8 = 6;
pub const QUOTE_SCALE: u64 = 1_000_000;

pub const MAX_PRICE: u64 = 1_000_000_000_000;
pub const MIN_PRICE: u64 = 100;

pub const INITIAL_MARGIN_BPS: u128 = 2_000;
pub const MAINTENANCE_MARGIN_BPS: u128 = 1_000;
pub const TAKER_FEE_BPS: u128 = 10;
pub const LIQUIDATION_FEE_BPS: u128 = 100;

pub const MAX_POSITION_LOTS: u64 = 10_000;
pub const MAX_TRADE_LOTS: u64 = 1_000;
pub const MAX_OPEN_INTEREST_LOTS: u64 = 100_000;
pub const MAX_BOOK_ORDERS: usize = 32;

pub const INITIAL_VIRTUAL_BASE: u64 = 100_000;
pub const MIN_VIRTUAL_BASE: u64 = 10_000;
pub const MAX_VIRTUAL_BASE: u64 = 1_000_000;

pub const MAX_ORACLE_AGE_SECONDS: i64 = 120;
pub const MAX_CONFIDENCE_BPS: u16 = 100;
pub const MAX_ORACLE_CHANGE_BPS: u128 = 2_000;
pub const MAX_EXECUTION_DEVIATION_BPS: u128 = 2_000;

pub const FUNDING_INTERVAL_SECONDS: i64 = 60;
pub const MAX_FUNDING_BPS: u128 = 10;
pub const FUNDING_DAMPENER: i128 = 8;

pub const MAX_ORDER_LIFETIME_SECONDS: i64 = 3_600;
pub const MAX_AGENT_LIFETIME_SECONDS: i64 = 86_400;

pub const MARKET_SEED: &[u8] = b"market";
pub const ORACLE_SEED: &[u8] = b"oracle";
pub const TRADER_SEED: &[u8] = b"trader";
pub const VAULT_SEED: &[u8] = b"vault";

pub const NO_ORDER: u64 = 0;
pub const PROTOCOL_VERSION: u8 = 1;

pub const VENUE_VAMM: u8 = 0;
pub const VENUE_CLOB: u8 = 1;
pub const VENUE_LIQUIDATION: u8 = 2;