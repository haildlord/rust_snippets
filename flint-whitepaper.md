![Flint](<Base64-Image-Removed>)TECHNICAL WHITEPAPER

Flint DEX: An OnChain Order Book Perpetual Futures Exchange on Solana

Cross-margined perpetuals with multi-asset collateral, powered by borrow/lend

Draft v0.8, Last Updated: October 30, 2026

|     |
| --- |
| Abstract. Flint DEX is an onchain order bookperpetual futures exchange. Positions are cross-margined against multi-asset collateral: any listed spot asset can back them,and a built-in borrow/lend market lets traders borrow against what they hold. PnL settles in a stablecoin, and a loss the trader cannot pay in cash is borrowed automatically from that stablecoin’s lending pool. Each trader account nets spot collateral, borrows and perpetual positions into one USD-denominated equity figure, checked against initial and maintenance margin by a deterministic risk engine. Liquidity is supplied primarily by market makers who stream quotes into onchain quoting slots (“Maker Books”), merged at match time with limit orders from any trader into a single onchain order book, the “Composite Book”. Prices can draw on several independent oracle providers, are cross-checked onchain, and are published as a band: collateral is valued at the low edge and debts at the high edge. A separate price keeps liquidations running through short oracle outages. Unhealthy perpetual positions are handled in three stages: 1) partial liquidation against the book, 2) takeover by a backstop liquidator (who can be rewarded by the insurance fund), and 3) auto-deleveraging against profitable positions on the other side of the same market.Unpaid debt in the lending markets is handled separately: the insurance fund pays first, up to what it holds in that asset, and any remainder is socialised across lenders of that asset as a haircut.<br>Every rule that affects a participant’s balance is enforced by the program, and every state change is recorded as a typed onchain event. The off-chain services that index, display and relay activity have no authority: a user can bypass them entirely and rebuild the same view from the chain. The one off-chain role the exchange does need – the keeper – is permissionless: anyone can run one. <br>Keywords: perpetual futures, onchain order book, cross-margin, multi-asset collateral, borrow/lend, decentralised exchange, Solana, oracles, auto-deleveraging, verifiability |

Foundations

# Introduction

Perpetual futures dominate crypto volume, and onchain venues compete largely on promises: fair liquidation, honest prices, and solvency. Many run a central matching engine or risk engine off chain and settle its output onchain, so the chain is little more than a ledger of the operator’s decisions.

Flint DEX, by contrast, is fully onchain: it is an order book perpetual futures exchange in which the order book, matching and risk engine all run inside a Solana program. Matching, margin, price validation and loss allocation are program rules rather than operator discretion, and every rule that moves a trader’s money can be replayed and checked from public data.

Four core design choices shape Flint:

1. One account, many collateral assets. Any listed spot asset can back perpetual positions, and a built-in borrow/lend market lets traders borrow against their holdings. Spot collateral, borrows and perpetual positions in one account net into one USD equity figure (Sections 2 and 3).
2. A maker-ready onchain order book. Onboarded makers stream quotes into Maker Books, which the program merges with limit orders from any trader into one onchain order book, the Composite Book(Section 4).
3. Adversarial oracle price handling. Multiple providers are reconciled onchain and risk-taking halts when they disagree, while forced actions continue on the last accepted price (Section 5).
4. Permissionless and optional infrastructure. The Flint Server, the Terminal Application and the Maker Dashboardare conveniences, not authorities. None of them holds user keys, none can move funds, and everything they show can be rebuilt from the chain. Keepers are needed to keep the exchange running, but the role is permissionless: anyone can run a keeper, and the program checks every input (Sections 11 and 12).

CONTENTS

Foundations

[Introduction](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.h3kpnnlr66fm)

[1 System Overview](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.hvrjtn9f9iz8)

Trading Architecture

[2](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.hrtq2sebmrjt)[Core](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.hrtq2sebmrjt)[Cross-Margin Math](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.hrtq2sebmrjt)

[3 Multi-Asset Collateral and Borrow/Lend](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.mn7vxohl955x)

[4 Market Structure: the OnChain Order Book](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.33ukpylaoham)

Market Economics

[5 Oracle System](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.5e7rtdh5cljd)

[6 Mark Price and Funding](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.fjc7zq4iwn71)

[7 Fees](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.hgujm8pme1ou)

[8 Liquidation and Loss Handling](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.b8se9wwke4zo)

Protocol Independence

[9 Authorisation: Delegates and Passkeys](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.7qnmvoebue1z)

[10 Governance, Timelocks and Safety Controls](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.ss1gj6h4ot)

[11 Off-Chain Components](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.do4yc7g0nkoe)

[12 Verifiability](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.dciq6g6acleg)

[13 Conclusion](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.r6vk3eibf2zm)

[References](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.x8xobaj1mz8i)

