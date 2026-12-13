# Flint Interview Prep: Solana Full Stack Engineer

Everything here comes from Flint's draft whitepaper v0.8 (30 Oct 2026, saved next to this file as `flint-whitepaper.md`), their blog post, their two hiring posts, and your web3 resume. Section numbers like §4.4 point into the whitepaper. Numbers marked "default" are Flint's starting values and may change.

**Start with [FLINT_EASY_ENGLISH.md](FLINT_EASY_ENGLISH.md)**, the whole whitepaper in simple English with a word list.

Companion file: [question-bank.md](question-bank.md) has 31 practice questions, extra whiteboard maths and company facts. Section 9 below is the one plan to follow (about 2 weeks: understand, write, build flint-lite, publish, practise).

---

## 0. What they will test (read this first)

From DG's post and the job post, they want a **"Solana full stack"** engineer, not a web full stack one:

| They said | What it means in the interview | Your proof |
|---|---|---|
| "touch and understand programs" | Read and reason about Rust/Anchor programs: accounts, compute units, CPIs | Jackpot and Relayer programs (Anchor), audit work |
| "help design on-chain incentives and mechanisms" | Talk about **why** pro rata, why ADL ranks by score, how makers or traders could game the rules | 15 High audit findings, mostly accounting and state bugs |
| "speed-up backend services" | Keepers, indexers, relays, streaming market data | Relayer (exactly-once), exchange engine and WebSocket feed |
| "build frontends" | Real-time order book UI, wallet flows | React work, Paytm wallet, exchange UI |
| "understand dev-ops" | Deploys, containers, monitoring, RPC providers | Workers deploys, Docker, CI on the SDK |
| "especially with agentic tools" | Using AI tools well **without losing judgement** | You use Claude Code daily; say how you check its work |
| "Solana experience is necessary, DeFi important, perps a huge bonus" | Perps knowledge sets you apart | This guide |
| "ask the right questions, deliberate" | They want curious people who push back with reasons | Section 8 (smart questions) |

Team backgrounds: Ergonia (market making), Jito, Anza (the Solana validator client), Coinbase, Drift (perps). Expect deep Solana runtime questions and real perps questions.

**How to win:** 1) know their whitepaper better than other candidates, 2) show you can find weak spots like an auditor, 3) connect their design to what you have already built (§7), 4) be honest about gaps.

---

## 1. Flint in 60 seconds (memorise this)

> Flint is a perpetual futures exchange where **everything runs inside one Solana program**: the order book, matching, margin, lending, oracle checks and liquidations. Nothing important happens off-chain.
>
> Liquidity comes mostly from **market makers**. Each maker has its own **Maker Book** and streams quotes into it. Any trader can also post **limit orders**. When a taker trades, the program merges all of these into one **Composite Book** and fills **by best price, then pro rata by size**. There is no time priority, so makers compete on price and size, not speed.
>
> Each trader has **one cross-margined account**: spot balances, borrows and perp positions all add up into one USD equity number. Any listed asset can be collateral, and a built-in **borrow/lend** market lets you borrow against it. PnL settles in a stablecoin, and if you owe and have no cash, the program **borrows it for you** automatically.
>
> Prices come from **several oracles** (Pyth, Pyth Lazer, Chainlink) checked against each other on-chain and published as a **price band**. Collateral is valued at the low edge and debt at the high edge. If oracles disagree, risky actions stop, but liquidations keep working on the last good price.
>
> Bad accounts go through **three stages**: partial liquidation on the book, then **backstop takeover** (which the insurance fund can reward), then **auto-deleveraging (ADL)** against the most profitable, most leveraged traders on the other side. Unpaid lending debt is handled separately: the insurance fund pays first, then lenders of that asset take a haircut.
>
> Off-chain parts (the Flint Server, the trading app, the maker dashboard) are **optional conveniences**. Only **keepers** are needed, and anyone can run one.

---

## 2. Flint explained simply, part by part

### 2.1 The accounts (§1.1)

| Account | What it holds |
|---|---|
| Product Catalog | List of all spot assets and contracts with their risk settings |
| Spot Market | One asset's vault, deposit weight, borrow margins and lending pool (deposit shares, borrow shares, interest curve) |
| Linear Perpetual | One contract's lot and tick size, funding settings, fees, open-interest caps, liquidation and ADL settings |
| Trader Account | All of one trader's spot balances, borrows and perp positions, with running health totals |
| Maker Books | Up to **32** per market, one per maker |
| Limit Order Book | Resting limit orders for one market |
| Oracle Cache | Validated prices for every asset, with how long each is valid |
| Insurance Fund | Pays backstop rewards and absorbs unpaid lending debt first. **Never holds positions.** |

Who acts: **traders and makers** (deposit, borrow, quote, trade), **keepers** (anyone; they sync oracles, crank mark and funding, settle, liquidate, run ADL), and the **admin** (a Squads multisig at launch: lists markets, approves makers, proposes timelocked changes). A separate **pause key** can only switch things off.

### 2.2 Parallel execution: the Solana-specific part (§1.2)

This is the section Anza and Jito people will love to ask about.

- Solana runs transactions **in parallel** unless they **write to the same account**. A write lock blocks others that touch that account.
- Flint keeps each market's state in **its own accounts** (fees and OI, Maker Books, Limit Order Book). A trade writes only those, the taker's account and the filled makers' accounts. So trades in **different markets with different makers run in parallel**. Trades in the same market are ordered, as a book needs.
- Shared data (prices, spot share prices, mark and funding) lives in **three caches that the trading path only reads**. Only keeper instructions write them.
- **Oracle cache trick:** keepers write to a **working copy**, then a separate permissionless `publish` instruction copies everything over in **one memcpy**. The write lock is very short, and readers never see a half-written price.
- **Known weak spot, which they admit:** a **maker's trader account** is written on every fill, so two trades hitting the same maker serialise, even across markets. A maker quoting many markets becomes a hot account. They call this "ongoing research". **This is a great topic to discuss** (see §8).

### 2.3 Cross-margin maths (§2)

In simple words:

1. For each perp position, compute **risk-adjusted PnL**: losses count **100%**, gains count only a share (**90% on most contracts**). Subtract a **reserve for taker and liquidation fees** sized on the **worst position you could reach** if your resting orders filled.
2. Add that PnL into the balance of the **settlement asset** (the stablecoin).
3. **Equity E** = sum of positive balances × price (**low band edge**) × deposit weight, minus debts × price (**high band edge**).
4. **Required margin M** = sum of perp notional × margin fraction (**grows with size**, using a square-root of notional) + debts × borrow margin factor.
5. Compare E with **initial (IM)** and **maintenance (MM)** margin:

| Condition | What you can do |
|---|---|
| E > 0 and E ≥ IM | Open or grow positions, borrow. A **withdrawal** re-checks with **gains counted at zero** and needs IM **+ 5% buffer**. |
| MM ≤ E < IM | Safe, but you can **only reduce risk** |
| E ≤ 0 or E < MM | **Can be liquidated** |

