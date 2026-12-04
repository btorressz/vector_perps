# VectorPerps

### Hybrid Virtual AMM + Central Limit Order Book Perpetual Futures Protocol on Solana

**VectorPerps** is an experimental perpetual futures trading protocol built on Solana using Rust and the Anchor framework. It combines a virtual automated market maker (vAMM), an on-chain central limit order book (CLOB), hybrid execution routing, collateral accounting, funding payments, margin management, liquidations, insurance accounting, and permissioned trading agents.

The objective is to research and develop a self-contained derivatives execution protocol that supports multiple liquidity models while maintaining explicit position accounting, deterministic risk controls, and transparent on-chain execution.

VectorPerps is designed for development and testing on Solana devnet using mock oracle prices and test collateral.

> **Development status:** Research prototype. Rust compilation has succeeded in Solana Playground. Devnet deployment and end-to-end integration acceptance remain unverified because deployment is currently failing with an sBPF executable-version compatibility error.
>
> **Not production-ready.** Do not use with real funds or production collateral.

---

## 1. Protocol Overview

Traditional perpetual futures exchanges typically rely on a particular execution model, such as an order book or an AMM.

VectorPerps explores a hybrid architecture where both can operate within the same perpetual futures market.

Its two trading venues are:

- **Virtual AMM:** Constant-product virtual reserves provide programmatic trade quotations.
- **Central Limit Order Book:** Traders post limit orders that can be filled by other traders.

A routing layer compares executable quotations and enforces the appropriate venue-selection rules.

The protocol also maintains trader positions, collateral balances, AMM counterparty exposure, insurance reserves, and funding obligations.

### Architecture

```text
                    VECTORPERPS
              Hybrid Perpetuals Protocol
                          |
            +-------------+-------------+
            |                           |
     Trading Interface           Trading Agents
       (TypeScript)               (Delegated)
            |                           |
            +-------------+-------------+
                          |
                    Anchor Program
                          |
                Execution & Routing
                          |
             +------------+------------+
             |                         |
       Virtual AMM                 On-Chain CLOB
     Constant Product             Limit Orders
     Virtual Reserves             Price Priority
             |                         |
             +------------+------------+
                          |
                    Position Engine
                          |
             +------------+------------+
             |            |            |
           Margin       Funding     Liquidation
             |            |            |
             +------------+------------+
                          |
                  Clearing & Insurance
                          |
                   SPL Token Vault
```

---

## 2. Implemented Components

### Hybrid Liquidity Engine

VectorPerps implements two execution paths.

**Virtual AMM (`vamm.rs`)**

- Constant-product virtual reserve model.
- Buy and sell quotations.
- Deterministic reserve updates.
- Price-impact calculations.
- Invariant-preserving rounding.
- Virtual reserve bounds.
- Administrative recentering when the market is flat.

The vAMM uses virtual reserves for pricing. These reserves are not physical tokens held in the collateral vault.

**Central Limit Order Book (`clob.rs`)**

- On-chain resting limit orders.
- Bid and ask execution.
- Price-priority selection.
- Order IDs and expiration timestamps.
- Partial and complete fills.
- Order cancellation.
- Invalid or expired order pruning.
- Self-trade prevention.
- Post-only crossing checks.
- A maximum of 32 resting orders per market.

The current implementation permits one active resting order per trader.

### Hybrid Execution Routing

The routing engine (`routing.rs`) compares CLOB execution prices against executable vAMM quotations.

It includes:

- Venue price comparison.
- Buy-side and sell-side execution checks.
- Price-limit enforcement.
- Oracle-deviation validation.
- AMM risk checks.
- Best-order enforcement.
- Rejection of routes that bypass a better available venue.

**Current limitation:** Routing is single-slice and instruction-driven. It does not yet implement a complete multi-order smart execution algorithm or automatic splitting across liquidity venues.

### Position and Clearing Engine

The protocol tracks:

- Long and short positions.
- Signed trader positions.
- Entry cost basis.
- Realized and unrealized P&L calculations.
- Trader clearing cash.
- Explicit AMM counterparty positions.
- Aggregate open interest.
- Trading fees.
- Position conservation checks.
- Execution sequence identifiers and emitted events.

The position engine separates trading exposure from physical collateral movement.

### Margin and Risk Management

VectorPerps includes deterministic margin calculations and trade validation.

Current controls include:

- Initial margin requirements.
- Maintenance margin requirements.
- Equity calculations.
- Available margin calculations.
- Maximum trade size.
- Maximum position size.
- Aggregate open-interest limits.
- Price and slippage protection.
- Oracle deviation checks.
- AMM counterparty margin checks.
- Administrative market pause controls.

These controls are implemented in source code; complete adversarial and on-chain validation remains pending.

### Funding Engine

The funding module (`funding.rs`) calculates periodic payments using the relationship between the vAMM mark price and the oracle reference price.

Features include:

- Positive and negative funding calculations.
- Configurable-in-code funding interval.
- Funding-rate damping and caps.
- Cumulative funding index.
- Trader funding checkpoints.
- Lazy trader settlement.
- Explicit AMM funding accounting.
- Funding update and settlement events.

The current model uses discrete funding observations rather than reconstructing historical rates for missed periods.

### Liquidation Engine

The liquidation module (`liquidation.rs`) supports:

- Maintenance-margin breach detection.
- Position-size validation.
- Partial or full liquidation requests.
- Resting-order cancellation during liquidation.
- Oracle-reference-priced liquidation against the AMM counterparty.
- Liquidation penalties.
- Insurance loss absorption.
- Bad-debt tracking.
- Market pausing when required by the implemented risk rules.
- Liquidation execution events.