[Appendix Default Parameters](https://docs.google.com/document/d/1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ/export?format=html#h.njr6uyy31rrj)

Specific parameter values in this document are the program’s defaults and are not commitments to final values. Deployed markets may be configured with different onchain values.

1. # System Overview


The onchain program lists every product and every bookand settles every trade. Everything that affects user balances is determined by onchain code. No one, including Flint Operations Inc., can move user funds or affect user positions in violation of the program’s rules.

Each product is either a spot asset or a contract.

The first deployed contract type is the linear perpetual, and each listed contract, such as SOL-PERP, trades in its own onchain order book. The risk engine is built so that additional types of contracts, including dated futures and options, can be added later.

1. ## Objects and Actors


Table 1: Principal onchain objects.

| OBJECT | CONTENTS |
| --- | --- |
| Product Catalog | Registry of listed spot assets and contracts, each with a unique id and its risk parameters. |
| Spot Market | One asset’s vault, deposit weight, borrow margins and lending pool (deposit shares, borrow shares, interest curve). |
| Linear Perpetual | One contract’s grid (lot and tick size), funding parameters, fees, open-interest and position caps, liquidation and ADL settings. Its margin schedule, mark and funding state are mirrored in the shared contract cache. |
| Trader Account | All of one trader’s spot balances, borrows and perpetual positions, with running health totals. |
| Maker Books | Up to 32 Maker Books for one market, one per maker, where makers stream their quotes. |
| Limit Order Book | Resting limit orders for one market. Together with the Maker Books it forms the market’s Composite Book (Section 4). |
| Oracle Cache | Published, validated prices for every asset, with their validity windows. |
| Insurance Fund | Funds that pay rewards to backstop liquidators and absorb unpaid lending debt first. It never holds positions. |

Three classes of participants act on these objects.

Traders andmakersdeposit, borrow, quote and trade. Each maker controls its own Maker Book per market, and trades use a pro-rated virtual composite book of all makers’ books.

Keepers run permissionless upkeep: syncing and publishing oracle prices, cranking each contract’s mark and funding, settling PnL, liquidating and driving auto-deleveraging (Section 11.1). The exchange needs at least one keeper running, anyone may act as one, and the program checks every input.

The admin lists markets, grants makers the right to quote and proposes parameter changes, which are timelocked; a separate pause key can pause spot operations and switch funding off or on. At launch, Flint Operations Inc.holds the admin role through a multisig, and the aim is to decentralise these powers over time (Section 10.2).

The program is the only component that holds funds or decides outcomes. Traders and makers can work with the program with nothing but an RPC endpoint and a wallet via chain-only mode in the Terminal Applicationand the maker client library (Section 11.3).TheFlint Serveris an optional layer that adds history, streaming and fee sponsorship, and it serves the Maker Dashboardand the Terminal Application. Oracles supply signed inputs that the program checks against one another. Keepers choose when to call an instruction and which eligible target to name, but the program decides whether and how the action applies.All actions which affect users’ positions are fully governed by onchain code.

![](https://docs.google.com/drawings/d/1X0TdDYJasIMLx3KZfZZeB4M_a_GXEOIYnBZvAfdnExgh5UWPPLCiT_WZOlgfw0Ic379_vwa0E0pIY0iHG7E4b3VICc6LvxSnRYoPY0PTJGYH31XMh3USnA/image?parent=1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ&rev=1&drawingRevisionAccessToken=GJ2sh2gXRjZumw&h=411&w=625&ac=1)

Figure 1: System architecture.

2. ## Parallel Execution


Solana runs transactions in parallel whenever they do not write to the same account. Any number of transactions can read an account at once, but if a transaction writes to an account, it causes “account contention”, during which any other transaction that reads the account is delayed . Flint lays out its state so that ordinary trading writes only to accounts that belong to one trader or one market, preventing contention as much as possible.

Per-market state. Each contract has its own accounts: one for its fee and open-interest totals, one for its Maker Books and one for its Limit Order Book. A trade writes those, the taker’s trader account and the trader accounts of the makers it fills against. Trades in different markets that cross different makers therefore share no writable account and can run in the same block. Trades in one market are ordered, as an order book requires.

Shared caches are read-only on the trading path. The prices and market data that every action needs live in three program-wide caches:

- the oracle cache (every asset’s validated price band and forced-action price),
- the spot product cache (each spot market’s share prices and risk weights) and
- the contract cache (each contract’s mark and funding state).

Trades, deposits, withdrawals and liquidations only read these caches. Only keeper instructions write them; a deposit, for example, accrues interest on its own spot market in place and leaves the cache to the next keeper sync.

The oracle cache is staged, then copied. The oracle cache is one account with a row for each listed asset. To avoid write-locking, keepers write checked oracle updates to a working copy. A separate permissionless publish instruction then copies the whole working copy over the published copy with a single memory copy (memcpy) of the header and every row. Publishing does no price arithmetic, so the publish action causes a minimally brief lock.

Remaining contention:Keepers updatethe shared cache in brief multi-asset writes. Maker trader accounts also contend: a fill writes the maker’s trader account, so two trades that cross the same maker serialise even when they are in different markets, and a maker quoting many markets is one writable account shared by all of them. Promoting parallelism further, in particular around maker accounts, is the focus of ongoing research.

Trading Architecture

2. # Core Cross-Margin Math


Each trader account is cross-margined: every position the user controls contributes to or consumes one shared pool of equity, with a unified account health number determining what the user may do.

Notation. The index a runs over the asset set 𝒜, including settlement assets without a stored spot balance. The index i runs over the perpetual-record set 𝒫: records with a held position, live resting orders, or unsettled amounts, including flat records. 𝒫a is the subset that settles in asset a. The superscript asterisk selects initial margin (IM) or maintenance margin (MM).

| Symbol | Meaning | Unit |
| --- | --- | --- |
| Sa | Net spot balance of asset a before adding risk-adjusted perpetual PnL. Includes idle deposits and lending, less borrowing. Can be positive or negative. | Asset a units |
| Gaini  , Lossi | Non-negative unrealised gain and loss on the held position, valued at mark. | Settlement-asset units |
| Ri | Net unsettled realised PnL, fees, rebates and funding. Funding includes amounts already booked and further accruals through the market’s last funding update. Can be positive or negative. | Settlement-asset units |
| Fi | Reserve for taker and liquidation fees, calculated on the worst reachable position size at mark. Rounded up to quote ticks, then converted to settlement-asset units. | Settlement-asset units |
| Ai | Resting-order losses relative to mark, summed across both sides without offsetting gains. Reduce-only quantity is limited to the held position it can close plus opposite-side opening quantity, allocated to the worst execution prices first. | Settlement-asset units |
| hi | Fraction of unrealised gains included when calculating account health. Applies only to Gaini. Unrealised losses are included in full (Section 3.2). | Dimensionless |
| RiskPnLi | PnL of perpetual record i after risk adjustments. Added to its settlement-asset balance before calculating account equity and margin requirements. | Settlement-asset units |
| Ba | Balance of asset a after adding the risk-adjusted PnL of all perpetual records that settle in that asset. Can be positive or negative. | Asset a units |
| wa | Fraction of the USD value of the positive part of Ba included in account equity. | Dimensionless |
| pacredit, padebt | pacredit is the USD price used to value credit balances. padebt is the USD price used to value debt balances and convert perpetual notionals from settlement asset a to USD (Section 5.3). | USD per asset a unit |
| Nᵢ | Margin notional shared by IM and MM. From the held position, fill each side’s live orders separately, best price first; reduce-only orders count only while closing the position. Take the larger absolute ending position, value it at mark using the settlement asset’s debt price, and round up to USD atoms. | USD |
| fi⋆(n) , ga⋆ | fi⋆(n) is the initial or maintenance margin fraction for perpetual i at notional n. The input n is measured in integer USD atoms. ga⋆ is the initial or maintenance margin fraction applied to the USD value of debt max(−Bₐ,0). | Dimensionless |
| E , M⋆ | E is account equity after risk adjustments. M⋆ is the required initial or maintenance margin. | USD |

To calculate account health: first, calculate risk-adjusted PnL for each position. Then, for each asset, net positions that settle in that asset. Each sum uses the quantities and risk parameters of the asset or position being summed:

![](<Base64-Image-Removed>)

![](<Base64-Image-Removed>)

![](<Base64-Image-Removed>) (1)

Equation (1) gives account equity. Equation (2) combines position margin with borrowing margin to give required initial or maintenance margin:

![](<Base64-Image-Removed>) (2)

Rounding is conservative:

- Lending shares convert to asset atoms downward and borrowing shares upward.
- Positive-PnL weighting rounds down in quote ticks; the fee reserve rounds up on that grid, before conversion to settlement-asset units.
- Collateral USD value and its subsequent deposit weighting round down.
- Liability USD value and subsequent borrowing margin round up.
- Perpetual notional is rounded up after aggregate USD valuation, then its margin charge rounds up. The margin schedule uses the floored integer square root of notional in USD atoms plus one.

Table 2 gives the resulting account states.

A negative resulting currency balance is treated as borrowing for both initial and maintenance margin, even before settlement.Every position reserves taker and liquidation fees on its worst reachable size at the mark, rounded up in quote ticks before conversion to settlement-asset units, as a loss on its PnL leg.

Table 2: Account states by health.

| CONDITION | EFFECT |
| --- | --- |
| E \> 0 and E ≥ MIM | The account may open or grow positions and borrow. A withdrawal recomputes equity and margins with positive unrealised gains weighted at zero, and must leave equity covering initial margin plus its upward-rounded 5% buffer. The leverage cap is checked separately using ordinary health. |
| E \> 0 and<br>MMM ≤ E < MIM | The account is safe from liquidation but may only reduce risk. |
| E ≤ 0 or E < MMM | The account may be liquidated. |

Initial margin is no lower than maintenance margin. Traders may additionally set an account leverage cap λ, which adds the test E ≥ ⌈λ−1X⌉ and never alters maintenance. Gross risk exposure is X = ∑i∈𝒫Ni \+ ∑a∈𝒜![](<Base64-Image-Removed>)padebt, using the conservative rounding above. Within a flash-loan bracket, ordinary account-margin checks are deferred; the bracket must finish by passing the withdrawal test, including any account leverage cap.

The comparisons use the valuation required for each action. Forced actions compute equity and margins using the applicable fair price for both collateral and liabilities (Section 5).

3. # Multi-Asset Collateral and Borrow/Lend


Listed spot assets can be enabled as collateral at set deposit weights. PnL, funding and fees settle in one USD stablecoin per contract. A trader whose settlement balance runs short borrows the stablecoin against the rest of their collateral, and lenders earn the interest.

3. ## Collateral pricing


Collateral and debts are valued at opposite edges of a price band around the oracle price (Section 5.3 and Figure 2): collateral at the low edge and debts at the high edge. When sources diverge within the tier's limit, or go quiet, the band widens, so the same collateral supports less borrowing.

Forced actions (Section 8) do not use the band: liquidation, backstop liquidation, auto-deleveraging and socialised loss value collateral and debt alike at the single forced-action fair price of Section 5.4.

![](https://docs.google.com/drawings/d/1rNZf3xgsb_m7HffPcH8KIarka5S8r-iKSH2fiBJw_RG77G_26kl91E2jASabS86qlJphbIWTJScZNsU9ucBLwlyurtM0zBkXZq9qlcFg0ekI6_DZKhBirw/image?parent=1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ&rev=1&drawingRevisionAccessToken=-O0JG_I2-0-Nhg&h=284&w=625&ac=1)

Figure 2: Collateral and debts are valued at opposite edges of a price band.

4. ## Unrealised and realised PnL


Unrealised PnL is valued at mark. Losses count in full. Gains count at a share set for each contract (90% on most), and at zero when checking a withdrawal – so that a trader cannot push the price up, or pair a long and a short across two accounts, and walk away with the paper gain before it is paid from realised losses.

Realised PnL, funding and fees count in full, and stay on the position until someone settles them.

5. ## Settlement and the lending pool


Each contract settles in a currency chosen at listing. The contract keeps three settlement pools in that currency’s vault, one each for realised PnL, funding and fees. Anyone can settle a position, and settling moves no tokens out of the vault.

Each leg owed to the trader is paid from its own pool, up to what that pool holds. Each leg the trader owes is paid into its own pool, first from what the same settlement pays out, then from idle cash, then from the trader's lent balance. The rest is borrowed from the lending pool on the trader’s behalf.

6. ## Borrowing and lending


Each spot market runs a lending pool with deposit and borrow shares.

The borrow rate at 100% utilisation moves between about 72% and 179% nominal APR (about 105% to 500% APY with per-second compounding). A new market starts at 179%. Target utilisation is set per market between 5% and 95%. The protocol takes at most 10% of the interest, out of the lenders’ share; it does not raise the borrow rate. A global ratio sends a share of collected fees to the insurance fund.

Listing rules bound the risk weights:

- a borrowed asset's initial margin factor is at least 50%,
- its maintenance factor at least one third,
- deposit weights are at most 99%, and
- the liquidation bonus is at most half the maintenance factor.

4. # Market Structure: the OnChain Order Book


Flint is an onchain order book: the whole order book lives in program accounts, and every match happens inside the program.

Each market has two sources of liquidity:

- Maker Books, where onboarded market makers stream their quotes, and
- a Limit Order Book, where any trader can rest limit orders.

At match time, the program merges them into a single “Composite Book”: all of the market’s Maker Books and limit orders, sorted best price first (Figure 3). Takers always trade against the Composite Book. Matching is by price, then pro rata by size within a price level. There is no time priority, so makers compete on price and depth rather than speed.

![](https://docs.google.com/drawings/d/1ffabjkxgZYxrvxuTs_5su8_XaOrG1QMpDmK-ySCXRdm42Cy0RpWithuTwbTLMhMGc_0s2aX3YvlPvKWn7H0CX9lFbnlZb_u50z6eKfKqXD2oNgeuRQLA8A/image?parent=1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ&rev=1&drawingRevisionAccessToken=lMLpNAb1vmnlNg&h=445&w=625&ac=1)Figure 3: How an order walks the Composite Book. Each maker’s Maker Book and the Limit Order Book are merged into one Composite Book. A 120 SOL buy takes the whole best level, then splits the next level pro rata between two makers. Section 4.4 walks through the example.

7. ## Maker Books


Each market has one Maker Book per maker. Makers are onboarded by Flint Operations Inc. at launch; the aim is for maker access to become permissionless. A maker opens its own Maker Book and writes its quotes there, and can write only to its own book. Each Maker Book holds one quoting strategy (up to 1 KiB) in one of the three forms below:

* * *

Table 3: Maker quoting strategies.

| STRATEGY | DESCRIPTION |
| --- | --- |
| Order list | Explicit price and size levels, up to 21 per side, each with its own expiry. |
| Density | Fair prices for each side set by the maker, plus up to 30 bands per side giving the size per tick at set distances (in ticks) from the fair price. |
| Relative density | Like density, but distances are a percentage of the fair price, so the curve scales with price. Band edges round away from the fair price, so a band is never tighter than requested. |

![](https://docs.google.com/drawings/d/1A1xaaovEsednWueg3e4jNBS1BY4KZ45SKRKZ-pssate5NzzcsJ_cXuUrm3G1cDwoginpd48XQFDrZ26voSf-662uWiY9cZDE8uBCxWArFVFCAfMeIJLRBQ/image?parent=1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ&rev=1&drawingRevisionAccessToken=Pj6y-q7Vt3WfBA&h=267&w=625&ac=1)Figure 4: The three quoting strategies a maker can use in its Maker Book. Every write of quote levels carries a sequence number, so a late write can never overwrite a newer quote (Section 4.2).

With density quoting, a maker moves its whole curve by updating only its fair prices (one per side), a 32-byte update that can be sent every slot. Fills eat into a side’s quote from the inside out, so a maker’s exposure never grows faster than its curve allows.

8. ## Stale-quote protection


Solana does not guarantee that transactions land in the order sent. As a result, every write of quote levels carries a sequence number that must be higher than the last one accepted, and a write that arrives late is rejected instead of overwriting a newer quote. Enabling or disabling a book and resetting its strategy are not numbered.

Density strategies keep separate counters for the fair price and for the bands.

Order-list levels carry an expiry slot, and density bands expire a set number of slots after the fair price was last stamped, so a maker that goes silent stops quoting. Every fill records the exact sequence numbers it matched against.

9. ## Limit Order Book


Any trader can rest limit orders in a market’s Limit Order Book, up to eight per side per market and one per price per side. Expired orders stop reserving margin as soon as they expire, and come off the book later: a trader's own expired orders are retired at its next placement, anyone can prune them, each taker order prunes up to 16 that it passes, and a permissionless account sync retires an account's dead orders. If an account falls below initial margin or its own leverage cap, anyone may cancel its orders that could add risk; below maintenance, all of them.

10. ## Matching: how an order walks the Composite Book


1. The taker passes the makers to trade against, in ascending order of account id. Every Maker Book that is live (enabled and past a short grace period after opening) must be passed, or the order is refused. Resting limit orders need no accounts; they fill on the book itself. Each Maker Book is treated as its own sorted list of prices, and the Limit Order Book is one more.
2. The program merges them into the Composite Book, best price first. Equal prices rotate across makers.
3. Before using a maker’s level, the program checks that the maker can afford it. If not, the rest of that maker’s quote is skipped and the order continues with the other makers. A resting limit order that would take its poster past the contract's position cap is passed over, and the orders behind it still trade.
4. Levels fill in price order. A partially filled level is shared pro rata among its makers.
5. After the fills, every maker and the taker must pass their margin checks; if any fails, the entire trade reverts.

Maker margin state is loaded only for makers the order actually fills against, so unfilled makers cost no margin computation.

Example. Figure 3 shows a taker buying 120 SOL with a limit price of 180.05. The best ask, 180.02, offers 70 SOL: 40 from Maker A, 20 from Maker B and 10 from limit orders. The taker needs more than the whole level, so all three fill in full. The taker still needs 50 SOL. The next level, 180.03, offers 100 SOL: 50 from Maker A and 50 from Maker C. There is no time priority, so the 50 SOL is split pro rata to size and each maker fills 25. The order is now complete at an average price of about 180.024, and the 180.05 level is never reached. Finally, the taker and every maker that filled must still meet margin, or the whole trade reverts.

11. ## Contract grid and limits


A contract defines a lot (10−l units of the underlying) and a tick (settlement-currency atoms per tick). A listing is rejected unless the oracle’s precision can price one lot to within half a tick. Each market has an open-interest cap and an optional per-trader position cap; each account holds up to eight perpetual positions by default (a market in which the account only rests orders counts as one).

Market Economics

5. # Oracle System


Prices can draw on several independent providers, are checked against one another onchain, and are published as a band rather than a single number. Actions that add risk need a healthy band; forced actions such as liquidation use a separate price that keeps working through short outages.

12. ## Oracle providers


Each asset’s oracle entry has four source slots. Each slot binds one provider feed, and any slot may hold any supported provider, so an entry can mix providers but never has more than four sources. At launch, Flint supports three providers: Pyth \[1\], Pyth Lazer \[2\] and Chainlink \[3\].

Table 4: Oracle providers supported at launch, and the checks applied to each.

| PROVIDER | INPUT | CHECKS |
| --- | --- | --- |
| Pyth (pull) | Posted price-update account | Full verification only; feed id and account must match. |
| Pyth Lazer | Ed25519-signed report, checked by Pyth’s verifier program | Feed id, exponent, minimum publisher count, market session. |
| Chainlink | Onchain transmissions account | Feed description, decimals, round id. |

Every price sample must be positive, must not be dated in the future (beyond a small tolerance), and must be newer than the last one accepted. A replayed or older sample is ignored. Configuration also rejects fake redundancy, such as the same source listed twice or Pyth and Pyth Lazer both voting on one entry, since they are one publisher network.

13. ## Source reconciliation


An entry is either a quorum entry (at least two voting sources) or a single-source entry. On each sync the program (i) drops samples that are stale, too uncertain, or unreadable; (ii) checks that all live sources published close together in time, entering dispute if not; (iii) finds the largest group of sources that agree pairwise within the tier’s divergence limit and form a majority of voters; and (iv) takes the primary member in quorum as the authority, pricing at that member’s print. Two rival groups of equal size are separated by their internal spread when that is decisive; otherwise the entry enters dispute. The outcome is one of the five modes in Table 5.

Table 5: Oracle resolution modes.

| MODE | MEANING | RISK-INCREASING ACTIONS |
| --- | --- | --- |
| Quorum | A majority of voters agree | Allowed; normal band |
| Subquorum | No majority, but two or more fallback sources agree | Allowed; band widens over time |
| Solo | One fallback source live | Allowed; band widens over time |
| Dispute | Live sources disagree or are out of step | Blocked |
| Unavailable | No live source | Blocked |

14. ## The price band


The band half-width b is the largest of: the largest member confidence plus the authority’s distance from the group median, each capped per tier; the spread within the agreeing group; the distance from a 150-second TWAP; the distance from an EMA; and a per-tier floor. It is capped at a per-tier maximum and, in subquorum and solo modes, widens at a fixed rate per second until quorum returns. Once the evidence behind a quorum price has lapsed (at most 150 seconds after it was evaluated), or a fallback member’s own freshness deadline passes, the band jumps to the tier maximum until the next sync. With authority price p the program publishes

![](<Base64-Image-Removed>)(3)

the collateral-credit and liability-cover prices respectively. They are distinct types in the implementation, so one cannot be supplied where the other is required.

15. ## Forced-action fair price


Liquidation, backstop liquidation, auto-deleveraging and socialised loss use a forced-action fair price instead of the band: the last price the oracle accepted. It remains usable through a dispute or loss of provider until a tier-specific deadline measured from the source’s publish time. Risk-taking therefore stops the moment prices are in doubt, while the protocol retains the ability to close unhealthy accounts.

16. ## Oracle tiers


Each asset belongs to one of four tiers (longtail, liquid alt, major and stable), whose default limits appear in Table 6. A price move larger than the tier’s move limit (5,000, 3,000, 2,000 and 500 bps respectively) resets the TWAP and EMA history.

Table 6: Default limits by oracle tier.

| LIMIT | LONGTAIL | LIQUID ALT | MAJOR | STABLE |
| --- | --- | --- | --- | --- |
| Maximum confidence (bps) | 200 | 100 | 50 | 10 |
| Maximum source divergence (bps) | 400 | 200 | 100 | 50 |
| Band floor (bps) | 200 | 100 | 50 | 10 |
| Band maximum (bps) | 2,500 | 1,000 | 500 | 200 |
| Fallback widening (bps/s) | 100 | 50 | 20 | 5 |
| Freshness, quorum (s) | 1,800 | 600 | 300 | 180 |
| Freshness, fallback (s) | 7,200 | 1,800 | 900 | 600 |
| Forced-price lifetime (s) | 86,400 | 21,600 | 10,800 | 7,200 |
| Publish-time skew (s) | 7,320 | 1,920 | 1,020 | 720 |

17. ## Market sessions


For assets with trading sessions, such as US equities via Pyth Lazer, prints from any session the venue trades in (regular, pre-market, post-market and overnight) are accepted; prints from a closed session are refused, and an older print arriving late cannot displace a newer one. While the venue is closed, the last print ages out under the normal freshness rules.

18. ## Publication


Keepers write checked prices into the working copy of the oracle cache and then publish the whole copy in one step (Section 1.2). Trading instructions read only the published copy and check each price’s validity window at the moment of use, so they never wait on an oracle update and never see a half-written one.

6. # Mark Price and Funding


The mark price is derived from the underlying’s oracle price, converted onto the contract’s tick grid. Funding draws the book toward the mark, accruing continuously and capped so that funding alone cannot carry a position from initial margin to liquidation, or from maintenance to bankruptcy, within one hour.

19. ## Mark price


The mark is computed onchain; nobody submits it directly. Keepers crank the price pipeline: they sync each oracle into the working cache and publish it (Section 1.2), then call a permissionless instruction in which the program reads the published index, derives the mark (Equation 4), advances funding and renews the mark’s validity, all in one step. The keeper chooses only when this runs. Each mark carries a short validity window that cannot outlast the oracle’s own evidence; if no keeper renews it, the mark expires and trading in that market halts. The settlement currency is valued at par when constructing the mark; any depeg appears instead on the collateral side, where the currency is priced at its own oracle.

At launch the mark is the index on the contract’s grid; the exchange’s own book price does not yet enter it. As activity on the exchange grows, the book price will be factored into the mark alongside the index. Let I be the index: the underlying’s forced-action fair price (Section 5.4), in settlement-currency atoms per unit of the underlying. With a lot of ℓ units and a tick of τ atoms, the mark in ticks per lot is

![](<Base64-Image-Removed>)(4)

Until then, the book enters through funding. The premium π (Section 6.2) measures how far the makers’ impact prices sit from the index I, and funding (Section 6.3) charges that gap to the side the book favours: longs pay when the book trades above the index, shorts when it trades below. Funding therefore pulls traded prices back toward the index.

20. ## Premium from impact prices


The program walks a fixed probe size into each side of the Maker Books, counting only liquidity within 500 bps of the mark. With index I and average fill prices Pbid, Pask,

![](<Base64-Image-Removed>)(5)

The premium is zero whenever the index lies within the impact spread, and a side too thin to price contributes nothing.

21. ## Funding rate


With carry rate c, carry clamp γ and margin fractions fIMand fMM, the hourly rate is

![](<Base64-Image-Removed>)(6)

![](<Base64-Image-Removed>)(7)

Here and below, clamp(value, lower, upper) restricts value to the interval from lower to upper. Within each UTC hour the applied rate moves toward new samples with a half-life (default 30 minutes); each new hour starts afresh from its first sample after the boundary. The cap uses the narrowest gap between the initial and maintenance fractions at any position size; since maintenance is kept between one half and two-thirds of initial margin, the same cap bounds both the distance from initial margin to liquidation and the distance from maintenance to bankruptcy. Defaults are rmax=0.05% per hour and c=0.

22. ## Accrual


Funding accrues per second into cumulative long and short indices. A position owes its size times the change in index since its last checkpoint. Sub-tick remainders carry forward, so settling in many small steps sums exactly to one large step. Unsettled funding already counts in account health. Each funding update charges at most 300 seconds of elapsed time by default, so a lapse in keeper activity is never charged retroactively.

7. # Fees


Both takers and makers are subject to the market’s fee schedule. Takers pay a fee on every fill. Makers either pay a fee or receive a rebate, depending on the schedule.

Table 7: Fee schedule.

| ITEM | RULE |
| --- | --- |
| Taker fee | Set per market according to the fee schedule. A taker pays a fee on its fills. |
| Maker fee or rebate | Set per market according to the fee schedule. A maker either pays a fee on its fills or receives a rebate, funded from the taker fee and rounded down. |
| Fee routing | Fees left after costs of sales (like rebates and affiliate revenue share) are split by a configurable ratio between destinations such as the protocol and the insurance fund. |
| Liquidation fee | Charged to the liquidated account in addition to the taker fee; at most 500 bps and never more than the account’s remaining equity. A fixed share is paid to the liquidator. |

Fees are set at listing and adjustable by the admin. Fees are recorded on each position separately from PnL and funding.

Collected fees are automatically swept and routed by a configurable split.  Different routes are possible: the split sets what percentage of fees goes to the protocol, the insurance fund or other destinations. A sweep can only take what the settlement pool actually holds, because fees are a claim on that pool in the same way as a profitable trader’s PnL.

8. # Liquidation and Loss Handling


Flint handles losses on two separate paths (Figure 5).Perpetual positions go through three stages: partial book liquidation, backstop liquidation (a position takeover, rewarded by the insurance fund), and auto-deleveraging. Each stage is used only if the one before cannot restore the account, and all three are permissionless. Unpaid debt in the lending markets follows a separate path: socialised loss (Section 8.4). Every stage uses the forced-action fair price (Section 5.4).

Two design choices set Flint apart from the common “liquidate, then insurance fund, then ADL” pattern.

First, the insurance fund does not take over positions or absorb perpetual losses directly. Its role in the perpetual path is to pay someone else, a backstop liquidator, to take a distressed account over (Section 8.2). The only losses it absorbs itself are unpaid debts in the lending markets, such as a settlement-currency borrow left behind once an account’s perpetual losses have been settled (Section 8.4).

Second, a perpetual loss that nobody takes over is not spread across the protocol at large. It is closed against profitable positions on the opposite side of the same market, in a set order and at a bounded price (Section 8.3).

Where socialised loss fits. Socialised loss is not a stage of the perpetual waterfall itself. It applies only to lending debt: a borrow that is still unpaid after the borrower’s collateral is gone. A perpetual loss can only reach this path after the account’s positions are closed and the loss has been settled into a settlement-currency borrow (Section 3.3); from then on it is ordinary lending debt. The insurance fund pays first, and only then do lenders of that asset take a haircut. The program rejects a write-off for any account with an open perpetual position, since the settlement pool may still owe it a gain.

![](https://docs.google.com/drawings/d/1Y217UtgczDi4GC7e3ru0fkvG5oHGON6wuh0uhFsg78X97E-YPN1EkHlHcxOaQSPub8VNuRliGfhhmTG9rkMLO8_WIACi-k4adbp-xqcAej1T2LcQR3eq8A/image?parent=1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ&rev=1&drawingRevisionAccessToken=FxZ4Jctx0zsuhQ&h=385&w=625&ac=1)Figure 5: How Flint handles losses.

23. ## Partial book liquidation


When an account’s equity falls below its maintenance margin, anyone can liquidate it.

The program first cancels the account’s resting orders in that market, then closes part of the position against the Composite Book, inside a price band around the mark. Liquidation is partial: each call closes a quarter of the position, lifted to a minimum notional and capped at a maximum (both per-contract listing parameters; any remainder below the minimum is closed in full). It stops as soon as the account is back above maintenance margin, plus a small buffer (default 1%). Lots that would cost more in price impact and fees than the margin they free up are skipped.

Each call must leave the account no worse off against its maintenance margin, and makers must still meet their own margin.

24. ## Backstop liquidation (position takeover)


If an account is deeply unhealthy, a backstop liquidator can take over its positions instead of closing them on the book (Table 8). The backstop liquidator must still meet initial margin afterwards, at forced-action prices. For the most distressed accounts, the insurance fund can pay the backstop liquidator a fixed reward for taking over the whole account. The fund itself never takes on positions.

Rewards are off by default. When on, they require the two accounts to have different owners, a minimal  exposure to be taken over, and a minimum reward. Raising the reward is timelocked for 24 hours; lowering it takes effect immediately.

Table 8: Backstop liquidation routes.

| ROUTE | TRIGGER | TRANSFER |
| --- | --- | --- |
| Partial takeover | E≤0.5 MMM | The same percentage of every position moves to the backstop liquidator. The liquidated account must be no worse off against maintenance margin, and must end with no positions or at least a minimum equity (default $500). |
| Full takeover with insurance-fund reward | Health below 0.1, including negative equity | The whole account moves to the backstop liquidator. The insurance fund may pay a fixed reward, credited before the backstop liquidator’s final margin check so it can offset any bad debt taken over. |

25. ## Auto-deleveraging


If an account has a positive bankruptcy deficit D (defined below) and no backstop liquidator has taken it over, its losing perpetual positions must still be closed, and there is no collateral left to pay whoever takes the other side. Auto-deleveraging (ADL) resolves this by closing the bankrupt position directly against profitable positions on the opposite side of the same market, the “ADL counterparties”. The counterparties give up part of their unrealised gain; in exchange the market stays solvent without drawing on the insurance fund or on anyone outside that market.

The design has three questions to answer: how much loss there is to share and who bears it (allocation), which counterparties bear it and in what order (fairness), and how fast (pacing).

Allocation: each market covers only its own loss. Let D be the account’s bankruptcy deficit at forced-action fair prices, excluding collateral haircuts, positive unrealised PnL haircuts and hypothetical close-fee reserves (a haircut on the bankrupt’s collateral is not the counterparties’ to pay). Unsettled PnL, accrued funding and incurred fees remain included. Let lmbe the unrealised loss of the position in market m at mark, zero for a position in profit, and s the shortfall on the spot side alone. The share of the deficit registered against market m is

![](<Base64-Image-Removed>)(8)

Only losing positions take a share, weighted by loss. The spot shortfall’s part of D, and any part arising from losses already realised, is never registered: it falls to the spot path of Section 8.4\. The split is live: it is recomputed at every declaration, refresh and fill, so a recovery in price or a deposit shrinks the shares, and a registration that has recovered cannot authorise further ADL.

The bankruptcy price. Before lot and tick rounding, each fill moves from mark toward the bankrupt’s entry by the fraction of the loss that is actually unfunded, D/max(D,∑klk+s), and never beyond entry:

![](<Base64-Image-Removed>)(9)

So when the deficit is small relative to the losses, counterparties are closed near the mark and give up little; when it equals or exceeds the losses, every losing position closes at its entry and the counterparties give up exactly the bankrupt’s unrealised loss, no more. Rounding is toward the protocol by at most one tick per fill. A counterparty is never closed at a loss: the program checks that the fill realises strictly positive PnL on the lots closed.

Fairness: who is selected. Counterparties are not chosen by time, size or keeper preference. Each candidate on the opposite side receives a score in \[0,1\] from its own live position:

![](<Base64-Image-Removed>)(10)

where pis the position’s PnL ratio against the freshly computed bankruptcy price, N its notional at mark, E the whole account’s risk-on equity, and pmax, Lmax per-market caps (defaults 20% and 10×). For positive position notional, the leverage component is defined as one when E ≤ 0\. The score is high for a position that is both very profitable and very leveraged: the traders who have gained most from the move that bankrupted the account, and who are running the most risk against the protocol,are the first to be eligible for deleveraging. A modestly profitable, lightly leveraged position scores low and is reached last, if at all.

Figure 6 shows how scores and the threshold interact. A fill is admitted only if the counterparty’s score is at or above a market-wide threshold that starts at one when the deficit is declared and decays toward zero. The decay is not on a fixed clock:

![](<Base64-Image-Removed>)(11)

![](<Base64-Image-Removed>)(12)

with virtual time advancing at that speed. In equation (11), healed is the nonnegative reduction from the initial deficit. When healed is zero, speed is the configured maximum. If the deficit is healing on schedule (through fills, deposits, backstop liquidations or price recovery), the threshold falls slowly and only the top-scoring counterparties are affected. If nothing is healing, it falls at up to ten times that rate and admits progressively more of the opposite side. Under default settings the threshold reaches zero in between 180 seconds (no healing) and 1,800 seconds (healing at the target rate). A price move against the bankrupt widens the registered deficit but does not rewind the threshold, so a falling market cannot stall ADL. A second account going bankrupt in the same market joins the period and scales the threshold back toward one in proportion to the debt it adds.

![](https://docs.google.com/drawings/d/1ISWCwY_MhTvSlQK-b3SNC5gK4YHFehGflAlNCRuOUfZqsuDKhP7yb7f0zMhRrlfqD5T8EGYpr6TuJVzMEBk06ykI3Yowe43A28GJbOLw2Smry-cY7KGUQg/image?parent=1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ&rev=1&drawingRevisionAccessToken=mjv3g18TH2_Q5Q&h=315&w=625&ac=1)Figure 6: ADL selection. Left: each opposite-side position scores between 0 and 1 from its PnL ratio and leverage; positions A to D score 0.92, 0.65, 0.30 and 0.08. Right: the threshold starts at one and falls over time, faster when the deficit is not healing. A position becomes eligible when the threshold reaches its score, so A is reached first and D last, if at all.

Pacing: how much per fill. Each fill closes 25% of the counterparty’s current position (positions of one to three lots close in full), never less than the market’s minimum liquidation notional, and never more than the bankrupt’s remaining lots. The position then cools down for up to 5 seconds, scaled by how much of the cap the fill used. Cooldown is per position, so being deleveraged in one market does not shield an account’s other positions. Several counterparties may be named in one instruction; the program sizes, prices and verifies each fill independently and skips any that fails.

What the program checks on every fill. The counterparty is a different account on the opposite side, outside a flash loan, past its cooldown, and holds a nonzero position. The position is profitable at Pband its score meets the threshold. The rounded fill realises strictly positive PnL. The counterparty remains above maintenance margin afterwards, counting its other positions and accrued funding. The bankrupt’s deficit strictly decreases. Both positions and the market’s open interest shrink together. An event records the period, both accounts, the score, the threshold in force, the lots, the price and the deficit retired, so the ordering can be audited after the fact.

What ADL does not do. It pays no keeper reward and charges no exit penalty. There is no insurance tranche inside ADL: the fund is not drawn on, and the perpetual loss is never spread to depositors or to other markets. A counterparty that closes and reopens near the current price resets its entry and lowers its score; nothing prevents this. Keepers choose among eligible counterparties rather than following an enforced global ordering; the per-fill checks bound what any choice can do. A bankrupt account’s shares in markets other than the one being filled stay as last registered until a keeper refreshes them. A counterparty whose fill fails its checks is skipped, but an error in repricing the bankrupt account or in the shared prices reverts the whole instruction. Per-market parameters appear in Table 9.

Table 9: Per-market ADL parameters.

| PARAMETER | DEFAULT | PERMITTED RANGE |
| --- | --- | --- |
| PnL cap ρmax | 20% | 1%–1,000% |
| Leverage cap Lmax | 10× | 1×–100× |
| Time to full eligibility | 1,800 s | 300–86,400 s |
| Target heal time | 60 s | 30–3,600 s |
| Maximum speed-up | 10× | 1×–10× |

26. ## Socialised loss (lending debt only)


Socialised loss belongs to the lending markets, not to the perpetual waterfall. It writes off borrow debt in one spot asset that is still unpaid after the borrower’s collateral is gone. It cannot be used on an account that still holds a perpetual position, because that account may still be owed a gain by the settlement pool, and forgiving its debt would pay that gain twice. The perpetual side must be fully resolved first, by liquidation, backstop liquidation or ADL. For an account with no open positions, any remaining realised loss is first settled into a borrow of the settlement currency (Section 3.3), and from then on it is handled like any other lending debt.

The write-off has two layers. The insurance fund pays first, up to a set share of its balance in that asset for each write-off (100% by default). Anything left is a haircut on lenders of that asset. Deposits that are not lent out are never haircut, so a lender can lose at most what they chose to lend. The admin can only write off debt on an account that is insolvent at forced-action prices (with no collateral weights applied), holds at most $1 of collateral, and has no perpetual positions. If a pool’s loss is larger than all of its backing, the pool is marked bankrupt: lending, borrowing and redemptions close permanently, while deposits that were not lent out can still be withdrawn. A write-off the pool survives still disables lending and borrowing on that market until the admin re-enables them.

Protocol Independence

9. # Authorisation: Delegates and Passkeys


The account owner’s key may perform any action. Owners may also grant narrower, revocable powers to other keys or to a device passkey (Table 10), so that neither a trading bot nor a phone ever requires the owner key.

Table 10: Delegate scopes.

| SCOPE | PERMITS |
| --- | --- |
| Trade | Place, modify and cancel orders; set the leverage cap; open, release and configure a Maker Book, including enabling and disabling it and writing its levels and bands. |
| Quote | Batched quote updates, fair-price updates, sequence resets. A Quote-only key cannot change bands or enable and disable quoting; a bot that does both needs both scopes. |
| Withdraw | Withdraw funds. |
| Borrow–lend | Lend, redeem, borrow and repay. |

Each delegate carries its own scopes, an optional expiry and a nonce. Revocation empties the scopes but retains the nonce, so a revoked key can never be re-granted or replayed. Flash loans, and acting as a liquidator or backstop liquidator, always require the owner. Delegates also let makers separate keys: a quoting bot can run on a Quote-only key, so a compromised quoting server can change quotes but cannot withdraw funds or change permissions.

Passkey trading. A passkey delegate holds only the Trade scope. Each order is signed with the device’s WebAuthn P-256 key \[4\] and verified onchain through Solana’s secp256r1 precompile \[5\]. The signed challenge binds the deployment domain, the program, the exact accounts and instruction data, a nonce and an expiry slot, so a signature cannot be replayed, redirected to another deployment, or reused for a different order. An intent is valid for at most 150 slots.

10. # Governance, Timelocks and Safety Controls


Changes to parameters that determine whether an existing position is healthy (margin, collateral weights, funding, ADL) wait 24 hours in public before taking effect. Operational settings, and changes that only reduce risk, may apply immediately.

27. ## Timelocked updates


Each pending change is its own onchain proposal. After the delay anyone may apply it; the admin may cancel it at any time. A proposal not applied within seven days of maturing expires. Table 11 classifies the parameters.

Table 11: Timelocked and immediate parameter changes.

| TIMELOCKED (24 H) | IMMEDIATE |
| --- | --- |
| Perpetual margin fractions and size factors (changed together as one proposal) | Funding probe size and liquidity range |
| Unrealised-PnL haircut | Enabling or disabling funding |
| Funding cap, carry, smoothing, maximum hold | Spot liquidation bonus and lending fee |
| ADL parameters | Target utilisation, throttles, deposit and borrow limits |
| Spot deposit weights and borrow margins | Spot flow caps and operation flags |
| Increasing or changing the backstop liquidation reward | Reducing or disabling the backstop liquidation reward |
| Perpetual liquidation fee | Open-interest and position caps; liquidation band, notional bounds and liquidator share |
| Contract taker fee and maker rebate share | Backstop threshold, protocol fee shares, position ceilings, oracle tiers and sources |

28. ## Roles


The admin lists markets, grants makers the right to quote, proposes updates and writes off remaining bad debt in the lending markets. Handing the role to a new key takes two steps: the new key must sign to accept it. The pause admin is a separate key with narrow powers: it can disable any spot operation, on one market or on all markets at once, and it can switch a contract’s funding off or on. It cannot enable anything else; only the admin can re-enable spot operations, one operation at a time.

Progressive decentralisation. At launch, Flint Operations Inc. holds the admin and pause keys through a Squads multisig and onboards makers. The protocol will be progressively decentralised, and the aim is for none of the admin functions to be held by Flint Operations Inc., with maker access becoming permissionless. Even then, the admin cannot move user funds, cannot skip the 24-hour timelock on risk parameters, and cannot change a listed contract’s taker fee.

29. ## Flow limits


Each spot market has a deposit and withdrawal rate limit: a net-flow counter that decays over time, with separate ceilings for inflow and outflow. Repaying a borrow is exempt from the deposit ceiling. Launch deployments additionally operate under overall deposit caps.

11. # Off-Chain Components


A trader or maker needs nothing but a Solana RPC endpoint and a wallet, and both the Terminal Application and the maker client library are built to work that way.

The exchange as a whole needs one more thing: at least one keeper (Figure 7). Keepers crank oracle prices, marks and funding, settle and liquidate; without them marks expire and trading halts safely. The role is permissionless, so this is a requirement that anyone can meet, not a dependency on Flint.Everything else is optional: the Flint Server is a backend that indexes and serves market data, and the Terminal Application can be set never to call it; the Maker Dashboard is a client of that server. This section describes what each component does and, more importantly, what each cannot do.

![](https://docs.google.com/drawings/d/1F4FON59ojse06VY7PqnekDp5dPws7T4C0J7L6lkpoStEr2NeslIPLXHSyEOk2XqMinHIYC6HyXBOgiPMFdv51AXTs1qTQoxhAAcOkyBb_jDphLPNJc8fng/image?parent=1oqRODm9tw2p2FuT08XO7V628peZKu4Espxm_7mnr8iQ&rev=1&drawingRevisionAccessToken=HoSIxUlnbEIkCQ&h=190&w=625&ac=1)Figure 7: The minimum needed to run the exchange. Everything else is optional.

30. ## Keepers


Keepers are the one off-chain role the exchange cannot do without, and the role is permissionless. Flint runs a reference keeper, published as a container image, but every job it performs can be done by anyone. A keeper is a standalone program that needs only RPC access and SOL for fees. A keeper:

- finds markets from chain state,
- syncs and publishes oracle prices,
- cranks each contract’s mark and funding,
- settles PnL,
- prunes expired orders,
- applies matured proposals,
- runs liquidations and backstop liquidations, and
- drives auto-deleveraging.

Several keepers can run against the same deployment at once. A keeper chooses when to call an instruction and which eligible target to name; the program decides whether and how the action applies. Liquidators are paid by the program (Sections 7 and 8); backstop liquidators are paid when the insurance-fund reward is switched on.

31. ## The Flint Server


The Flint Server indexes the program’s accounts and events, serves market data, history and account views through a public API, and relays signed transactions to the network. It values accounts with the program’s own risk crates, pinned at build time, so the health and liquidation prices it shows are the program’s own arithmetic rather than a copy.

The server never holds user keys. Every transaction it relays arrives fully signed by the user and is forwarded unchanged. The only key the server holds is a sponsorship key that can pay network fees for a small set of actions, such as placing an order, so traders do not need SOL for gas. Which actions are sponsored, and how often, is server policy rather than a program rule. Sponsorship adds a fee payer, but the program still requires the account owner’s or a delegate’s signature for every action.

Anything that the server calculates which the program does not, such as performance rankings, is labelled as an estimate.

32. ## Terminal Application


The Terminal Application is Flint’s trading front end: a browser application that reads markets, books, positions and fills, builds transactions, and submits them with the user’s wallet. Market settings, Maker Books and settlement data are read directly from the chain; the trade feed, history, price charts, leaderboards and account labels come from the Flint Server.

Chain-only mode. Neither the Terminal Application nor the maker client library needs the Flint Server. A per-session switch disables every call to Flint infrastructure. In this mode the app reads markets, books and accounts from a Solana RPC endpoint alone, and wallet-signed orders continue to work.

Price charts are rebuilt in the browser from the program’s own trade events, the same records the server uses. The mode is built to work on a public RPC endpoint. The same mode exists in the maker client library, which makers use to stream quotes: it reads books, positions and margin from the chain alone and submits quotes directly. Both clients fall back to chain-only mode automatically if the Flint Server is unreachable, so an outage of Flint’s infrastructure costs convenience, not the ability to trade or quote. The mode’s purpose is independence and uptime: a trader who distrusts the server can trade without it, and one who relies on it is not stopped by its outage.

Keys stay with the user. Three signing methods exist. A connected wallet signs each transaction. A passkey signs through WebAuthn as described in Section 9. A one-click delegate is a trading-only key that the browser creates and stores so that it cannot be exported; its expiry is enforced onchain, and removing it revokes it onchain first. None of the three methods sends a private key anywhere. A key that cannot be exported could still be used by malicious code running in the page, which is why the one-click delegate can only trade, expires, and can never withdraw funds or change permissions.

33. ## Maker Dashboard


The Maker Dashboard runs on top of the Flint Server and has no direct connection to the chain of its own. It is therefore part of the optional layer, and nothing a maker or operator can do within it carries authority the program does not independently check. It serves two audiences. For market makers it is a console: Maker Book setup, delegate management, quoting telemetry, and fill history with markouts. For the public it is a risk dashboard: exchange health, per-market open interest and funding, collateral and lending utilisation, and the accounts closest to maintenance, using the same account data the server uses.

Admin actions do not pass through the dashboard. Market listings and parameter changes are prepared from a versioned specification of the intended configuration, turned into transactions and signed and submitted using a secure custody solution.

12. # Verifiability


1. ## What the chain exposes


Every instruction that changes state records what it did as a typed event, recorded as part of the transaction itself rather than as a plain log line. Events buffered before a failing check are still published, so a reverted liquidation shows the cancels and fills it attempted, though its summary event is recorded only once the final checks pass. Table 12 lists the perpetual-related events.

Table 12: Onchain events for perpetual contracts.

| CATEGORY | EVENTS |
| --- | --- |
| Trading | Trade (one per crossing, with maker, taker, lots and price), fill, order posted, order cancelled, order filled |
| Funding | Funding updated (new rate and its inputs), funding advanced (index movement), funding settled (per position) |
| Settlement | PnL settled, fees collected |
| Forced actions | Liquidated, deficit declared, ADL executed (with score, threshold, lots, price and retired deficit), backstop liquidation, backstop transfers |
| Governance | Update proposed, update cancelled, config updated |

Beyond events, the accounts themselves are readable: every position’s size, entry, funding checkpoint and fee legs; every contract’s funding indices and mark; every oracle entry’s per-source cursor and resolution mode.

Table 13: What an independent observer can verify, and from what.

| MECHANISM | VERIFIABLE CLAIM | EVIDENCE |
| --- | --- | --- |
| Matching | Each fill was at the best available price among the makers named, pro rata within a level, and at the maker’s quoted sequence numbers | Trade events carry the maker, price and the exact quote sequence matched; the Maker Book’s history is onchain |
| Margin | An account’s health at any slot, and that no risk-increasing action passed while below initial margin | Account state plus the pinned risk crates, which are the program’s own code |
| Oracle | Which sources were live, whether they agreed, which was authority, and the band in force | Oracle cache rows, per-source cursors and the provider’s signed inputs |
| Funding | The rate applied in every hour and what each position paid | Funding-updated events carry the premium inputs; indices are onchain; settlement events carry per-position amounts |
| Liquidation | The account was below maintenance, the close stayed within band, and no more than the permitted tranche was taken | Liquidated event plus the forced-action price in the oracle cache at that slot |
| ADL | Each counterparty’s score met the threshold in force, the price lay between mark and entry, and the deficit strictly fell | ADL executed events record score, threshold, lots, price and retired deficit |
| Governance | Every parameter change was proposed at least 24 hours before it took effect | Proposal and config-updated events for contracts; config-updated events and the proposal account’s timestamps for spot markets |
| Deployed code | The program onchain is the published release | Release artifacts carry SHA-256 checksums of the compiled program; the deployment tool compares onchain bytes against them |

2. ## What must still be trusted


Four points remain outside what the chain can prove.

6. Oracle providers. The program checks that sources agree and are fresh; it cannot check that they are right. A coordinated error across a quorum of providers would pass.
7. Keeper liveness. The program needs someone to call it. At least one keeper must be running. If no keeper syncs an oracle, marks expire and trading halts safely; if no keeper liquidates, an unhealthy account stays open longer.
8. The admin key within its powers. The admin can list markets, grant makers the right to quote, propose parameter changes and write off remaining lending debt. It cannot move user funds, cannot skip the 24-hour timelock on risk parameters, and cannot change a listed contract’s taker fee. At launch it is a multisig held by Flint Operations Inc., and the pause key is separate, with the narrow powers of Section 10.2\. Some global settings (fee routing, the backstop threshold, position ceilings) take effect immediately. These powers are intended to shrink over time as the protocol is progressively decentralised (Section 10.2).
9. Program upgrades. A Solana program with an upgrade authority can be replaced, and a replacement could void every row of Table 13 for activity after it. The upgrade authority is held by the same multisig as the admin; to protect against this, release artifacts are verifiable builds with checksums.

The off-chain services never have to be trusted: whatever they show can be verified from chain state. A client that reads chain state will detect a forged fill, because fills are program events; a misreported balance or position, because those are read from accounts; and a misreported health figure, because the server computes it with the program’s own pinned risk code from the same accounts. Displayed history, candles, PnL series and leaderboards are server observations and should be read as such. The server cannot sign for a user, because it holds no user key, and it is not required for trading or quoting, because both clients work without it and fall back to the chain on their own.

13. # Conclusion


Flint is an onchain order book perpetual futures exchange with multi-asset collateral. It places the order book, matching, margin, lending, price validation and loss allocation inside one program, so that each decision affecting a participant’s balance is a rule that can be replayed from public data. Around the program sit services that index, display and relay, built so that a participant can discard them: the Terminal Application and the maker client library work from an RPC endpoint alone and fall back to it when the server is down, keepers are required but anyone may run one, and the server holds no user key.

Several design choices bound the claims above. Parameter defaults are starting values, still to be calibrated against historical and live market data, and risk parameters change only through the timelocked process of Section 10. ADL counterparty ordering is enforced per fill but not globally. Maker onboarding and the admin role sit with Flint Operations Inc. at launch and will be progressively decentralised.

# References

1. Pyth Data Association. Pyth Network Price Feeds Documentation. [https://docs.pyth.network/price-feeds](https://www.google.com/url?q=https://docs.pyth.network/price-feeds&sa=D&source=editors&ust=1795548485774857&usg=AOvVaw07nq7s1WH6MO7-KvhTmZku)
2. Pyth Data Association. Pyth Lazer Documentation. [https://docs.pyth.network/lazer](https://www.google.com/url?q=https://docs.pyth.network/lazer&sa=D&source=editors&ust=1795548485775090&usg=AOvVaw1dYjolJ7S_Uwpzid4mHD7D)
3. Chainlink. Data Feeds Documentation. [https://docs.chain.link/data-feeds](https://www.google.com/url?q=https://docs.chain.link/data-feeds&sa=D&source=editors&ust=1795548485775274&usg=AOvVaw2mcBcsFkVSzYDdCsoz67iN)
4. W3C. Web Authentication: An API for Accessing Public Key Credentials, Level 2. W3C Recommendation, 2021. [https://www.w3.org/TR/webauthn-2/](https://www.google.com/url?q=https://www.w3.org/TR/webauthn-2/&sa=D&source=editors&ust=1795548485775428&usg=AOvVaw2qn9L9jFtQVH_ss4_1CAX8)
5. Solana Foundation. Solana Developer Documentation. [https://solana.com/docs](https://www.google.com/url?q=https://solana.com/docs&sa=D&source=editors&ust=1795548485775551&usg=AOvVaw0JKlEQfTbIn5T4gMsk3yYv)

# AppendixDefault Parameters

Table A1: Default parameters.

| PARAMETER | DEFAULT |
| --- | --- |
| Perpetual positions per account | 8 |
| Spot positions per account | 4 (program default) |
| Maker Books per market | 32 |
| Resting limit orders per trader per market | 8 per side |
| Maximum taker fee | 100 bps |
| Maximum liquidation fee | 500 bps |
| Liquidation close per call | 25%, $1,000–$100,000 notional |
| Backstop liquidation threshold | E≤0.5 MMM |
| Rewarded backstop liquidation threshold | health <0.1 |
| ADL grace window | 30s |
| Funding cap | 0.05% per hour, and at most 0.75 × the narrowest (initial − maintenance) fraction gap |
| Funding probe size | 1,000 units of settlement currency |
| Oracle TWAP window | 150s (10 × 15s buckets) |
| Risk-parameter timelock | 24h |

Flint DEX · Onchain Order Book Perpetual Futures