Extra details that show you read closely:

- **Rounding always favours the protocol**: lending shares round down, borrow shares round up, collateral value rounds down, debt value rounds up.
- **Open orders reserve margin.** Margin is based on the **larger** ending position if each side's orders filled.
- A **negative stablecoin balance counts as a borrow** even before settlement.
- Traders can set their own **leverage cap**.
- There is a **flash-loan bracket**: margin checks are deferred inside it, but it must end passing the **withdrawal test**.

**Why gains count at 90%, and at 0% for withdrawals:** so nobody can pump a price, or pair a long and a short across two accounts, and **walk away with paper profit** before the losing side has actually paid. This is exactly how **Mango Markets was drained in October 2022** (over $100M): the attacker pushed up the MNGO price, then borrowed against the unrealised profit. Saying this in the interview shows you know the history.

### 2.4 Collateral and borrow/lend (§3)

- Any listed spot asset can be collateral at a **deposit weight** (at most **99%**).
- **Price band:** collateral is valued at the **low edge** and debt at the **high edge**. When oracles disagree, the band widens, so the same collateral supports less borrowing.
- **Forced actions** (liquidation, backstop, ADL, socialised loss) **don't use the band**. They use one **forced-action fair price** (§5.4).
- **Settlement:** each contract has **three pools** in its stablecoin vault (realised PnL, funding, fees). Anyone can call settle, and no tokens leave the vault. If you owe money, the program pays it from what the same settlement pays you, then idle cash, then your **lent balance**, and then **borrows the rest** for you.
- **Interest:** utilisation curve. At 100% utilisation the borrow rate is about **72% to 179% APR**; a new market starts at **179%**. The protocol takes **at most 10%** of interest, from the lenders' share.
- **Listing rules:** a borrowed asset's initial margin factor is **at least 50%**, maintenance **at least one third**, and the liquidation bonus is **at most half** the maintenance factor.

### 2.5 The order book (§4), the heart of the exchange

**Maker Books.** Each maker writes **one quoting strategy (up to 1 KiB)** into its own book:

| Strategy | Meaning |
|---|---|
| Order list | Up to **21 price levels per side**, each with its own expiry |
| Density | A **fair price per side**, plus up to **30 bands** giving size per tick at set distances in ticks |
| Relative density | Like density, but distances are a **% of the fair price** |

**Why density matters:** to move the whole curve, a maker only updates its two fair prices, a **32-byte update it can send every slot**. That is very cheap on Solana. Fills eat the quote **from the inside out**.

**Stale-quote protection (§4.2):** Solana **doesn't guarantee transactions land in order**. So every quote write carries a **sequence number** that must be higher than the last one, and a late write is **rejected**. Order-list levels **expire by slot**, and density bands expire a set number of slots after the fair price was last stamped, so **a maker that goes silent stops quoting**. Every fill records which sequence numbers it matched.

**Limit Order Book (§4.3):** any trader, **up to 8 orders per side per market** and one per price. Expired orders stop reserving margin at once and get cleaned up later. Each taker order prunes up to 16 that it passes, and anyone can prune. If an account falls below IM, **anyone can cancel its risk-adding orders**.

**Matching, step by step (§4.4):**

1. The taker **must pass every live Maker Book**, in ascending account-id order, or the order is refused. This stops a taker from **skipping a maker** to pick fills.
2. The program merges all books into the **Composite Book**, best price first. Equal prices **rotate across makers**.
3. Before using a maker's level, the program **checks the maker can afford it**. If not, it skips the rest of that maker's quote.
4. Levels fill in price order, and a partly filled level is shared **pro rata**.
5. At the end, **the taker and every filled maker must pass margin**, or **the whole trade reverts**.

**Their worked example (memorise it):** taker buys **120 SOL**, limit **180.05**.

- Level 180.02 has 70 SOL (A 40, B 20, limit orders 10). The taker needs more, so all fill in full. 50 left.
- Level 180.03 has 100 SOL (A 50, C 50). The 50 is split pro rata: **A 25, C 25**.
- Average price is about **180.024**. Level 180.05 is never touched.

**Grid (§4.5):** a lot and a tick. A listing is **refused unless the oracle is precise enough** to price one lot within half a tick. Each market has an open-interest cap and an optional per-trader cap. An account has **up to 8 perp positions**.

### 2.6 Oracles (§5), the part where most perp exchanges get hacked

- Each asset has **4 source slots** that can mix Pyth (pull), **Pyth Lazer** (Ed25519-signed reports) and **Chainlink**.
- Every sample must be **positive**, **not from the future**, and **newer than the last accepted** (replays are ignored).
- **No fake redundancy:** the same source twice, or Pyth and Pyth Lazer both voting, is rejected, because they are **one publisher network**.
- **Reconciliation:** drop stale or too-uncertain samples, check they are close in time, find the **largest group that agrees** within the tier's divergence limit, and price at that group's **primary member**.

| Mode | Meaning | Risk-adding actions |
|---|---|---|
| Quorum | Majority agrees | Allowed, normal band |
| Subquorum | No majority, 2+ fallbacks agree | Allowed, band widens over time |
| Solo | One fallback live | Allowed, band widens over time |
| Dispute | Sources disagree | **Blocked** |
| Unavailable | No source | **Blocked** |

- **Band width** = the largest of: confidence plus distance from the group median, spread within the group, **distance from a 150 s TWAP**, distance from an EMA, and a per-tier floor. It is capped per tier. If the evidence is older than 150 s, the band jumps to the tier maximum.
- **Credit price and debt price are different types in the code**, so one can't be passed where the other is needed. That's a nice type-safety point to praise.
- **Forced-action fair price** = the **last accepted price**. It keeps working through a dispute until a tier deadline (2 h for stables up to 24 h for longtail). **Risk stops the moment prices are in doubt, but liquidations keep working.**
- **Four tiers:** longtail, liquid alt, major, stable. For example, major has max confidence 50 bps, max divergence 100 bps, band floor 50 bps and band max 500 bps. A move bigger than the tier limit (major **2,000 bps**) resets the TWAP and EMA.
- **Market sessions** (US equities through Pyth Lazer): prints from closed sessions are refused.

### 2.7 Mark price and funding (§6)

