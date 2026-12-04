# VectorPerps

### Hybrid Virtual AMM + Central Limit Order Book Perpetual Futures Protocol on Solana

**VectorPerps** is an experimental perpetual futures trading protocol built on Solana using Rust and the Anchor framework. It combines a virtual automated market maker (vAMM), an on-chain central limit order book (CLOB), hybrid execution routing, collateral accounting, funding payments, margin management, liquidations, insurance accounting, and permissioned trading agents.

The objective is to research and develop a self-contained derivatives execution protocol that supports multiple liquidity models while maintaining explicit position accounting, deterministic risk controls, and transparent on-chain execution.

VectorPerps is designed for development and testing on Solana devnet using mock oracle prices and test collateral.

> **Development status:** Research prototype. Rust compilation has succeeded in Solana Playground. Devnet deployment and end-to-end integration acceptance remain unverified because deployment is currently failing with an sBPF executable-version compatibility error.
>
> **Not production-ready.** Do not use with real funds or production collateral.

---
