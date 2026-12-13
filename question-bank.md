# Flint question bank and whiteboard maths (companion to FLINT_INTERVIEW_PREP.md)

Sources: flint.trade, flint.trade/perps, flint.trade/spot, and the public "Flint DEX" technical whitepaper, draft v0.8 (Oct 30 2026), linked from their perps page. All numbers below are the whitepaper's *defaults*, not final values. Re-read the whitepaper yourself; do not trust this file over the source.

---

## 1. Facts to have memorised

**Company** (from flint.trade and posts, read 2026-11-24; check the team page and LinkedIn before quoting any of it)
- Flint Operations Inc. CEO Joshua Watts (ex dYdX Foundation). CTO David Gorski (ex Jito Labs, Jump Trading).
- Engineers: ex Anza/Google, ex Coinbase/M0, ex Drift Labs, ex SwissBorg. Quant: ex Fast Car Slow Car. Backed by Ergonia, audited by Certora.
- Whole team is "full stack". The job post says: Solana programs + backend + frontend + devops, with DeFi domain knowledge, and perps as a bonus.

**Products**
- **Spot (live since ~July 2026):** a prop AMM with a matching engine. Market makers plug a pricing model into a Rust/Py client library. Flint handles gas, priority fees and tx landing. Quotes reach OKX DEX, Jupiter, DFlow and Titan. Zero maker fees. Pro-rata fills, so being a few ms late doesn't lose the fill. Quote types: oracle offset, order list, linear distribution. Cheap "move fair price" updates shift the whole book.
- **Perps (devnet comp Nov 13-20, mainnet Closed Alpha "end of 2026"):** 8,376 traders, $6.34B volume, 2.07M trades, 862 feedback/bug reports. (One tweet said 12 markets, the site says "125 asset classes". Don't quote either number without checking.)

**Perps design in 10 lines**
1. Fully on-chain: order book, matching and risk engine all run inside one Solana program. No off-chain matching or risk engine.
2. **Composite Book** = up to 32 per-maker **Maker Books** + one **Limit Order Book** (8 orders/side/trader), merged at match time. Price priority, then **pro-rata by size** within a price level. **No time priority**, so makers compete on price and depth, not speed. Equal prices rotate across makers.
3. Maker quote strategies (max 1 KiB each): order list (21 levels/side, each with an expiry), density (fair price per side + up to 30 bands/side), relative density (bands as % of price). A maker moves its whole curve by updating only 2 fair prices (32 bytes, every slot if wanted).
4. **Stale-quote protection:** sequence numbers on every quote write (late tx can't overwrite newer quote), per-level expiry slots, density bands expire N slots after the fair price was last stamped. Every fill records the sequence numbers it matched against.
5. **Cross-margin, multi-asset collateral, built-in borrow/lend.** One account nets spot collateral, borrows and perp positions into one USD equity number. PnL settles in a stablecoin; a loss you can't pay in cash is auto-borrowed from the lending pool.
6. **Prices are a band, not a point.** Collateral valued at the low edge, debts at the high edge. Up to 4 oracle sources per asset (Pyth, Pyth Lazer, Chainlink), quorum/subquorum/solo/dispute/unavailable modes. Dispute = risk-increasing actions blocked. Liquidations use a separate "forced-action fair price" (last accepted price) that survives short outages.
7. **Mark = index at launch.** The book enters through **funding** (premium from impact prices of the Maker Books, probe size 1,000 units, only liquidity within 500 bps of mark). Funding capped at 0.05%/hr and clamped so funding alone can't take you from IM to liquidation (or MM to bankruptcy) in an hour. 300 s max charge per update so keeper outages aren't retroactively charged.
8. **Loss waterfall (perps):** (a) permissionless partial liquidation, 25% of position per call against the Composite Book, inside a price band around mark, stops at maintenance +1% buffer; (b) backstop liquidator takes over a share of every position (E <= 0.5 x MM) or the whole account (health < 0.1) with an optional insurance-fund reward; (c) **ADL** against profitable opposite-side positions in the *same market*, ranked by score = f(PnL ratio, leverage), threshold decays 1 -> 0 over 180-1800 s depending on how fast the deficit heals.
9. **Insurance fund never holds positions.** It only (i) pays backstop liquidator rewards and (ii) is first in line for unpaid *lending* debt. Then lenders of that asset take a haircut (socialised loss, lending only, admin-triggered, only for accounts with no perp positions).
10. **Off-chain stuff has no authority.** Server, terminal and maker dashboard hold no user keys. Chain-only mode works from RPC alone. The one required off-chain role is the **keeper** (permissionless): syncs/publishes oracle, cranks mark and funding, settles PnL, prunes orders, applies timelocked proposals, liquidates, drives ADL. If keepers stop, marks expire and trading halts safely.

**Other mechanics worth knowing cold**
- Unrealised gains count at 90% in health, **0% when checking a withdrawal** (stops "push price up, withdraw paper gain", and long/short across two accounts).
- Withdrawal must leave equity >= IM + 5% buffer. Optional per-account leverage cap.
- Margin fraction depends on notional via a **floored integer sqrt** schedule. Rounding is always conservative (collateral down, liabilities up).
- **Parallelism:** each market has its own accounts (fees/OI, Maker Books, LOB); trading only *reads* the shared oracle/spot/contract caches. Keepers write a *working copy* of the oracle cache, and a separate publish ix does one memcpy to the published copy, so write locks are brief. Known remaining contention: **maker trader accounts** (a fill writes the maker's account, so trades crossing the same maker serialise even across markets). The paper itself says this is open research.
- **Auth:** delegates with scopes (Trade, Quote, Withdraw, Borrow-lend), expiry, nonce (nonce survives revocation). Passkeys: WebAuthn P-256 verified via Solana's secp256r1 precompile; signed challenge binds domain, program, exact accounts + ix data, nonce, expiry (<=150 slots). Flash loans and liquidating always need the owner key.
- **Governance:** risk params (margins, weights, funding, ADL, liquidation fee, taker fee) are timelocked 24h; risk-reducing changes are immediate. Squads multisig holds admin + upgrade authority at launch. Separate pause key. Verifiable builds with SHA-256.
- **Events** are typed and recorded as part of the tx (not plain logs), including for reverted-after-partial paths. Server uses the *same pinned Rust risk crates* as the program to compute health.
- Their own list of what still must be trusted: oracle providers, keeper liveness, admin key, program upgrades.

---

## 2. Math you should be able to do on a whiteboard

**Long liquidation price (single position, isolated-style):**
Equity = C + q(P - p). Liquidated when equity = m * q * P, so
`P_liq = (q*p - C) / (q * (1 - m))`, and bankruptcy price `P_b = (q*p - C)/q`.
Example: 10 SOL long at 100, collateral 200 USDC, maintenance 5%: P_liq = 800/9.5 = 84.21, P_b = 80. Do a short version too (sign flips: `P_liq = (q*p + C)/(q*(1 + m))`).

**Cross-margin equity (their site example):** USDC 4,000 x 1.00 + SOL 20 ($3,283.20) x 0.90 - 500 borrowed + uPnL(+72 - 35.40) = 6,819.80. Re-derive it. Know why weights < 1 on collateral and why margin on debt is > 1.

**Funding:** payment = position size x mark x rate x time fraction. Longs pay when book trades above index. Know Binance-style (premium + clamp(interest - premium)) vs Hyperliquid (hourly, 1/8 of 8h) and Flint's version (impact-price premium, half-life smoothing 30 min, cap).

**Pro-rata example (whitepaper):** taker buys 120 SOL. Level 180.02: 70 SOL (A 40, B 20, limit 10) fills fully. Level 180.03: A 50 + C 50 = 100, need 50, so 25 each. Average ~180.024. Be ready to answer: how do you handle rounding/dust in pro-rata? (rotation of the remainder across makers, rounding in the protocol's favour, lot size grid).

**ADL ordering:** score in [0,1] from PnL ratio (capped 20%) and leverage (capped 10x). Threshold starts at 1, decays to 0 in 180 s (nothing healing) .. 1800 s (healing on target). Positions with score >= threshold are eligible. Fill price is between mark and the bankrupt's entry, never at a loss for the counterparty.

---

## 3. Question bank (answer out loud, 2 minutes each)

### Perps fundamentals
1. Perp vs dated future vs option. Why does a perp stay near spot?
2. Mark vs index vs last. Why liquidate on mark, not last?
3. Initial vs maintenance margin; isolated vs cross; why cross is capital-efficient but systemically riskier.
4. Walk through a liquidation. Why *partial* liquidation? What's bankruptcy price? Who eats the shortfall?
5. Insurance fund vs ADL vs socialised loss. How do Hyperliquid (HLP vault), dYdX v4, Drift and Binance differ? (Verify each one's *current* design before the interview.)
6. How do you stop oracle manipulation on a thin long-tail perp? (OI caps, tiers, price bands, confidence intervals, TWAP/EMA, position caps.)
7. CLOB vs AMM vs prop AMM vs RFQ. What is toxic flow / adverse selection / markout?
8. Price-time vs pro-rata matching. Which does CME use in what products? Failure mode of pro-rata (phantom size)? How does Flint's affordability check mitigate that?
9. How would you price an option / what changes if the risk engine must support options later? (Flint says the engine is built for dated futures and options.)

### Flint-specific
10. Explain Flint's design to a trader in 60 seconds, then to an auditor in 5 minutes.
11. Why put matching on-chain? What do you give up? (Latency, CU limits, tx size, contention vs trust-minimisation and verifiability.)
12. Why no time priority? Who benefits? Who might hate it?
13. Why does a taker have to pass *every* live Maker Book, sorted by account id? What breaks (tx size, 64 accounts/tx, CU) and how do you mitigate (ALTs, caps, grace period)?
14. The maker-account write-contention problem. Propose a fix. (Ideas: per-market maker sub-accounts/margin shards, deferred netting with an accumulator, batched settlement, lazy margin checks. State the safety trade-off for each.)
15. Why does the band widen in subquorum/solo mode, and why do forced actions use a different price? What can go wrong when liquidations run on a "last accepted price" valid for hours (the paper: 3 h for majors, 24 h for long-tail)?
16. Funding uses only Maker Book impact prices, not the limit order book. How could someone manipulate that, and what bounds it?
17. ADL: someone closes and reopens near the current price to reset entry and lower their score. How bad is it? Fix?
18. Design the keeper. What if two keepers race? What if none run? What's the incentive (liquidation fee share, backstop reward, SOL for fees)?
19. Delegate scopes: why must a Quote-only key not change bands? Passkey flow: what must the signed challenge bind, and what attacks does each field stop?
20. How would you add dated futures or options to this risk engine?

### Solana / Rust
21. Account model, write locks, why the contention matters, CU limit per tx (1.4M) and per account per block, 1232-byte tx limit, v0 txs + ALTs, blockhash expiry (~150 blocks), priority fees. (Check current numbers before the interview.)
22. How do you land transactions reliably? (Staked connections / SWQoS, Jito bundles + tips, resend with fresh blockhash, durable nonces, simulation, compute-budget tuning.) Flint's CTO is ex-Jito, so expect depth here.
23. Anchor vs Pinocchio vs native. Zero-copy accounts, alignment, bytemuck, avoiding heap, `#[repr(C)]`. Why would an order-book program use zero-copy?
24. Emitting events: logs are truncated (~10 KB), so "typed events recorded as part of the tx" is usually self-CPI. Explain the trade-offs and how an indexer reads them from inner instructions.
25. Security: missing signer/owner checks, PDA seed collisions, bump canonicalisation, reinit, account substitution (e.g., wrong oracle account, wrong maker book), arithmetic rounding direction, CPI reentrancy, "close account then revive" in the same tx. Which of these does a sorted-by-id maker account list protect against?
26. How would you test and fuzz a program like this? (LiteSVM/Mollusk/Surfpool unit tests, Trident/proptest invariants, differential testing of the shared risk crate against a Python/Rust reference.)

### Full-stack / ownership / behavioural
27. Walk me through the most complex system you built end to end (LordsPot). Be honest about its status ("not on mainnet") and sharp about what you learned: matching engine data structures, margin, liquidation, settlement, failure modes.
28. Tell me about a production incident / bug you owned.
29. You have 4 weeks to Closed Alpha and one engineer-week. What would you work on and why? (Show that you'd pick the highest-risk unknown, not the shiniest feature.)
30. Why Flint? Why not Drift/Hyperliquid/Jupiter? (Anchor to: fully on-chain, pro-rata multi-maker, cross-margin + lending, tiny team, ownership.)
31. Remote/India: working hours overlap, contracting vs employment, payment currency. Ask them this yourself in the first call.

---

## 4. Where you can show original thinking (use as questions *to them* too)

- Maker-account contention fix (Q14). Sketch two designs, say which you'd ship first and why.
- Pro-rata phantom-size risk. What stops a maker quoting 10x size to harvest a bigger share and relying on the affordability check to skip them? Does the pro-rata share get computed before or after skipping unaffordable makers?
- Forced-price lifetimes (up to 24 h) vs liquidation fairness during a provider outage or a gap.
- Funding probe based only on Maker Books means a single large maker can bias funding within the cap.
- Maker count cap (32) vs "permissionless makers" goal.
- Upgrade authority = same multisig as admin. How would you phase that out? (Timelocked upgrades, a security council, immutable core with upgradeable params.)
- Chain-only mode: how do you test that it never regresses? (CI job with the server disabled.)
- Keeper economics at low volume.

If you ask one or two of these, ask them as "I was thinking about X; how do you handle it?" and not as criticism.

---

## 5. Prep plan

Moved. The one plan to follow is section 9 of [FLINT_INTERVIEW_PREP.md](FLINT_INTERVIEW_PREP.md) (about 2 weeks: understand Flint in easy English, write design notes, build the small flint-lite demo, publish once, then practise).

---

## 6. Honest gaps and how to handle them

- **What you already have (lead with it):** two Anchor programs on devnet with 1,000+ txs each (Jackpot ~2.6k lines / 12 ix / 19 tests; Relayer ~900 lines with hot-admin/cold-treasury key split and co-signed capped payouts), Token-2022, Switchboard VRF, the LordsPot exchange matching engine in Bun, 5 yrs Node/TS/Postgres, a public Code4rena record. Know every line of these; they will ask.
- **Gap 1: systems Rust.** You're Anchor-level. Flint's program is zero-copy, fixed-layout, CU-tight (memcpy publish, 1 KiB strategy blobs, sorted-merge across 32 books). Close it by reading zero-copy code (Manifest, Mango) in weeks 1–2 of the plan, so you can explain `#[repr(C)]`, bytemuck and manual account checks even if you have not written them in production.
- **Gap 2: perps domain depth.** Margin, funding, liquidation, ADL, makers/markouts. Section 2 and Section 3 close this.
- **Gap 3: no mainnet proof.** Say it plainly: "devnet only, here is what I built and what I'd do differently on mainnet." Don't dress it up.
- **Claim only what you built.** This team (ex-Drift, Anza, Jito, Certora-audited) will ask for a commit, a PR or a deployer address within minutes. Present TraitForge and Panoptic as *research/audit work*, not as contracts you developed. One inflated claim costs more than the whole gap above.
- **Security skill is a differentiator**, not a distraction. For a perps exchange on-chain, an engineer who thinks in invariants and attacker models is valuable. Bring it up through the Section 4 questions rather than as a CV line.
- **India / remote.** Ask early whether they hire as contractors or employees there and in what currency. Verify at source.