- **Mark** = index (the forced-action fair price) on the contract's grid. **Nobody submits it.** A keeper calls a permissionless instruction that computes it. The mark has a **short validity window**; if no keeper renews it, **trading in that market halts**. At launch the book price doesn't enter the mark.
- **Premium:** walk a **fixed probe size (default 1,000 units of the stablecoin)** into each side of the **Maker Books** (within 500 bps of mark). If the index sits **between the impact bid and impact ask**, the premium is **zero**.
- **Funding:** longs pay when the book trades above the index, and shorts pay when it trades below. The rate is **smoothed** within each UTC hour (30-minute half-life) and **capped at 0.05% per hour**, and at most **0.75 × the narrowest gap between IM and MM**. That way **funding alone can't push a position from IM to liquidation, or from MM to bankruptcy, within one hour**.
- **Accrual:** per second into cumulative long and short indices. A position owes **size × change in index** since its checkpoint, and leftover fractions carry forward. **Each update charges at most 300 s**, so if keepers stop, nobody gets charged for the gap afterwards.

### 2.8 Fees (§7)

Taker fee per market (max **100 bps**). Makers pay a fee or **get a rebate funded from the taker fee**. The **liquidation fee** is at most **500 bps**, never more than remaining equity, and a share goes to the liquidator. Fees are swept by a configurable split (protocol, insurance fund, and so on).

### 2.9 Liquidation and loss handling (§8): know this cold

**How Flint differs from the usual "liquidate, then insurance fund, then ADL":**

1. The **insurance fund never takes over positions or eats perp losses**. It only **pays a backstop liquidator** to take the account.
2. A perp loss nobody takes over is **never spread across the whole protocol**. It is closed against **profitable traders on the other side of the same market**.

**Stage 1, partial liquidation (§8.1):** when E < MM, anyone can call it. It cancels the account's resting orders in that market, then closes **25% per call** (min **$1,000**, max **$100,000** notional) **against the Composite Book within a price band around mark**. It **stops when back above MM + 1%**, skips lots that cost more in impact and fees than they free, and **each call must leave the account no worse** off.

**Stage 2, backstop takeover (§8.2):**

- **Partial takeover:** when E ≤ 0.5 × MM, the same % of every position moves to the backstop liquidator, who must still meet **initial margin**. The account must end with no positions or **at least $500** equity.
- **Full takeover:** when health is **below 0.1**, including negative equity, the whole account moves over. The **insurance fund can pay a fixed reward**, credited **before** the backstop's margin check so it can cover bad debt. Rewards are **off by default**. Raising a reward waits 24 h; lowering it is immediate.

**Stage 3, ADL (§8.3):** if the account is still **bankrupt** (deficit D > 0):

- **Allocation:** each market covers only its own share of D, split by **unrealised loss** per losing market. The split is **recomputed live**, so a price recovery or deposit shrinks it.
- **Price:** fills move from **mark toward the bankrupt's entry** by the unfunded fraction D / max(D, total losses), and **never beyond entry**. A counterparty is **never closed at a loss**.
- **Who gets picked:** each opposite-side position gets a **score from 0 to 1** from its **PnL ratio** (cap 20%) and **leverage** (cap 10×). High profit and high leverage means picked first.
- **Threshold:** starts at **1** and decays toward 0. It decays **faster if the deficit isn't healing** (up to 10×). Full eligibility takes **180 s with no healing and 1,800 s when healing on target**. A position is eligible once threshold ≤ score.
- **Pacing:** each fill closes **25%** of the counterparty's position, followed by a cooldown of **up to 5 s**.
- **Checks on every fill:** the account is different and on the opposite side, **not inside a flash loan**, profitable, **stays above MM**, the **deficit strictly decreases**, and OI shrinks on both sides. An event records the score, threshold, lots, price and deficit retired.
- **Admitted limits:** keepers choose among eligible counterparties (no forced global order), and a counterparty can **close and reopen to reset its entry and lower its score**.

**Socialised loss (§8.4), lending debt only:** only for an account with **no open perps**, at most **$1 of collateral**, and insolvent. The insurance fund pays first (up to 100% of its balance in that asset), then **lenders** of that asset take a haircut. **Deposits that are not lent are never touched.** If the loss beats all the backing, the pool is marked **bankrupt**.

### 2.10 Permissions, governance and off-chain parts (§9–12)

- **Delegates:** scoped keys (Trade, Quote, Withdraw, Borrow-lend), each with an optional **expiry and a nonce**. Revoking keeps the nonce so a key **can never be re-granted or replayed**. A quoting bot runs on a **Quote-only key**: if the server is hacked, it can change quotes but **can't withdraw**. Flash loans and liquidating always need the owner.
- **Passkeys:** WebAuthn **P-256** signatures verified on-chain through Solana's **secp256r1 precompile**. The signature binds the domain, program, exact accounts and data, a nonce and an expiry, **valid for at most 150 slots**.
- **Timelock:** **24 h** for anything that changes whether an existing position is healthy (margins, weights, funding, ADL). Risk-reducing and operational changes are immediate. Proposals expire 7 days after maturing.
- **Flow limits:** deposit and withdrawal rate limits per spot market, using a decaying net-flow counter.
- **Keepers:** permissionless, shipped as a container image. They find markets from chain state, sync and publish oracles, crank mark and funding, settle, prune, apply proposals, liquidate and run ADL. **Several can run at once.**
- **Flint Server:** indexes accounts and events, serves an API, **relays signed transactions unchanged**, and holds only a **fee-sponsorship key**. It computes health with the **program's own risk crates, pinned at build**, so the numbers match the program.
- **Terminal App, chain-only mode:** it can run on **public RPC alone** and falls back automatically if the server is down. It rebuilds charts from on-chain trade events. A **one-click delegate key** is non-exportable, trade-only and expiring.
- **Events:** typed events recorded **as part of the transaction, not plain logs**. Logs can be truncated; self-CPI events, like Anchor's `emit_cpi!`, can't. Events from a failed check are still published.
- **Verifiability:** release artifacts carry **SHA-256 checksums** (verifiable builds). What must still be trusted: oracle providers, keeper liveness, the admin within its powers, and **program upgrades** (the upgrade authority sits with the same multisig).

---

## 3. Numbers worth remembering

| Thing | Value |
|---|---|
| Maker Books per market | 32 |
| Order-list levels | 21 per side |
| Density bands | 30 per side, 1 KiB strategy |
| Fair-price update | 32 bytes, can be sent every slot |
| Limit orders | 8 per side per market |
| Perp positions per account | 8 |
| Gains counted in health | 90% (0% for withdrawals) |
| Withdrawal buffer | IM + 5% |
| Liquidation per call | 25%, $1k–$100k notional, stops at MM + 1% |
| Backstop partial | E ≤ 0.5 × MM |
| Backstop full (rewarded) | health < 0.1 |
| ADL caps | PnL 20%, leverage 10×, 25% per fill, 5 s cooldown |
| ADL full eligibility | 180 s (no healing) to 1,800 s (healing) |
| Funding cap | 0.05%/h, ≤ 0.75 × (IM − MM) gap, max 300 s per update |
| Funding probe | 1,000 stablecoin units, liquidity within 500 bps |
| Oracle TWAP | 150 s (10 × 15 s buckets) |
| Max taker fee / liquidation fee | 100 bps / 500 bps |
| Timelock | 24 h |
| Passkey intent life | 150 slots |

