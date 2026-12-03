// VectorPerps integration acceptance | Solana Playground, devnet only.
// Fresh mock mint and market per run. No real collateral. No npm imports.
// Run after building and deploying the current Rust program.
// All amounts are raw quote units (6 decimals); quantities are integer lots.
// One sequential scenario intentionally shares state and fails fast.
describe("VectorPerps devnet integration", function () {
  this.timeout(420000);

  it("validates collateral, hybrid execution, funding, delegation, liquidation and clearing", async function () {
    this.timeout(420000);
    const program = pg.program;
    const connection = pg.connection;
    const admin = pg.wallet.publicKey;
    const TOKEN = new web3.PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
    const SYSTEM = web3.SystemProgram.programId;
    const RENT = web3.SYSVAR_RENT_PUBKEY;
    const opts = { commitment: "confirmed" as const, preflightCommitment: "confirmed" as const };
    const n = (x: any) => new BN(x.toString(), 10);
    const zero = n(0);
    const units = (x: number) => n(x).mul(n(1000000));
    const BUY = { buy: {} };
    const SELL = { sell: {} };
    const PRICE = units(100);
    const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
    const check = (ok: boolean, msg: string) => { if (!ok) throw new Error(msg); };
    const eq = (actual: any, expected: any, msg: string) =>
      check(n(actual).eq(n(expected)), msg + ": expected " + expected.toString() + ", got " + actual.toString());
    const stage = (msg: string) => console.log("\n=== " + msg + " ===");

    async function rpc(method: string, args: any[], accounts: any, signers: any[] = []) {
      const factory = (program.methods as any)[method];
      check(typeof factory === "function", "IDL missing " + method);
      const sig = await factory(...args).accounts(accounts).signers(signers).rpc(opts);
      console.log(method + " " + sig);
      return sig;
    }

    async function rejects(label: string, code: string, action: () => Promise<any>) {
      try {
        await action();
      } catch (error: any) {
        const details = [String(error), error?.error?.errorCode?.code,
          ...(error?.logs || []), ...(error?.transactionLogs || [])].join("\n");
        check(details.includes(code), label + ": unexpected error: " + details);
        console.log("Expected rejection: " + label + " (" + code + ")");
        return;
      }
      throw new Error(label + ": transaction unexpectedly succeeded");
    }

    async function send(instructions: any[], signers: any[]) {
      return (program.provider as any).sendAndConfirm(
        new web3.Transaction().add(...instructions), signers, opts);
    }

    function pda(...seeds: Buffer[]) {
      return web3.PublicKey.findProgramAddressSync(seeds, program.programId)[0];
    }

    async function clock() {
      const account = await connection.getAccountInfo(web3.SYSVAR_CLOCK_PUBKEY, "confirmed");
      if (!account) throw new Error("Clock sysvar unavailable");
      return {
        slot: new BN(account.data.slice(0, 8), "le"),
        now: new BN(account.data.slice(32, 40), "le").fromTwos(64),
      };
    }

    async function waitFor(predicate: (c: any) => boolean, timeoutMs: number) {
      const deadline = Date.now() + timeoutMs;
      while (Date.now() < deadline) {
        const c = await clock();
        if (predicate(c)) return c;
        await sleep(750);
      }
      throw new Error("Timed out waiting for on-chain clock");
    }

    async function balance(address: any) {
      return n((await connection.getTokenAccountBalance(address, "confirmed")).value.amount);
    }

    check(await connection.getGenesisHash() === "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG",
      "Integration writes are restricted to Solana devnet");
    check(!!(await connection.getAccountInfo(program.programId, "confirmed"))?.executable,
      "Deploy VectorPerps before running");
    const rent = await Promise.all([82, 165, 165, 165, 8200, 168, 520, 520, 520]
      .map(size => connection.getMinimumBalanceForRentExemption(size)));
    check(await connection.getBalance(admin, "confirmed") >= rent.reduce((a, b) => a + b, 0) + 50000000,
      "Fund the Playground wallet with enough devnet SOL for rent and transaction fees");

    stage("1. Create isolated mock collateral and market");
    const mintKp = web3.Keypair.generate();
    const makerKp = web3.Keypair.generate();
    const weakKp = web3.Keypair.generate();
    const delegate = web3.Keypair.generate();
    const mint = mintKp.publicKey;
    const id = new BN(web3.Keypair.generate().publicKey.toBuffer().slice(0, 8), "le");
    const market = pda(Buffer.from("market"), admin.toBuffer(), id.toArrayLike(Buffer, "le", 8));
    const oracle = pda(Buffer.from("oracle"), market.toBuffer());
    const vault = pda(Buffer.from("vault"), market.toBuffer());
    const traderFor = (owner: any) => pda(Buffer.from("trader"), market.toBuffer(), owner.toBuffer());
    const alice = traderFor(admin);
    const bob = traderFor(makerKp.publicKey);
    const weak = traderFor(weakKp.publicKey);
    const adminOracle = { admin, market, oracle };
    const tokenRent = await connection.getMinimumBalanceForRentExemption(165);
    const mintRent = await connection.getMinimumBalanceForRentExemption(82);
    const traderRent = await connection.getMinimumBalanceForRentExemption(520);

    await send([
      web3.SystemProgram.createAccount({ fromPubkey: admin, newAccountPubkey: mint,
        lamports: mintRent, space: 82, programId: TOKEN }),
      new web3.TransactionInstruction({ programId: TOKEN,
        keys: [{ pubkey: mint, isSigner: false, isWritable: true }],
        data: Buffer.concat([Buffer.from([20, 6]), admin.toBuffer(), Buffer.from([0])]) }),
      ...[makerKp, weakKp].map(k => web3.SystemProgram.transfer({
        fromPubkey: admin, toPubkey: k.publicKey, lamports: traderRent + 5000000 })),
      web3.SystemProgram.transfer({ fromPubkey: admin, toPubkey: delegate.publicKey, lamports: 1000000 }),
    ], [mintKp]);

    async function createToken(owner: any, amount: any) {
      const kp = web3.Keypair.generate();
      await send([
        web3.SystemProgram.createAccount({ fromPubkey: admin, newAccountPubkey: kp.publicKey,
          lamports: tokenRent, space: 165, programId: TOKEN }),
        new web3.TransactionInstruction({ programId: TOKEN,
          keys: [{ pubkey: kp.publicKey, isSigner: false, isWritable: true },
            { pubkey: mint, isSigner: false, isWritable: false }],
          data: Buffer.concat([Buffer.from([18]), owner.toBuffer()]) }),
        new web3.TransactionInstruction({ programId: TOKEN,
          keys: [{ pubkey: mint, isSigner: false, isWritable: true },
            { pubkey: kp.publicKey, isSigner: false, isWritable: true },
            { pubkey: admin, isSigner: true, isWritable: false }],
          data: Buffer.concat([Buffer.from([7]), amount.toArrayLike(Buffer, "le", 8)]) }),
      ], [kp]);
      return kp.publicKey;
    }
    const aliceToken = await createToken(admin, units(50000));
    const bobToken = await createToken(makerKp.publicKey, units(10000));
    const weakToken = await createToken(weakKp.publicKey, units(1000));

    await rpc("initializeMarket", [id, PRICE, 10], {
      admin, mint, market, oracle, vault, tokenProgram: TOKEN, systemProgram: SYSTEM, rent: RENT,
    });
    console.log("Test market: " + market.toBase58() + " | mint: " + mint.toBase58());
    await rpc("initializeTrader", [], { owner: admin, market, trader: alice, systemProgram: SYSTEM });
    await rpc("initializeTrader", [], { owner: makerKp.publicKey, market, trader: bob, systemProgram: SYSTEM }, [makerKp]);
    await rpc("initializeTrader", [], { owner: weakKp.publicKey, market, trader: weak, systemProgram: SYSTEM }, [weakKp]);

    const getMarket = async (): Promise<any> => program.account.market.fetch(market, "confirmed");
    const getTrader = async (key: any): Promise<any> => program.account.trader.fetch(key, "confirmed");
    const getOracle = async (): Promise<any> => program.account.oracle.fetch(oracle, "confirmed");
    const coll = (owner: any, trader: any, userTokenAccount: any) =>
      ({ owner, market, trader, mint, userTokenAccount, vault, tokenProgram: TOKEN });
    const aColl = coll(admin, alice, aliceToken);
    const bColl = coll(makerKp.publicKey, bob, bobToken);
    const wColl = coll(weakKp.publicKey, weak, weakToken);
    const fund = { contributor: admin, market, mint, source: aliceToken, vault, tokenProgram: TOKEN };
    const aTrade = { authority: admin, market, trader: alice, oracle };
    const bTrade = { authority: makerKp.publicKey, market, trader: bob, oracle };
    const wTrade = { authority: weakKp.publicKey, market, trader: weak, oracle };
    const aOwner = { owner: admin, market, trader: alice };
    const bOwner = { owner: makerKp.publicKey, market, trader: bob };
    const keeper = (trader: any) => ({ keeper: admin, market, trader, oracle });

    async function refresh(price: any = PRICE) {
      const o = await getOracle();
      await waitFor(c => c.slot.gt(n(o.lastUpdatedSlot)), 30000);
      await rpc("updateOracle", [price, 10], adminOracle);
    }

    // All three trader accounts are known because this is an isolated market.
    // Pending funding is included so lazy settlement cannot hide a mismatch.
    // Signed conservation is not proof that all positive claims are solvent.
    async function reconcile(label: string) {
      const m = await getMarket();
      const traders = await Promise.all([alice, bob, weak].map(getTrader));
      let cash = n(m.ammCash).add(n(m.insuranceBalance)).sub(n(m.badDebt));
      let net = n(m.ammPosition);
      let longs = n(0), shorts = n(0);
      for (const t of traders) {
        const position = n(t.position);
        const pending = position.mul(n(m.fundingIndex).sub(n(t.fundingCheckpoint)));
        cash = cash.add(n(t.cash).sub(pending));
        net = net.add(position);
        if (position.gt(zero)) longs = longs.add(position);
        if (position.lt(zero)) shorts = shorts.add(position.abs());
        const matchingOrders = m.orders.filter((o: any) => n(o.id).eq(n(t.activeOrder)));
        eq(matchingOrders.length, n(t.activeOrder).isZero() ? 0 : 1, "Active order reference");
        if (position.isZero()) eq(t.entryQuote, 0, "Flat cost basis");
      }
      eq(net, 0, label + " net position");
      eq(longs, m.longLots, label + " long exposure");
      eq(shorts, m.shortLots, label + " short exposure");
      eq(cash, await balance(vault), label + " signed vault reconciliation");
      console.log("Reconciled: " + label);
    }

    const initial = await getMarket();
    check(initial.admin.equals(admin) && initial.mint.equals(mint) && initial.vault.equals(vault),
      "Market account relationships");
    check((await getOracle()).mock === true, "Expected mock oracle");
    eq(initial.virtualBase, 100000, "Initial virtual base");
    eq(initial.virtualQuote, PRICE.mul(n(100000)), "Initial virtual quote");

    stage("2. Collateral and backstop funding");
    await rejects("zero deposit", "InvalidQuantity", () => rpc("depositCollateral", [zero], aColl));
    await rpc("depositCollateral", [units(5000)], aColl);
    await rpc("depositCollateral", [units(5000)], bColl, [makerKp]);
    await rpc("depositCollateral", [units(21)], wColl, [weakKp]);
    await rpc("fundMarket", [units(20000), true], fund);
    await rpc("fundMarket", [units(1000), false], fund);
    eq(await balance(vault), units(31021), "Vault after funding");
    eq((await getTrader(alice)).cash, units(5000), "Alice deposit");
    await reconcile("initial deposits");
    await rejects("over-withdrawal", "InsufficientCollateral",
      () => rpc("withdrawCollateral", [units(5001)], aColl));

    stage("3. vAMM pricing, risk, round trip and funding");
    await refresh();
    await rejects("zero trade", "InvalidQuantity", () => rpc("tradeVamm", [BUY, zero, units(102)], aTrade));
    await rejects("unfunded risk", "InsufficientMargin", () =>
      rpc("tradeVamm", [BUY, n(10), units(102)], wTrade, [weakKp]));
    await rejects("buy slippage", "SlippageExceeded", () => rpc("tradeVamm", [BUY, n(5), PRICE], aTrade));
    await program.methods.quoteVamm(BUY, n(5), units(102)).accounts({ market, oracle }).simulate(opts);
    const before = await getMarket();
    const kBefore = n(before.virtualBase).mul(n(before.virtualQuote));
    await rpc("tradeVamm", [BUY, n(5), units(102)], aTrade);
    const after = await getMarket();
    eq((await getTrader(alice)).position, 5, "Opened long");
    eq(after.ammPosition, -5, "AMM counterparty");
    check(n(after.virtualBase).mul(n(after.virtualQuote)).gte(kBefore), "Constant-product invariant decreased");
    eq(after.nextExecutionId, n(before.nextExecutionId).add(n(1)), "Execution ID");
    await rejects("withdraw while market open", "MarketNotFlat", () => rpc("withdrawCollateral", [n(1)], aColl));
    await rejects("healthy liquidation", "NotLiquidatable", () => rpc("liquidate", [n(1)], keeper(alice)));
    await reconcile("vAMM open");

    // Funding requires 60 seconds of actual chain time. Do not fake a clock.
    // A 1% lower index makes the funding delta nonzero for the open long.
    const fundingStart = n((await getMarket()).lastFundingTs);
    await waitFor(c => c.now.gte(fundingStart.add(n(60))), 150000);
    await refresh(units(99));
    const f0 = await getMarket();
    const t0 = await getTrader(alice);
    await rpc("updateFunding", [], { keeper: admin, market, oracle });
    const f1 = await getMarket();
    const delta = n(f1.fundingIndex).sub(n(f0.fundingIndex));
    check(delta.gt(zero), "Expected positive funding index delta");
    eq(f1.ammCash, n(f0.ammCash).sub(n(f0.ammPosition).mul(delta)), "AMM funding");
    await reconcile("lazy funding");
    await rpc("settleFunding", [], keeper(alice));
    const t1 = await getTrader(alice);
    const payment = n(t0.position).mul(n(f1.fundingIndex).sub(n(t0.fundingCheckpoint)));
    eq(t1.cash, n(t0.cash).sub(payment), "Trader funding cash");
    eq(t1.fundingPaid, n(t0.fundingPaid).add(payment), "Funding journal");
    await rpc("settleFunding", [], keeper(alice));
    eq((await getTrader(alice)).cash, t1.cash, "Repeated settlement is idempotent");
    await rejects("early funding update", "FundingTooEarly", () =>
      rpc("updateFunding", [], { keeper: admin, market, oracle }));
    await refresh();
    await rpc("tradeVamm", [SELL, n(5), units(98)], aTrade);
    eq((await getTrader(alice)).position, 0, "Closed long");
    await reconcile("vAMM round trip");

    stage("4. CLOB partial fills, priority, cancellation and margin protection");
    await refresh();
    const expiry = (await clock()).now.add(n(600));
    // A 99-unit ask beats the approximately 100-unit AMM buy quote.
    await rpc("placeLimitOrder", [SELL, units(99), n(4), expiry], { ...bOwner, oracle }, [makerKp]);
    const orderId = n((await getTrader(bob)).activeOrder);
    check(orderId.gt(zero), "Maker order not registered");
    await rejects("second resting order", "ActiveOrderExists", () =>
      rpc("placeLimitOrder", [SELL, units(99), n(1), expiry], { ...bOwner, oracle }, [makerKp]));
    await rejects("withdraw with resting order", "ActiveOrderExists", () =>
      rpc("withdrawCollateral", [n(1)], bColl, [makerKp]));
    await rejects("bypass better book venue", "BetterVenueAvailable", () =>
      rpc("tradeVamm", [BUY, n(2), units(102)], aTrade));
    const book = { ...aTrade, maker: bob };
    await rejects("wrong order ID", "OrderPriority", () =>
      rpc("tradeBook", [orderId.add(n(1)), BUY, n(2), units(102)], book));
    await rpc("tradeBook", [orderId, BUY, n(2), units(102)], book);
    eq((await getTrader(alice)).position, 2, "Taker position");
    eq((await getTrader(bob)).position, -2, "Maker position");
    const partial = (await getMarket()).orders.find((o: any) => n(o.id).eq(orderId));
    check(!!partial, "Partial order missing");
    eq(partial.remaining, 2, "Remaining quantity");
    await reconcile("partial book fill");
    await rpc("tradeBook", [orderId, BUY, n(2), units(102)], book);
    eq((await getTrader(bob)).activeOrder, 0, "Filled order cleared");
    eq((await getMarket()).orders.length, 0, "Filled order removed");
    await reconcile("full book fill");
    await refresh();
    await rpc("tradeVamm", [SELL, n(4), units(98)], aTrade);
    await rpc("tradeVamm", [BUY, n(4), units(102)], bTrade, [makerKp]);
    await reconcile("book positions closed");

    await rpc("placeLimitOrder", [BUY, units(98), n(1), (await clock()).now.add(n(600))],
      { ...bOwner, oracle }, [makerKp]);
    const cancelId = n((await getTrader(bob)).activeOrder);
    await rejects("prune valid order", "OrderStillValid", () => rpc("pruneOrder", [], keeper(bob)));
    await rpc("cancelOrder", [cancelId], bOwner, [makerKp]);
    eq((await getTrader(bob)).activeOrder, 0, "Canceled order cleared");
    eq((await getMarket()).orders.length, 0, "Canceled order removed");

    stage("5. Delegated authorization and circuit breaker");
    await refresh();
    const delegatedTrade = { ...aTrade, authority: delegate.publicKey };
    await rejects("unapproved delegate", "Unauthorized", () =>
      rpc("tradeVamm", [BUY, n(1), units(102)], delegatedTrade, [delegate]));
    await rpc("configureAgent", [delegate.publicKey, (await clock()).now.add(n(600)), n(2), n(3), false], aOwner);
    await rejects("delegate trade cap", "AgentTradeLimit", () =>
      rpc("tradeVamm", [BUY, n(3), units(102)], delegatedTrade, [delegate]));
    await rpc("tradeVamm", [BUY, n(2), units(102)], delegatedTrade, [delegate]);
    await rejects("delegate position cap", "AgentPositionLimit", () =>
      rpc("tradeVamm", [BUY, n(2), units(102)], delegatedTrade, [delegate]));
    await rpc("configureAgent", [delegate.publicKey, (await clock()).now.add(n(600)), n(2), n(3), true], aOwner);
    await rejects("reduce-only increase", "AgentReduceOnly", () =>
      rpc("tradeVamm", [BUY, n(1), units(102)], delegatedTrade, [delegate]));
    await rpc("tradeVamm", [SELL, n(2), units(98)], delegatedTrade, [delegate]);
    await rpc("revokeAgent", [], aOwner);
    await rejects("revoked delegate", "Unauthorized", () =>
      rpc("tradeVamm", [BUY, n(1), units(102)], delegatedTrade, [delegate]));
    await rpc("setMarketPaused", [true], adminOracle);
    await rejects("paused trading", "MarketPaused", () => rpc("tradeVamm", [BUY, n(1), units(102)], aTrade));
    await refresh();
    await rpc("setMarketPaused", [false], adminOracle);
    await reconcile("delegation and pause");

    stage("6. Liquidation, insurance and bankruptcy accounting");
    await refresh();
    await rpc("tradeVamm", [BUY, n(1), units(102)], wTrade, [weakKp]);
    eq((await getTrader(weak)).position, 1, "Weak trader long");
    // Two permitted 20% oracle declines produce a bankrupt long.
    await refresh(units(80));
    await refresh(units(64));
    const weakBefore = await getTrader(weak);
    const insuranceBefore = n((await getMarket()).insuranceBalance);
    const equity = n(weakBefore.cash).add(n(weakBefore.position).mul(units(64)));
    check(equity.lt(zero), "Liquidation fixture must be bankrupt");
    await rpc("liquidate", [n(1)], keeper(weak));
    const weakAfter = await getTrader(weak);
    const liqMarket = await getMarket();
    eq(weakAfter.position, 0, "Liquidated position");
    eq(weakAfter.cash, 0, "Bankrupt cash normalized");
    eq(liqMarket.insuranceBalance, insuranceBefore.sub(equity.abs()), "Insurance absorbs loss");
    eq(liqMarket.badDebt, 0, "Insurance-covered liquidation");
    await reconcile("insurance-covered liquidation");
    // The AMM is flat after taking back its original opposing exposure.
    eq(liqMarket.ammPosition, 0, "Backstop net exposure");

    stage("7. Flat market withdrawal and recentering");
    const preWithdraw = await balance(vault);
    const aBefore = await balance(aliceToken);
    const bBefore = await balance(bobToken);
    const aCash = n((await getTrader(alice)).cash);
    const bCash = n((await getTrader(bob)).cash);
    check(aCash.gt(zero) && bCash.gt(zero), "Expected positive trader cash");
    await rpc("withdrawCollateral", [aCash], aColl);
    await rpc("withdrawCollateral", [bCash], bColl, [makerKp]);
    eq(await balance(aliceToken), aBefore.add(aCash), "Alice SPL withdrawal");
    eq(await balance(bobToken), bBefore.add(bCash), "Bob SPL withdrawal");
    eq(await balance(vault), preWithdraw.sub(aCash).sub(bCash), "Vault withdrawal delta");
    eq((await getTrader(alice)).cash, 0, "Alice clearing cash");
    eq((await getTrader(bob)).cash, 0, "Bob clearing cash");
    await reconcile("final withdrawals");
    await refresh(units(64));
    await rpc("recenterVamm", [], adminOracle);
    const finalMarket = await getMarket();
    eq(finalMarket.virtualBase, 100000, "Recentered base");
    eq(finalMarket.virtualQuote, units(64).mul(n(100000)), "Recentered quote");
    await reconcile("final state");
    console.log("PASS: VectorPerps integration scenario");
    console.log("Market PDA: " + market.toBase58());
    console.log("Mock backstop collateral remains in the vault; no real assets were used.");
  });
});
