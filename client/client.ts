// VectorPerps | Solana Playground client
// Uses Playground globals: pg, web3, BN, Buffer. No external npm packages.
// Run on DEVNET with a deployed, matching VectorPerps IDL.
// Default is read-only. Set RUN_DEMO = true to create a NEW mock market,
// mint test collateral, fund it, execute a round trip, and withdraw.
// Never use a real stablecoin mint or a mainnet wallet for this prototype.

(async () => {
  const RUN_DEMO = false;
  const EXISTING_MARKET = ""; // Optional market PDA from a previous run.
  const DEVNET_GENESIS = "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG";
  const TOKEN = new web3.PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
  const SYSTEM = web3.SystemProgram.programId;
  const RENT = web3.SYSVAR_RENT_PUBKEY;
  const connection = pg.connection;
  const program = pg.program;
  const wallet = pg.wallet.publicKey;
  const opts = { commitment: "confirmed" as const, preflightCommitment: "confirmed" as const };
  const n = (value: any) => new BN(value.toString(), 10);
  const units = (whole: number) => n(whole).mul(n(1000000));
  const BUY = { buy: {} };
  const SELL = { sell: {} };
  const PRICE = units(100);

  function check(ok: boolean, message: string) {
    if (!ok) throw new Error(message);
  }

  function pda(...seeds: Buffer[]) {
    return web3.PublicKey.findProgramAddressSync(seeds, program.programId)[0];
  }

  function marketAddresses(id: any) {
    const market = pda(Buffer.from("market"), wallet.toBuffer(), id.toArrayLike(Buffer, "le", 8));
    return {
      market,
      oracle: pda(Buffer.from("oracle"), market.toBuffer()),
      vault: pda(Buffer.from("vault"), market.toBuffer()),
      trader: pda(Buffer.from("trader"), market.toBuffer(), wallet.toBuffer()),
    };
  }

  async function rpc(method: string, args: any[], accounts: any, signers: any[] = []) {
    const factory = (program.methods as any)[method];
    check(typeof factory === "function", "IDL missing " + method + "; rebuild and deploy VectorPerps");
    const signature = await factory(...args).accounts(accounts).signers(signers).rpc(opts);
    console.log(method + ": " + signature);
    return signature;
  }

  async function send(instructions: any[], signers: any[]) {
    const tx = new web3.Transaction().add(...instructions);
    return (program.provider as any).sendAndConfirm(tx, signers, opts);
  }

  // Standard legacy SPL Token instructions, using the same Token program as contexts.rs.
  // InitializeMint2 = 20, InitializeAccount3 = 18, MintTo = 7.
  async function createMockCollateral() {
    const mint = web3.Keypair.generate();
    const tokenAccount = web3.Keypair.generate();
    const mintRent = await connection.getMinimumBalanceForRentExemption(82);
    const tokenRent = await connection.getMinimumBalanceForRentExemption(165);
    const initMint = new web3.TransactionInstruction({
      programId: TOKEN,
      keys: [{ pubkey: mint.publicKey, isSigner: false, isWritable: true }],
      data: Buffer.concat([Buffer.from([20, 6]), wallet.toBuffer(), Buffer.from([0])]),
    });
    const initAccount = new web3.TransactionInstruction({
      programId: TOKEN,
      keys: [
        { pubkey: tokenAccount.publicKey, isSigner: false, isWritable: true },
        { pubkey: mint.publicKey, isSigner: false, isWritable: false },
      ],
      data: Buffer.concat([Buffer.from([18]), wallet.toBuffer()]),
    });
    const mintTo = new web3.TransactionInstruction({
      programId: TOKEN,
      keys: [
        { pubkey: mint.publicKey, isSigner: false, isWritable: true },
        { pubkey: tokenAccount.publicKey, isSigner: false, isWritable: true },
        { pubkey: wallet, isSigner: true, isWritable: false },
      ],
      data: Buffer.concat([Buffer.from([7]), units(50000).toArrayLike(Buffer, "le", 8)]),
    });
    await send([
      web3.SystemProgram.createAccount({
        fromPubkey: wallet, newAccountPubkey: mint.publicKey,
        lamports: mintRent, space: 82, programId: TOKEN,
      }),
      initMint,
      web3.SystemProgram.createAccount({
        fromPubkey: wallet, newAccountPubkey: tokenAccount.publicKey,
        lamports: tokenRent, space: 165, programId: TOKEN,
      }),
      initAccount,
      mintTo,
    ], [mint, tokenAccount]);
    return { mint: mint.publicKey, userTokenAccount: tokenAccount.publicKey };
  }

  async function tokenBalance(address: any) {
    return n((await connection.getTokenAccountBalance(address, "confirmed")).value.amount);
  }

  async function inspect(market: any, trader: any) {
    const m: any = await program.account.market.fetch(market, "confirmed");
    const t: any = await program.account.trader.fetchNullable(trader, "confirmed");
    const o: any = await program.account.oracle.fetch(m.oracle, "confirmed");
    const vault = await tokenBalance(m.vault);
    console.log("Market: " + market.toBase58());
    console.log("Collateral mint: " + m.mint.toBase58());
    console.log("Vault: " + m.vault.toBase58());
    console.log("Mock oracle: " + o.mock + " | price (raw): " + o.price.toString());
    console.log("Paused: " + m.paused + " | bad debt: " + m.badDebt.toString());
    console.log("Vault raw balance: " + vault.toString());
    console.log("AMM cash: " + m.ammCash.toString() + " | AMM position: " + m.ammPosition.toString());
    console.log("Insurance: " + m.insuranceBalance.toString());
    console.log("Open orders: " + m.orders.length + " | next execution ID: " + m.nextExecutionId.toString());
    if (t) {
      const pending = n(t.position).mul(n(m.fundingIndex).sub(n(t.fundingCheckpoint)));
      const equity = n(t.cash).sub(pending).add(n(t.position).mul(n(o.price)));
      console.log("Trader: " + trader.toBase58());
      console.log("Cash: " + t.cash.toString() + " | position (lots): " + t.position.toString());
      console.log("Pending funding: " + pending.toString() + " | indicative equity: " + equity.toString());
      console.log("Realized PnL: " + t.realizedPnl.toString() + " | fees: " + t.feesPaid.toString());
      console.log("Active order: " + t.activeOrder.toString());
    } else {
      console.log("No trader account for this wallet.");
    }
    return { m, t, o, vault };
  }

  async function refreshOracle(market: any, oracle: any) {
    const previous: any = await program.account.oracle.fetch(oracle, "confirmed");
    // The on-chain oracle rejects updates within the same slot.
    for (let i = 0; i < 40; i++) {
      const clock = await connection.getAccountInfo(web3.SYSVAR_CLOCK_PUBKEY, "confirmed");
      if (clock && new BN(clock.data.slice(0, 8), "le").gt(n(previous.lastUpdatedSlot))) {
        await rpc("updateOracle", [PRICE, 10], { admin: wallet, market, oracle });
        return;
      }
      await new Promise(resolve => setTimeout(resolve, 500));
    }
    throw new Error("Clock did not advance; check RPC connectivity");
  }

  async function assertConservation(market: any, trader: any) {
    // This demo creates exactly one trader and no external deposits.
    // This is a signed accounting identity, NOT a full solvency proof.
    const m: any = await program.account.market.fetch(market, "confirmed");
    const t: any = await program.account.trader.fetch(trader, "confirmed");
    const pending = n(t.position).mul(n(m.fundingIndex).sub(n(t.fundingCheckpoint)));
    const total = n(t.cash).sub(pending).add(n(m.ammCash))
      .add(n(m.insuranceBalance)).sub(n(m.badDebt));
    check(total.eq(await tokenBalance(m.vault)), "Vault/clearing cash mismatch");
    check(n(t.position).add(n(m.ammPosition)).isZero(), "Net position mismatch");
    console.log("Conservation checks passed.");
  }

  console.log("VectorPerps | program " + program.programId.toBase58());
  console.log("Wallet: " + wallet.toBase58());
  console.log("SOL: " + (await connection.getBalance(wallet, "confirmed")) / web3.LAMPORTS_PER_SOL);
  if (EXISTING_MARKET) {
    const market = new web3.PublicKey(EXISTING_MARKET);
    await inspect(market, pda(Buffer.from("trader"), market.toBuffer(), wallet.toBuffer()));
  }
  if (!RUN_DEMO) {
    console.log("Read-only mode. Set RUN_DEMO = true for a fresh devnet demo.");
    return;
  }
  check(await connection.getGenesisHash() === DEVNET_GENESIS, "Writes are restricted to Solana devnet");
  check(!!(await connection.getAccountInfo(program.programId, "confirmed"))?.executable,
    "Deploy the current VectorPerps program before running");
  const requiredRent = await Promise.all([82, 165, 165, 8200, 168, 520]
    .map(size => connection.getMinimumBalanceForRentExemption(size)));
  check(await connection.getBalance(wallet, "confirmed") >= requiredRent.reduce((a, b) => a + b, 0) + 10000000,
    "Insufficient devnet SOL for account rent and fees; fund the Playground wallet first");

  const id = new BN(web3.Keypair.generate().publicKey.toBuffer().slice(0, 8), "le");
  const { market, oracle, vault, trader } = marketAddresses(id);
  const { mint, userTokenAccount } = await createMockCollateral();
  console.log("New demo market ID: " + id.toString());
  console.log("New market PDA: " + market.toBase58());
  await rpc("initializeMarket", [id, PRICE, 10], {
    admin: wallet, mint, market, oracle, vault, tokenProgram: TOKEN, systemProgram: SYSTEM, rent: RENT,
  });
  await rpc("initializeTrader", [], { owner: wallet, market, trader, systemProgram: SYSTEM });
  const collateral = { owner: wallet, market, trader, mint, userTokenAccount, vault, tokenProgram: TOKEN };
  const fund = { contributor: wallet, market, mint, source: userTokenAccount, vault, tokenProgram: TOKEN };
  await rpc("depositCollateral", [units(5000)], collateral);
  await rpc("fundMarket", [units(20000), true], fund);
  await rpc("fundMarket", [units(1000), false], fund);
  await assertConservation(market, trader);

  await refreshOracle(market, oracle);
  const quantity = n(5);
  const buyLimit = units(102);
  // Simulate the read-only instruction before execution. The actual trade
  // repeats risk and route checks; a simulation does not reserve a quote.
  await program.methods.quoteVamm(BUY, quantity, buyLimit)
    .accounts({ market, oracle }).simulate(opts);
  const trade = { authority: wallet, market, trader, oracle };
  await rpc("tradeVamm", [BUY, quantity, buyLimit], trade);
  let t: any = await program.account.trader.fetch(trader, "confirmed");
  check(n(t.position).eq(quantity), "Long position did not open");
  await assertConservation(market, trader);
  await refreshOracle(market, oracle);
  await rpc("tradeVamm", [SELL, quantity, units(98)], trade);
  t = await program.account.trader.fetch(trader, "confirmed");
  check(n(t.position).isZero(), "Position did not close");
  await assertConservation(market, trader);
  const withdrawal = n(t.cash);
  check(withdrawal.gt(n(0)), "No positive cash available for withdrawal");
  await rpc("withdrawCollateral", [withdrawal], collateral);
  await assertConservation(market, trader);
  await inspect(market, trader);
  console.log("Demo complete. Mock AMM and insurance funds remain in the market vault.");
  console.log("Save the market PDA above in EXISTING_MARKET to inspect it later.");
})().catch(error => {
  console.error("VectorPerps client failed:", error);
  throw error;
});