---

## 4. Worked examples (do these by hand)

**A. Health with Flint's rules.** The numbers are illustrative: IM 10%, MM 5%, a USDC weight of 100%, and the fee reserve ignored.

- Deposit **$1,000 USDC**. Long **10 SOL-PERP at $100**. Mark is now **$110**.
- Unrealised gain = 10 × $10 = **$100**, which counts as **$90** in health (90%).
- Health equity E = 1,000 + 90 = **$1,090**. Notional at mark = **$1,100**. IM = $110, MM = $55. The account is healthy and can trade.
- **Withdrawal test:** gains count at **0**, so E_w = **$1,000**. It needs E_w − x ≥ 110 × 1.05 = **$115.50**, so you can withdraw **at most $884.50**.
- The question to ask yourself: why not let the trader withdraw against the $100 gain? Because it hasn't been paid by the losing side yet (see Mango 2022).

**B. Pro-rata fill.** Redo the 120 SOL example in §2.5 from memory. Then change it: the taker still wants **120 SOL**, but Maker C **can't afford** its level at 180.03. Before using a level, the program checks the maker can afford it, and if not, skips the rest of that maker's quote. So C is skipped, A fills its whole **50** at 180.03 (the taker needed 50), and the order is done. Now try 130 SOL with C skipped: A's 50 fills, and the last **10 walk to the next level** (180.05, if it has size).

**E. Liquidation price (whiteboard classic).** Long q units at entry p, with collateral C and maintenance m. Equity = C + q(P − p). You are liquidated when equity = m × q × P, so:

- Long: `P_liq = (q·p − C) / (q·(1 − m))`, bankruptcy `P_b = (q·p − C) / q`
- Short: `P_liq = (q·p + C) / (q·(1 + m))`, bankruptcy `P_b = (q·p + C) / q`
- Example: 10 SOL long at $100, **$200** collateral (5× leverage), m = 5% → `P_liq = 800 / 9.5 = $84.21`, `P_b = $80`.
- With $1,000 collateral (1×), `P_liq = $0`: a fully collateralised long can't be liquidated. Leverage is what creates liquidation risk.

**C. Funding cap logic.** If IM = 10% and MM = 5%, the gap is 5%. The cap is the smaller of 0.05%/h and 0.75 × 5% = 3.75%/h, so **0.05%/h** wins. Ask yourself why they tie the cap to the IM−MM gap. Answer: so funding alone can't move a fresh position to liquidation within an hour.

**D. ADL price.** A bankrupt long had entry $100 and mark $80, so its loss is $20 per unit. The deficit D is $5 per unit and total losses are $20 per unit. The fill moves from mark toward entry by 5 / max(5, 20) = 25%, so the price is $80 + 0.25 × $20 = **$85**. The short counterparty, who entered higher, gives up $5 of gain per unit and still closes in profit.

---

## 5. Likely questions with strong answers

### 5.1 Perps and mechanism design

**Q: Why pro rata instead of price-time priority?**
A: On Solana you can't guarantee who lands first. Time priority turns into a race of priority fees, Jito tips and co-location, so it rewards speed, not good prices. Pro rata makes makers compete on **price and size**, which is better for takers and fits Solana's ordering. The cost is that pro rata invites makers to **quote bigger than they really want**, to win a bigger share. Flint limits this because every level is **checked for affordability at fill time**, and the whole trade reverts if a maker fails margin. Over-quoting still raises the risk that a big order fills you more than you planned. Worth asking them whether they plan minimum quote quality or an inventory-aware rule.

**Q: Why must the taker pass every live Maker Book?**
A: Otherwise a taker, or a keeper building the transaction, could **leave out** a maker to steer fills, for example to hurt a competitor or to skip a better price. Requiring all live books, in a fixed order, makes matching fair and checkable.

**Q: Why value collateral at the low edge and debt at the high edge?**
A: When prices are uncertain, assume the worst for the protocol. Collateral might be worth less and debt might cost more. A wider band automatically means less borrowing power, with no admin action needed.

**Q: Why do liquidations use a different price from trading?**
A: When oracles disagree, you must stop **new risk**, but you still need to **close bad accounts**. Otherwise an oracle outage would freeze liquidations exactly when they matter most. The forced-action price is the last accepted price, valid until a tier deadline.

**Q: How does Flint's waterfall differ from Drift's?**
A: In Flint, the insurance fund doesn't absorb perp losses or take positions. It **pays a backstop liquidator** to take the account, and the backstop must still meet initial margin. Leftover perp losses go to **ADL inside the same market**, never to depositors or other markets. Only **lending debt** can be socialised, and only after perps are closed.

**Q: How are ADL counterparties chosen, and why that way?**
A: By a score from profit ratio and leverage. The traders who **gained most from the move** that bankrupted the account and who carry the **most risk** go first. A threshold that falls over time, faster when the deficit isn't healing, makes it fair, gradual and checkable. Counterparties are never closed at a loss and must stay above MM.

**Q: What stops funding from liquidating people?**
A: The cap. It's at most 0.75 × the narrowest IM−MM gap per hour, so funding alone can't move a position from IM to liquidation within an hour. Also, at most 300 s is charged per update, so a keeper outage isn't billed later.

**Q: How would you attack this exchange?** This is your auditor moment; pick two or three:

- **Oracle:** push the price on a thin venue that one source reads. Defences: quorum across sources, divergence limits, TWAP and EMA distance in the band, tier limits.
- **Unrealised-PnL borrowing (the Mango attack):** limited by the 90% gain weight, 0% for withdrawals, OI caps and the band.
- **Maker DoS:** fill a maker in many markets at once to lock its account. Each tx then serialises on that maker.
- **Stale quotes:** a maker's late write would overwrite a newer one. Blocked by sequence numbers and slot expiry.
- **ADL gaming:** close and reopen to reset entry and lower your score. They admit this.
- **Flash-loan bracket:** margin is deferred inside it, so what can run inside the bracket? ADL already rejects flash-loan counterparties. **Ask them what else is blocked.**
- **Fee-sponsorship drain:** spam sponsored orders to burn the server's SOL. That's a server policy problem: rate limits, per-wallet quotas, checking the instruction is in an allowed list.
- **Rounding:** many small settlements to farm rounding. Defended by carrying sub-tick remainders and rounding toward the protocol.

### 5.2 Solana runtime

**Q: How does Solana run transactions in parallel? What does that mean for an exchange?**
A: Each tx declares the accounts it reads and writes. Txs that don't write the same account run in parallel (Sealevel). For an exchange, **global state that every trade writes kills throughput**. Flint splits state per market, keeps shared caches read-only on the trading path, and lets only keepers write them.