The current model is a research implementation, not a production liquidation system. It does not include a liquidation auction, external liquidator reward mechanism, or automated deleveraging.

### Insurance and Loss Accounting

The insurance module (`insurance.rs`) includes:

- AMM capitalization.
- Insurance reserve funding.
- Trading fee allocation.
- Loss absorption using available insurance.
- Uncovered bad-debt recording.
- Bad-debt repayment priority for incoming insurance funds.
- Administrative pause behavior when uncovered losses occur.

Additional market-wide solvency validation and stress testing are planned.

### Permissioned Trading Agents

VectorPerps includes an on-chain delegated trading authorization model.

Wallet owners can authorize another public key to execute trades with defined restrictions.

Supported controls:

- Authorized delegate public key.
- Delegation expiration.
- Maximum trade quantity.
- Maximum permitted position size.
- Reduce-only mode.
- Authorization revocation.

This provides an execution permission layer for future deterministic, heuristic, and predictive trading agents.

**Important:** The repository implements delegated trading controls, not a complete autonomous strategy runtime or on-chain predictive model. Such strategies would require separate execution infrastructure.

### Mock Oracle

The prototype includes a manually updated mock oracle.

It tracks:

- Reference price.
- Publisher authority.
- Confidence bounds.
- Update slot and timestamp.
- Price-change limits.
- Staleness validation.

The mock oracle is intended for devnet research. It is not equivalent to a production-grade external oracle network.

---

## 3. Technology Stack

| Layer | Technology |
|---|---|
| Blockchain | Solana |
| Smart contracts | Rust |
| Framework | Anchor-compatible Rust |
| Tested build environment | Anchor 0.29.0 |
| Token standard | Classic SPL Token |
| Client | TypeScript |
| Testing | Anchor TypeScript / Mocha |
| Development environment | Solana Playground |
| Target network | Solana devnet |
| Price data | Mock oracle |
| Collateral | Mock six-decimal SPL token |

The repository currently relies on Solana Playground for its build configuration. It does not contain a standalone `Cargo.toml`, `Cargo.lock`, or `Anchor.toml`.

---

## 4. Repository Structure

```text
vector_perps/
|
├── README.md
|
├── src/
│   ├── lib.rs
│   ├── contexts.rs
│   ├── accounts.rs
│   ├── constants.rs
│   ├── state.rs
│   ├── errors.rs
│   ├── events.rs
│   │
│   ├── vamm.rs
│   ├── clob.rs
│   ├── routing.rs
│   ├── matching.rs
│   │
│   ├── positions.rs
│   ├── margin.rs
│   ├── risk.rs
│   ├── funding.rs
│   ├── liquidation.rs
│   │
│   ├── collateral.rs
│   ├── settlement.rs
│   ├── insurance.rs
│   │
│   ├── oracle.rs
│   ├── agents.rs
│   ├── security.rs
│   └── math.rs
|
├── client/
│   └── client.ts
|
└── tests/
    └── anchor.test.ts
```

`contexts.rs` contains the active Anchor account contexts. `accounts.rs` remains a legacy, commented-out file.

### Module Responsibilities

| Module | Responsibility |
|---|---|
| `lib.rs` | Anchor instruction handlers |
| `contexts.rs` | Account constraints and validation |
| `state.rs` | Market, trader, oracle, and order state |
| `vamm.rs` | Virtual AMM pricing |
| `clob.rs` | Resting limit-order management |
| `routing.rs` | Hybrid venue selection |
| `matching.rs` | Trade execution |
| `positions.rs` | Position and P&L calculations |
| `margin.rs` | Equity and margin requirements |
| `risk.rs` | Execution and exposure limits |
| `funding.rs` | Funding calculations and settlement |
| `liquidation.rs` | Undercollateralized position handling |
| `collateral.rs` | SPL Token transfers |
| `settlement.rs` | Execution records and clearing checks |
| `insurance.rs` | Insurance and bad-debt accounting |
| `oracle.rs` | Mock reference-price updates |
| `agents.rs` | Delegated trading permissions |
| `security.rs` | Authorization and validation helpers |
| `math.rs` | Checked arithmetic |
| `errors.rs` | Protocol errors |
| `events.rs` | On-chain events |
| `constants.rs` | Protocol parameters |

---

## 5. Protocol Instructions

VectorPerps exposes 19 Anchor program instructions.

| Instruction | Description |
|---|---|
| `initialize_market` | Create a perpetual futures market |
| `initialize_trader` | Initialize a trader account |
| `update_oracle` | Update the mock oracle |
| `deposit_collateral` | Deposit collateral |
| `withdraw_collateral` | Withdraw eligible collateral |
| `fund_market` | Fund AMM capital or insurance |
| `set_market_paused` | Pause or resume the market |
| `recenter_vamm` | Recenter virtual reserves |
| `quote_vamm` | Simulate a vAMM quote |
| `trade_vamm` | Execute a vAMM trade |
| `place_limit_order` | Post a CLOB limit order |
| `trade_book` | Execute against a resting order |
| `cancel_order` | Cancel a resting order |
| `prune_order` | Remove an invalid or expired order |
| `update_funding` | Update the cumulative funding index |
| `settle_funding` | Settle trader funding |
| `liquidate` | Liquidate an undercollateralized position |
| `configure_agent` | Set delegated trading permissions |
| `revoke_agent` | Revoke delegated trading permissions |

---
