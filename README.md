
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

## 6. Current Protocol Parameters

The following values are defined in `src/constants.rs`.

| Parameter | Value |
|---|---|
| Initial margin | 20% |
| Maintenance margin | 10% |
| Taker fee | 0.10% |
| Liquidation fee ceiling | 1% |
| Funding update interval | 60 seconds |
| Maximum funding-rate magnitude | 0.10% per update |
| Maximum trade size | 1,000 lots |
| Maximum position size | 10,000 lots |
| Maximum aggregate long/short exposure | 100,000 lots per side |
| Maximum resting CLOB orders | 32 |
| Oracle maximum age | 120 seconds |
| Oracle confidence maximum | 1% |
| Maximum oracle update change | 20% |
| Maximum execution deviation | 20% |
| Maximum limit-order lifetime | 1 hour |
| Maximum agent authorization lifetime | 24 hours |
| Collateral decimals | 6 |

These are prototype parameters, not production risk recommendations.

---

## 7. Development in Solana Playground

The project is being developed using:

- https://playground.solana.com/
- https://beta.solpg.io/

### Development Workflow

1. Open a Rust/Anchor project in Solana Playground.
2. Add the active Rust modules from `src/`.
3. Ensure the Playground-generated program ID is consistent with the compiled program.
4. Build the Rust program.
5. Deploy to a supported development cluster.
6. Run the TypeScript client.
7. Run the integration test suite.

Playground can replace the placeholder `declare_id!("")` in `lib.rs` with the active project program ID during its build process.

The current source has been compiled successfully using the legacy Playground environment.

### Known Deployment Issue

As of December 2026, devnet deployment attempts have failed with:

```text
Detected sbpf_version required by the executable
which are not enabled
```

The accompanying loader error is:

```text
Program BPFLoaderUpgradeab1e11111111111111111111111
failed: invalid account data for instruction
```

This occurs before VectorPerps instruction execution.

The observed issue concerns the compiled executable's compatibility with the target cluster's enabled sBPF versions. The exact executable version has not yet been independently verified.

A successful Rust build does not establish successful deployment or correct protocol behavior.

Before running on-chain tests, use a build toolchain and executable format compatible with the target Solana cluster.

---

## 8. TypeScript Client

File: `client/client.ts`

The Playground client includes:

- Wallet and network inspection.
- Program deployment checks.
- Market PDA derivation.
- Mock SPL Token mint and account creation.
- Trader initialization.
- AMM and insurance funding.
- Collateral deposits.
- Oracle updates.
- vAMM trade simulation.
- Example round-trip trading.
- Collateral withdrawal.
- Market and trader account inspection.
- Accounting reconciliation checks.

### Read-Only Mode

The client defaults to read-only operation:

```typescript
const RUN_DEMO = false;
```

### Development Demo

To enable a fresh mock-market demonstration:

```typescript
const RUN_DEMO = true;
```

The demonstration requires a successfully deployed VectorPerps program on devnet.

The client can also inspect a previously created market using:

```typescript
const EXISTING_MARKET = "";
```

Enter the appropriate market PDA as the string value.

The client is designed for mock collateral and development wallets only.

---

## 9. Integration Testing

File: `tests/anchor.test.ts`

The repository includes a TypeScript integration test suite intended to exercise:

- Market and trader initialization.
- Mock collateral creation.
- Deposits and withdrawal restrictions.
- vAMM trade execution.
- Constant-product invariant checks.
- Funding updates and settlement.
- CLOB order placement and matching.
- Partial order fills and cancellations.
- Hybrid routing restrictions.
- Delegated agent authorization.
- Reduce-only behavior.
- Market pause controls.
- Liquidation and insurance absorption.
- Account and clearing reconciliation.

### Verification Status

| Activity | Status |
|---|---|
| Rust source implementation | Implemented |
| Rust compilation in Playground | Successful in reported builds |
| Program deployment to devnet | Blocked |
| TypeScript test runner startup | Confirmed |
| End-to-end integration acceptance | Not completed |
| Independent protocol security audit | Not completed |
| Production deployment | Not performed |

The test suite must not be treated as passing until the program has been deployed and all assertions have executed successfully.

---

## 10. Current Limitations

VectorPerps is a research-stage protocol with deliberate implementation constraints.

Current limitations include:

- Mock oracle rather than production market data.
- Fixed prototype margin and risk parameters.
- Single-slice hybrid routing.
- Limited on-chain CLOB capacity.
- One resting order per trader.
- Isolated trader margin model.
- Conservative collateral withdrawal restrictions.
- No cross-margin or portfolio margin.
- No multi-market matching engine.
- No advanced liquidation auction.
- No automated deleveraging.
- No production oracle integration.
- No persistent per-trade receipt account system.
- No complete autonomous trading agent runtime.
- No security audit or verified production solvency guarantees.

The presence of checked arithmetic, margin checks, and accounting invariants does not by itself establish financial safety.

---

## 11. Development Roadmap

### Phase 1 — Accounting, Security, and Integration Acceptance

**Current priority**

- Strengthen funding and clearing invariants.
- Implement additional market-wide solvency checks.
- Improve resting-order margin reservations.
- Harden insurance and bad-debt accounting.
- Strengthen liquidation safety.
- Expand authorization and account validation.
- Establish compatible devnet deployment.
- Complete client and integration test execution.
- Add adversarial and multi-trader test coverage.

### Phase 2 — Advanced Hybrid Liquidity

**Planned**

- Adaptive virtual AMM parameters.
- More scalable order-book data structures.
- Multi-slice hybrid routing.
- Improved maker and taker liquidity handling.
- Execution-quality analytics.
- Market-depth and slippage analysis.

### Phase 3 — Institutional Risk Infrastructure

**Planned**

- Cross-margin research.
- Portfolio exposure management.
- Advanced liquidation mechanisms.
- Automated deleveraging research.
- Persistent execution receipts.
- Stress testing and scenario analysis.
- Enhanced market-wide risk controls.

### Phase 4 — Trading Agent Infrastructure

**Planned**

- Deterministic execution agents.
- Heuristic routing and risk agents.
- Off-chain predictive signal integration.
- Delegated execution policies.
- Agent activity and risk monitoring.
- Agent governance and authorization enhancements.

All future phases depend on successful protocol validation and security review.

---

## 12. Design Principles

VectorPerps development follows several core principles.

**Deterministic execution**

Core financial calculations and trade validation are implemented using explicit arithmetic and defined protocol rules.

**Explicit counterparty accounting**

The protocol records AMM exposure separately from individual trader positions.

**Controlled liquidity routing**

The execution layer evaluates available venues and prevents certain price-priority violations.

**Isolated risk management**

Traders maintain individual collateral and exposure state.

**Permissioned automation**

Delegated trading keys operate under owner-defined limits.

**Transparent development**

The codebase separates implemented components from future features and unverified assumptions.

---

## 13. Security Disclaimer

VectorPerps is experimental software intended for protocol research, educational use, and development testing.

It has not completed a comprehensive independent security audit, formal verification, or production-readiness assessment.

The protocol may contain software defects, accounting errors, economic vulnerabilities, or other issues resulting in loss of funds.

**Do not deploy with real collateral or use in a production trading environment without extensive independent review, testing, and security hardening.**

---

## 14. Repository

**VectorPerps — Hybrid Liquidity Protocol on Solana**

GitHub: https://github.com/btorressz/vector_perps

Developed as a Rust/Anchor research project exploring perpetual futures infrastructure, hybrid liquidity, deterministic risk management, and permissioned trading execution on Solana.

---

**Status: Active development — prototype implementation and integration hardening.**