**Q: Why the staged oracle cache with a memcpy publish?**
A: Writing prices takes heavier checks. If keepers wrote straight into the cache every trader reads, they'd hold the write lock longer and block trades. Staging then one memcpy makes the lock very short, and readers never see a half-updated set.

**Q: How do you store an order book on Solana?**
A: In big **zero-copy** accounts: fixed-size structs read in place with `bytemuck` (Anchor's `AccountLoader`), without deserialising. Accounts can be up to 10 MiB, but you can only grow them by about 10 KiB per instruction, so big ones are created up front. Data structures include red-black trees (Manifest's `red_black_tree.rs`, `hypertree.rs`), critbit trees (Serum and OpenBook) and arrays with free lists. Flint's Maker Books are tiny strategies (1 KiB) that the program **expands at match time**, which saves a lot of storage and write bandwidth.

**Q: What limits the matching code?**
A: **Compute units**: 200k per instruction by default and 1.4M per transaction maximum. Walking up to 32 Maker Books plus the limit book, then running margin checks for every filled maker, is CU-heavy. **Transaction size** (1,232 bytes in the legacy format; the new v1 format, SIMD-0385, allows 4,096) and the **number of accounts** a tx can lock both matter, which is why you'd use **Address Lookup Tables**. Ask them how many makers fit in one fill in practice.

**Q: Why sequence numbers on quotes?**
A: The leader can order txs any way it likes, and txs can land late or be retried. Without a monotonic sequence, an old quote could overwrite a new one, and the maker would get picked off at a stale price.

**Q: How do events work, and why "typed events in the transaction"?**
A: Program logs (`msg!`, `emit!`) can be truncated and are easy to fake in a client view. A **self-CPI event** (Anchor `emit_cpi!`) puts the event data in an inner instruction, which is stored with the transaction and is reliable for indexers.

**Q: What are the confirmation levels, and how do you handle blockhash expiry?**
A: The levels are processed, confirmed and finalized. A blockhash is valid for about **150 blocks (about a minute)**. To retry safely you rebuild with a new blockhash, track signatures, and dedupe on your side. Durable nonces exist for long-lived transactions. You did exactly this kind of work in your relayer (nonce recovery, an 8-state machine).

**Q: How does the secp256r1 passkey flow work?**
A: The browser signs with a WebAuthn P-256 key. The transaction includes a **secp256r1 precompile instruction**, and the Flint program checks (through the instructions sysvar) that the precompile verified the right message: domain, program, accounts, data, nonce and expiry slot.

### 5.3 Backend and system design

**Q: Design a keeper.**

1. Discover markets from chain state (`getProgramAccounts` with filters).
2. Stream account changes (WebSocket `accountSubscribe`, or Geyser/Yellowstone gRPC for speed).
3. Loops: oracle sync, then publish, mark and funding crank, settle, prune, apply proposals.
4. Liquidations: compute health for **every account off-chain using the same pinned risk crate**, keep a heap sorted by health, then simulate before sending, and send with priority fees or a Jito bundle.
5. Many keepers race, so treat "already done" errors as success, use jittered retries, and watch SOL balance.
6. Metrics and alerts for: mark close to expiry, oracle in dispute, keeper balance low.

**Q: Design the Flint Server (indexer, API and relay).**

- **Ingest:** Geyser gRPC or RPC subscriptions, then decode self-CPI events from inner instructions.
- **Store:** Postgres or Timescale for history, plus Redis for hot state.
- **Forks:** only treat data as final at confirmed or finalized. Keep processed data separate and roll back on skipped slots.
- **Serve:** REST snapshot plus WebSocket diffs with **sequence numbers**, so clients can detect gaps and re-snapshot. **This is exactly your LordsPot exchange feed.**
- **Relay:** forward signed transactions unchanged. For sponsored ones, check the instruction against an allow-list and rate-limit per wallet.
- **Health numbers:** use the program's risk crate (Rust); you could compile it to **WASM for the browser** too.

**Q: The order-book UI lags. What do you do?**
A: Batch updates per animation frame, keep the book in a typed array or Map not React state, render with virtualisation or canvas, only re-render changed rows, and decode Maker Book density curves in a Web Worker or WASM.

**Q: How do you make the trade API exactly-once?**
A: Your relayer story: idempotency keys, a row written before every broadcast, a state machine with recovery, and dedupe on signature.

### 5.4 About you

**"Tell me about yourself" (60 s):**

> I'm Jayesh, based in India. I spent five years as a Node and TypeScript backend engineer, then two years as a smart-contract security researcher: 24+ public audits with 15 Highs, mostly accounting, state-transition and oracle bugs. In 2026 I built LordsPot: Anchor programs on Solana (a VRF jackpot and a relayer with co-signed, capped payouts), a Base vault, an exactly-once Solana-to-Base payment relayer, a TypeScript SDK on npm, and an order-matching engine with a real-time WebSocket feed. Flint is the exact mix I care about, a fully on-chain order book where matching, margin and liquidations have to be right, and I've read your whitepaper closely.

**Stories to have ready**, each told as situation, what you did, and result:

1. **Matching engine:** price-time priority, integer tick maths, 36 tests and 1,130 invariant assertions. Next, add pro rata like Flint.
2. **Relayer, exactly-once:** three dedup layers, an 8-state machine, rows written before broadcast, nonce recovery.
3. **An audit find:** the Telcoin High (state transition). Explain the bug simply and how you proved it with a PoC.
4. **Switchboard oracle DoS disclosure:** directly relevant to oracle handling.
5. **A mistake you fixed:** for example, finding that a purchase path wasn't transactional (a race could oversell) and how you'd fix it with a transaction or a conditional update.

**How you use agentic tools:** "I use Claude Code daily to move fast on scaffolding, tests and porting. I review every diff, write the invariants myself, and never trust generated maths or security-sensitive code without tests."

---

## 6. Your gaps, and how to handle them honestly

| Gap | What to say |
|---|---|
| No mainnet program yet | "My programs ran on devnet with 1,000+ transactions. My audit work is on mainnet protocols. Shipping to mainnet with a team is what I want next." |
| Rust is mostly Anchor-level | "Comfortable with Anchor and reading zero-copy code. I've been reading Manifest's tree structures and Mango's health code to go deeper." Only say this once you've actually read them. |
| No production perps | "I haven't run a perps venue. I built a matching engine and settlement design, studied Panoptic's liquidation accounting, and read your whitepaper end to end." |
| No CU profiling or latency numbers | Don't invent numbers. "I haven't profiled CU in production. Here's how I'd approach it: `sol_log_compute_units`, benchmarks in LiteSVM or Mollusk." |
| Frontend depth | "I build React frontends and lean on AI tools for UI. My strength is the backend and protocol side." |

Never claim anything you can't explain in detail. These interviewers built Drift, Jito and Anza and will dig.

---

## 7. Use what you've already built

