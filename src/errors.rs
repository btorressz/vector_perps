use anchor_lang::prelude::*;

#[error_code]
pub enum PerpsError {
    #[msg("Unauthorized operation")]
    Unauthorized,

    #[msg("Arithmetic overflow or underflow")]
    MathOverflow,

    #[msg("Division by zero")]
    DivisionByZero,

    #[msg("Invalid quantity")]
    InvalidQuantity,

    #[msg("Invalid price")]
    InvalidPrice,

    #[msg("Invalid collateral mint")]
    InvalidMint,

    #[msg("Market is paused")]
    MarketPaused,

    #[msg("Oracle data is stale")]
    OracleStale,

    #[msg("Oracle timestamp is invalid")]
    OracleTimestamp,

    #[msg("Oracle confidence is outside permitted bounds")]
    OracleConfidence,

    #[msg("Oracle price change exceeds the permitted limit")]
    OracleDeviation,

    #[msg("Execution price deviates excessively from the oracle")]
    ExecutionDeviation,

    #[msg("Insufficient initial or maintenance margin")]
    InsufficientMargin,

    #[msg("Insufficient collateral")]
    InsufficientCollateral,

    #[msg("Position limit exceeded")]
    PositionLimit,

    #[msg("Market open interest limit exceeded")]
    OpenInterestLimit,

    #[msg("Invalid virtual reserve configuration")]
    InvalidReserves,

    #[msg("Insufficient virtual liquidity")]
    InsufficientLiquidity,

    #[msg("Slippage limit exceeded")]
    SlippageExceeded,

    #[msg("A better execution venue is available")]
    BetterVenueAvailable,

    #[msg("Quantity must not exceed the available routing slice")]
    RoutingSliceTooLarge,

    #[msg("Order book capacity exceeded")]
    BookFull,

    #[msg("Order does not exist")]
    OrderNotFound,

    #[msg("Trader already has an active resting order")]
    ActiveOrderExists,

    #[msg("Order expiration is invalid")]
    InvalidExpiration,

    #[msg("Order has expired")]
    OrderExpired,

    #[msg("Self trading is prohibited")]
    SelfTrade,

    #[msg("Order does not have price-time priority")]
    OrderPriority,

    #[msg("Post-only order would cross the order book")]
    PostOnlyWouldCross,

    #[msg("Order does not qualify for pruning")]
    OrderStillValid,

    #[msg("Funding interval has not elapsed")]
    FundingTooEarly,

    #[msg("Position is not eligible for liquidation")]
    NotLiquidatable,

    #[msg("Partial liquidation does not restore margin health")]
    InsufficientLiquidation,

    #[msg("Position is not open")]
    NoPosition,

    #[msg("Agent authorization has expired")]
    AgentExpired,

    #[msg("Agent trade limit exceeded")]
    AgentTradeLimit,

    #[msg("Agent position limit exceeded")]
    AgentPositionLimit,

    #[msg("Agent may only reduce existing exposure")]
    AgentReduceOnly,

    #[msg("Invalid agent configuration")]
    InvalidAgent,

    #[msg("Market has unresolved bad debt")]
    UnresolvedBadDebt,

    #[msg("Withdrawals require a fully flat market")]
    MarketNotFlat,

    #[msg("Vault has insufficient backing")]
    InsufficientVaultBalance,

    #[msg("AMM backstop has insufficient margin")]
    AmmInsufficientMargin,

    #[msg("Invalid account relationship")]
    InvalidAccount,
}