You don't need a new project to show you can build. You need to **connect Flint's design to work you've already done**, and know that work line by line. When they ask a design question, answer with "here's how I solved the same problem":

| Flint idea | Your matching work | What to say |
|---|---|---|
| Composite Book, matching | LordsPot exchange engine (price-time priority, partial fills, integer tick maths, 1,130 invariant assertions) | "I built price-time matching. Flint uses price-then-pro-rata. Here's what changes and why it suits Solana." |
| Settlement pools, no tokens leave the vault | Exchange settlement design (fund reservation, double-entry ledger) | "Every movement is a ledger entry; nothing is created or lost." |
| Sequence numbers against stale quotes | Relayer's 8-state order machine, rows written before every broadcast | "I've dealt with transactions landing late or twice on Solana." |
| Delegates and Quote-only keys | Relayer program's hot-admin/cold-treasury key split, co-signed capped payouts | "Limit what a compromised hot key can do." |
| Oracle checks | Switchboard VRF integration, your Switchboard DoS disclosure | "I've seen how oracle infrastructure fails." |
| Keepers | Relayer workers (BullMQ queues, retries, dedup) | "Permissionless, idempotent, safe to run several at once." |
| Liquidation and accounting maths | Your 15 High audit findings (accounting, state transitions, oracles) | "This is the class of bug I hunt for." |

Before the interview, re-read your own Jackpot and Relayer programs and the exchange engine. They **will** ask about them, and saying "I don't remember" is worse than any gap.

**Now part of the plan:** a small focused demo, "flint-lite" (§9 Step 3): the Composite Book plus one idea for the maker-account problem. Not a whole exchange.

---

## 8. Smart questions to ask them (pick 3 or 4)

1. Maker accounts serialise across markets (§1.2). Are you considering per-market sub-accounts for makers, and how would that fit with cross-margin?
2. Locks are declared before a transaction runs, and §4.4 makes the taker pass every live maker. Are all those trader accounts marked writable? If so, a taker locks every live maker in the market, not only the ones that fill. Is that how it works, and how many makers fit in one order?
   - Related: §1.2 gives each market one account for its Maker Books. Do quote updates from all makers then serialise with each other and with fills in that market?
3. Pro rata invites over-quoting. Do you track fill quality or markouts to rate makers?
4. What's allowed inside the flash-loan bracket? Can it touch matching or liquidation?
5. When will the book price start feeding the mark, and how will you stop it being manipulated then?
6. ADL lets keepers choose among eligible counterparties. Have you thought about enforcing a global order later?
7. Will the program source or the Certora specs be published at mainnet?
8. For the role: what would my first 30 days look like, and which part of the stack has the most pain right now?
9. **Ask this one in the first call, not the last:** do you hire people in India as contractors or employees, in what currency, and how many hours of overlap do you need?

More questions and "original thinking" angles are in [question-bank.md](question-bank.md) section 4.

---

## 9. The plan: about 2 weeks, step by step

> **Update, 1 Dec 2026: Josh replied.** "Still looking. Role has only been open for a week and still reviewing initial batch." The role is open and he reads messages, but they're deciding on the first batch **now**. So the plan below is squeezed to send real work **within about 7 days**:
>
> | Days | Do |
> |---|---|
> | 1–2 | Read FLINT_EASY_ENGLISH.md (day 1: Parts 0–6, day 2: Parts 7–15), with a quiz each day |
> | 3 | Rough design notes, which Claude helps polish |
> | 4–6 | Build stage S1 only (pure-Rust Composite Book matcher with tests) and push it to GitHub with a README |
> | 7 | Reply **in the same thread** with the notes and the repo link (one short message) |
> | 8+ | Continue S2–S5 (on-chain program, maker-account experiment, devnet) for the interview demo, and do mock interviews |
>
> **Don't message Josh again until you have the link.** You've already DMed, commented and messaged. The next message must carry real work.

This replaces all earlier plans. Read the easy version first, then write, then build one small focused demo, then publish and message Flint once.

**Why build after all:** many people have already DMed the Flint team and got no reply. A message alone is easy to ignore. **Working code about their own open problem is not.** But the build is **small and focused**: only the order book and the maker-account problem, not a whole exchange.

### Step 1: Understand Flint (Days 1–3)

Read [FLINT_EASY_ENGLISH.md](FLINT_EASY_ENGLISH.md), not the raw whitepaper.

| Day | Read | Then |
|---|---|---|
| 1 | Part 0 (the words) and Parts 1–3 | Explain Parts 1–3 out loud. Tell Claude "done day 1" for a short quiz. |
| 2 | Parts 4–6 (health, lending, **order book**) | Redo the 120 SOL example on paper without looking. Quiz. |
| 3 | Parts 7–15 | Explain Part 15's 9 points out loud. Quiz. |

### Step 2: Write your design notes (Day 4)

Write `flint-design-notes.md` **in your own words, rough is fine**:
- 3 smart things in Flint's design, and why
- 3 questions you'd ask them (include the maker-account problem)
- 1 thing you'd test first as an auditor

Paste it to Claude, and it will help you make it clean and clear. It stays your text.

### Step 3: Build "flint-lite" (Days 5–12)

**What it is:** a small Solana program that copies Flint's **Composite Book** and tries one idea for the **maker-account problem**. A Maker Book with a density strategy is the prop-AMM part, so you don't build a separate prop AMM.

**What it is NOT:** no funding, no oracle band, no lending, no liquidations, no ADL. Those are explained in your notes, not built.

| Stage | Days | Build | Done when |
|---|---|---|---|
| S1 | 5–6 | **Pure Rust matching library:** expand density and order-list quotes into price levels, merge books best price first, **pro rata** within a level, skip a maker that can't afford its level | The 120 SOL example passes as a test |
| S2 | 7–8 | **Anchor program, maker side:** `Market` and **one `MakerBooks` account per market** holding a fixed array of 32 slots, one per maker (zero-copy; whitepaper §1.2 says "one for its Maker Books"). `set_quotes` with **sequence numbers** (reject old updates) and slot expiry | Stale-update test passes |
| S3 | 9–10 | **Taker side:** simple trader accounts (USDC collateral, perp position). `take` instruction uses S1's matcher, then checks margin for the taker and every filled maker; **cancel the whole trade if anyone fails** | Fill and revert tests pass in LiteSVM |
| S4 | 11 | **The maker-account experiment:** design A (one maker account, like Flint today) vs design B (**risk-budget slices**: one small margin account per market for each maker). Use **different takers** for the two fills, and pass every live maker, as §4.4 requires. A script prints the **writable accounts** of a SOL fill and an ETH fill in each design | Design A: the two fills share a writable account. Design B: they don't, so Solana can run them in parallel. No made-up speed numbers. |
| S5 | 12 | Deploy to devnet. README: what you built, how it maps to the whitepaper, what design B gains and costs (idle capital, rebalancing) | Live on devnet, README done |

Rules for the build:
- **You must be able to explain every line.** Claude helps you build it step by step, and you explain each part back before moving on. DG's post welcomes agentic tools, but the interview will test your understanding.
- **If you fall behind, ship S1 + S4's written idea + your notes.** That's still a strong, honest signal.

### Step 4: Show it to them once, clearly (Day 13)

1. Record a **2-minute video**: the 120 SOL fill on your program, then the write-set comparison from S4.
2. Post a **short X thread** (4–5 posts) with the repo and video, and tag **@flint_trade_**. Public, useful work gets noticed and shared.
3. Send **one** short message to DG (@thedavidgorski) or Josh (@Josh_E_Wa): "I applied for the full-stack role. I built a small version of your Composite Book and tried one approach to the maker-account contention you mention in §1.2: [link]. Happy to walk you through it." **You** write and send it.
4. One polite follow-up after a week. No more.

### Step 5: Interview practice (Day 14 onward, while you wait)

- Mock interviews with Claude: your project walk-through, Flint's design, Solana basics, your own past projects.
- Use the rest of this guide (§5 questions, §6 gaps, §8 questions to ask, §13 contention) and [question-bank.md](question-bank.md).
- Ask early in the first call: do they hire in India as contractor or employee?

---

## 10. You don't need 100% of the whitepaper: what to know, and what to skip

The people interviewing you **wrote** the whitepaper. They won't test whether you can recite it. They'll test whether you understand **why** each design choice was made, the trade-offs, and how you'd build or break it. So spend your time on the *why*, not on formulas and tables.

| Whitepaper section | Know deeply (explain it, defend it) | Know in one or two lines | Skip (just know where it is) |
|---|---|---|---|
| §1 System overview | The program is the only authority. Objects and actors. **Parallel execution:** per-market accounts, read-only caches, memcpy publish, maker-account contention | — | — |
| §2 Cross-margin maths | Equity vs required margin. The health table (open / reduce-only / liquidatable). Gains at 90%, 0% for withdrawals, and why | Rounding always favours the protocol. Open orders reserve margin. Flash-loan bracket exists | The symbol table, equations (1)–(2) in detail, the leverage-cap formula, the square-root size factor |
| §3 Collateral, borrow/lend | Collateral at the low band edge, debt at the high edge. Settlement auto-borrows what you owe | Three settlement pools. Lending pools use deposit and borrow shares | Interest-rate numbers, listing-rule numbers |
| §4 Order book | **Everything. This is the core of the job.** Maker Books, the 3 quoting strategies, sequence numbers, expiry, the 5 matching steps, the 120 SOL example, no time priority | — | Lot and tick grid details |
| §5 Oracles | Multiple sources must agree. Quorum vs dispute. Risk stops in a dispute. Band. Forced-action price keeps liquidations working | Pyth and Pyth Lazer can't both vote. Credit and debt prices are separate types | The tier table numbers, band-width formula details, publish-time skew, market sessions |
| §6 Mark and funding | Mark = index at launch, cranked by keepers, expires so trading halts. Longs pay when the book is above the index | Premium from makers' impact prices. Cap so funding can't liquidate you within an hour. Per-second accrual, max 300 s per update | Equations (4)–(7) exactly, half-life smoothing details |
| §7 Fees | — | Taker fee, maker rebate, liquidation fee ≤ 500 bps | The fee-routing details |
| §8 Liquidation | **The 3 stages and why:** partial (25%) → backstop takeover → ADL. The insurance fund never holds positions. Socialised loss is for lending debt only | ADL picks the most profitable and most leveraged first, never closes at a loss, and the threshold falls over time | Equations (8)–(12), Table 9 numbers, cooldown details |
| §9 Delegates, passkeys | Scoped keys: a Quote-only bot key can't withdraw | Passkeys use WebAuthn and the secp256r1 precompile, valid 150 slots | Signed-challenge field details |
| §10 Governance | — | 24 h timelock on risk settings, separate pause key, Squads multisig | Table 11 |
| §11 Off-chain | **Everything. This is the full-stack part of the job.** Keepers and their jobs, server holds no user keys, pinned risk crate, chain-only mode, fee sponsorship | — | — |
| §12 Verifiability | — | Events are part of the transaction. The 4 things you must still trust | Table 13 row by row |

**Roughly:** know a third deeply, a third in one line, and skip a third. If you can explain the "know deeply" column **out loud, without notes, in your own words**, you know enough of the whitepaper.

**Better than reading the whitepaper again:** read §2 of this guide (the plain-English version), then open the whitepaper only to check a detail.

---

## 11. How to get the Flint team's attention

Most candidates send a CV and wait. You want them to think "this person already thinks like one of us". Do these, in this order:

1. **Make your GitHub ready to be looked at (half a day).** Pin your exchange engine, relayer, Jackpot and Relayer programs, and the SDK. Each needs a short README: what it does, how to run it, what's tested. They **will** click your GitHub before any call.
2. **Write "Flint design notes" (1–2 days).** A short public note or gist, 1–2 pages, in your own words:
   - 3–4 things you think are smart in their design, and why. For example: pro rata instead of time priority on Solana, the price band, the insurance fund paying a backstop instead of holding positions.
   - 3–4 open questions, written as questions, not criticism. For example: maker-account contention, over-quoting under pro rata, what is allowed inside a flash-loan bracket, forced prices staying valid for hours during an outage.
   - Your security angle: "here's what I would test first if I were auditing this."
   - This is the single best signal you can send. It shows you read the whole thing, understand the trade-offs, and think like an auditor.
3. **Send one short, specific message (after step 2).** Reply to or DM DG (@thedavidgorski) or Josh (@Josh_E_Wa) on X, who posted the role publicly, or post in their Telegram ([@flint_trade_official](https://t.me/flint_trade_official)). Something like: "Applied for the full-stack role. I read your whitepaper and wrote up a few thoughts: [link]. Happy to talk." Write it in your own words. **One message, then one polite follow-up after a week. Never spam.**
4. **Use their product if you can.** If the devnet app still works, trade on it and note any bug or confusing UX with clear steps to reproduce. They counted 862 bug reports in the competition, so they clearly value them. If the app is closed, skip this.
5. **Know your own projects cold.** Re-read your Jackpot and Relayer programs and exchange engine (§7 table). The first technical questions will be about your work, not theirs.

**If you think you've found a real security bug** while thinking through their design or using the app: report it **privately** to the team. Never post it publicly. That is the right way, and it's also a strong signal from an auditor.

---

## 12. What not to do

- **Don't try to memorise formulas, tables or exact numbers.** Know the idea; you can say "I'd check the exact value".
- **Don't read every file of Drift or Mango.** Only targeted reads with one question (the §9 plan). A whole codebase is weeks of work that won't come up.
- **Don't spend more than an hour fighting a repo's toolchain** (Anchor or Solana version mismatches). Read the code instead.
- **Don't go deep on options maths.** Know calls, puts, premium, delta, and why short options need more margin. That's enough for a perps role.
- **Don't decompile their program** or try to reverse-engineer private code.
- **Don't claim anything you can't explain line by line.** TraitForge and Panoptic are research and audit work, not code you developed.
- **Don't post vulnerabilities publicly.** Report privately.
- **Don't message them repeatedly or tag many team members.** One good message beats ten.
- **Don't wait until you feel "100% ready".** They said they aren't in a rush, but being visible and thoughtful in the next two weeks matters more than perfect knowledge.

---

## 13. The maker-account contention problem, thought through

### Should you try to solve it?

**Yes, but as "here's how I'd think about it", not "here's your answer".** The team (ex-Anza, Jito, Drift) has surely already thought about the obvious fixes. You won't beat them in a week, and you don't need to. What impresses them is that you:

1. understood **why** the problem exists,
2. can name the **real trade-off** underneath it,
3. can lay out 2–3 directions with honest pros and cons,
4. end with "which of these have you tried?"

That turns the interview into a design conversation between engineers, which is exactly what DG's post said they want ("ask the right questions, deliberate").

You **don't** need the whole whitepaper for this. You need four pieces: §1.2 (parallel execution), §2's health table (why a margin check needs the whole account), §4.4 (the 5 matching steps), and Solana's account-locking rules. That's about 2 days, not 2 weeks.

### The problem in plain words

- On Solana, many transactions can **read** an account at the same time, but if one transaction **writes** to an account, every other transaction that touches it (even just to read it) has to wait.
- Every fill **writes the maker's trader account**: its position changes and its balance changes.
- Because of **cross-margin**, a maker has **one account for all markets**. So a SOL-PERP trade and an ETH-PERP trade that both hit Maker A must take turns, even though they're in different markets.
- Market makers quote **every** market, so the busiest accounts on the exchange are exactly the ones every trade needs.

### The trade-off underneath it (this is the key sentence)

> **Cross-margin wants one global view of the maker's risk. Parallelism wants each market to touch only local state. You can't fully have both, so every fix gives up a bit of one to get more of the other.**

If you say only this one sentence clearly in the interview, you've already shown you understand the problem.

### Why the "obvious" fix doesn't work

*"Just store each market's position in its own account."* The positions do become separate, but the **margin check after every fill still has to read all of the maker's markets** to know if the maker is safe. A read of an account conflicts with a write by another transaction. So the trades still wait on each other. Pointing this out shows you know Solana's lock rules, not just the idea.

### A sharper version of the problem (ask it, don't assert it)

**What the paper says:** a trade *writes* the makers it fills (§1.2); a writer delays other transactions that *read* the account (§1.2); every *live* Maker Book must be passed (§4.4); limit orders "need no accounts" (§4.4), which suggests that makers do.

**My inference (their code is private):** Solana takes locks from the account list *before* the program runs, so an unfilled maker's trader account is locked too, whether it is passed writable or read-only. Example: a SOL trade fills A and passes B; an ETH trade fills B and passes A. They share no account that both write, yet each writes what the other reads, so they can't run in parallel. If that is right, two markets clash when they share any **live** maker, not only a **filled** one, and big makers quote everywhere. "Lazy margin loading" saves compute, not locks.

**What would prove it wrong:** unfilled makers not needing their trader account in the transaction.

### Second question: the unnumbered actions (§4.2)

Enable, disable and strategy reset carry no sequence number. A maker sends *enable*, then panics and sends *disable*. If *enable* lands last, the book is live again with old quotes. Expiry limits this, and so does the blockhash lifetime. Also, after a sequence reset, can an older in-flight quote be accepted? Ask how they handle both.

### A better account sketch (mine, not Flint's)

One account per market with 32 slots. Each slot: maker key (32), enabled + kind + padding (8), then nine u64s: fair bid, fair ask, price sequence, bands sequence, last stamp slot, opened slot (grace period), max age in slots, filled bid size, filled ask size (72), then the strategy (1,024). Slot = 1,136 bytes; account = 36,392 bytes with the 8-byte Anchor tag and market key. A guess that fits: an order-list level of 24 bytes (price, size, expiry) x 21 x 2 = 1,008, and 22 levels would be 1,056, over the 1 KiB limit.

### Three directions, with honest trade-offs

**A. Risk-budget slices (closest to your own experience).** The maker's main account gives each market a **pre-approved slice of margin**, held in a per-market sub-account. A fill only checks and writes that market's slice. The main account counts every slice as fully used, so the global view stays safe. When a slice runs low, the maker or a keeper tops it up from the main account (that one transaction touches both).

- **Good:** fills in different markets stop waiting on each other, and margin checks stay **atomic at fill time**, matching Flint's rule that every maker must pass margin or the trade reverts.
- **Cost:** capital sits idle in slices, so it's less efficient than true cross-margin. Rebalancing adds transactions and a little latency, and a slice can run dry in a fast market.
- **Your link:** this is the same idea as the **fund reservation** in your LordsPot exchange settlement design. Reserve first, then trade against the reservation.

**B. Deferred settlement (fill now, update the maker later).** A fill only writes the market's own state and appends to a per-market **event queue**. A permissionless crank later applies the fills to the maker's account.

- **Good:** very parallel. This is how Serum and OpenBook worked, and Mango v4 perps also use an event queue consumed by a crank (check the `instructions/` folder when you re-clone).
- **Cost:** at fill time the program **can't see the maker's true state**, so a maker could be over-filled across markets before the crank catches up. That breaks Flint's "every maker must pass margin or the whole trade reverts" rule. Phoenix deliberately went **crankless** with atomic settlement for exactly this reason. **Flint chose atomic, so this direction goes against their design.** Say that out loud; it shows you know the history.

**C. Opt-in isolated maker accounts.** Makers who care more about throughput than capital efficiency run one account per market, or per group of markets. Makers can already do this today by using several trader accounts. The protocol question is whether to make it first-class, for example with easy transfers between a maker's own accounts.

- **Good:** simplest, with zero new risk logic.
- **Cost:** no cross-margin for those makers, and the maker manages the split.

**What I'd suggest:** "I'd look at **A** first, because it keeps your atomic margin check and only trades some capital efficiency for parallelism. **B** is the most parallel, but it gives up the atomic check you clearly chose on purpose. **C** is already possible today. Which of these have you explored?"

### What not to do with this

- **Don't** present it as "I solved your research problem". Present it as "here's how I'd reason about it".
- **Don't** build a big version. The one-day write-set experiment in flint-lite (§9, Step 3, stage S4) is enough to show the idea.
- **Don't** invent numbers (throughput gains, latency). You haven't measured anything, and they'll ask.
- **Do** put a short version (half a page) in your "Flint design notes" (§11), and keep the full version for the interview conversation.
