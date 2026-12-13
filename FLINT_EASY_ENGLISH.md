# Flint, in Easy English

This is Flint's whole whitepaper (draft v0.8, 30 Oct 2026), rewritten in simple English. Nothing important is left out. The original is next to this file as `flint-whitepaper.md`. Section numbers like (§4) point to it, in case you want to check a detail.

**How to read this:**
- Read **Part 0 (the words)** first. Most of the difficulty is just new words.
- Then read one part a day. Each part has: **In one line**, then a simple explanation, then an example with numbers, then **why Flint does it this way**.
- After each part, close the file and explain it out loud in your own words. If you can explain it, you understand it.

---

## Part 0: The words you need

Learn these first. Every hard sentence in the whitepaper is made of these words.

### A. Basic trading words

| Word | Simple meaning |
|---|---|
| **Asset** | Something you can own and trade: SOL, ETH, USDC. |
| **Spot** | Buying the real thing now. You buy 1 SOL and you hold 1 SOL. |
| **Bid** | A price someone is willing to **buy** at. "I'll buy SOL at $99." |
| **Ask** (or offer) | A price someone is willing to **sell** at. "I'll sell SOL at $101." |
| **Spread** | The gap between the best ask and the best bid. $101 − $99 = $2. Smaller spread = cheaper to trade. |
| **Order** | An instruction to buy or sell. |
| **Limit order** | "Buy 5 SOL, but only at $100 or less." It waits (rests) until someone matches it. |
| **Market order** | "Buy 5 SOL now at whatever the best price is." |
| **Fill** | When an order actually trades. "My order got filled." |
| **Partial fill** | Only part of your order traded. You wanted 10, you got 6. |
| **Order book** | The list of all waiting buy orders (bids) and sell orders (asks), sorted by price. |
| **CLOB** | "Central Limit Order Book". Just a fancy name for an order book where everyone's limit orders sit in one place. |
| **On-chain order book** | An order book stored **inside the blockchain**, and the matching is done by the program, not by a company's server. Flint is this. |
| **Maker** | Someone whose order **waits** in the book (they "make" liquidity). |
| **Taker** | Someone whose order **trades immediately** against waiting orders (they "take" liquidity). |
| **Liquidity** | How much you can trade without moving the price much. A lot of orders near the price = high liquidity. |
| **Market maker** | A professional firm that always keeps both bids and asks in the book, earning the spread. |
| **Depth** | How much size is waiting at each price. |
| **Price impact / slippage** | When a big order eats through several price levels, the average price gets worse. |
| **Tick** | The smallest price step. If the tick is $0.01, prices are 100.00, 100.01, 100.02... |
| **Lot** | The smallest size step. If a lot is 0.01 SOL, you can trade 0.01, 0.02... but not 0.015. |
| **Time priority** | In most order books, at the same price, whoever came **first** gets filled first. |
| **Pro rata** | At the same price, everyone gets filled **in proportion to their size**. Bigger order, bigger share. No "first come, first served". |

**Example order book (SOL):**

| Side | Price | Size |
|---|---|---|
| Ask | $100.20 | 5 SOL |
| Ask | $100.10 | 3 SOL |
| — spread — | | |
| Bid | $99.90 | 4 SOL |
| Bid | $99.80 | 6 SOL |

A market buy of 6 SOL takes 3 SOL at $100.10, then 3 SOL at $100.20. The average price is $100.15. That's price impact.

### B. AMM and prop AMM

| Word | Simple meaning |
|---|---|
| **AMM** (Automated Market Maker) | Instead of an order book, there's a **pool** of two tokens and a **formula** sets the price. Uniswap is the famous one. Anyone can add money to the pool. The price only moves when people trade. |
| **Prop AMM** ("proprietary AMM") | A **professional market maker** puts **its own pricing curve** on-chain, and updates it very often as prices move. Takers trade against that curve. It looks like an AMM to the taker, but the prices come from the professional's model, not a fixed formula. |
| **Why prop AMMs exist** | Normal AMMs give bad prices when the market moves fast, because the formula is slow to react. A prop AMM lets the professional move the whole curve in one cheap update. |

**The key point for Flint:** Flint's spot product is a prop AMM. And in Flint's perps exchange, a **Maker Book with a "density" strategy is basically a prop AMM curve** sitting inside an order book. So when people say "prop AMM" about Flint, this is what they mean.

### C. Perpetual futures (perps) words

| Word | Simple meaning |
|---|---|
| **Future** | A contract to buy or sell something at a set price on a **future date** (the "expiry"). |
| **Perpetual future (perp)** | A future with **no expiry date**. You can hold it forever. You never receive real SOL; you just win or lose money as the price moves. |
| **Long** | You win when the price goes **up**. |
| **Short** | You win when the price goes **down**. |
| **Notional** | The full value of your position. 10 SOL at $100 = $1,000 notional. |
| **Collateral** | The money you put in to back your position. Like a security deposit. |
| **Leverage** | Notional ÷ collateral. $1,000 position with $200 collateral = **5× leverage**. |
| **Margin** | The amount of collateral the exchange requires you to keep. |
| **Initial margin (IM)** | The money you need to **open** a position. Example: 10% of notional. |
| **Maintenance margin (MM)** | The money you need to **keep** the position open. Lower than IM. Example: 5% of notional. |
| **PnL** | "Profit and Loss". How much you've won or lost. |
| **Unrealised PnL** | Profit or loss **on paper**, while the position is still open. It can still change. |
| **Realised PnL** | Profit or loss that is **locked in**, because you closed (part of) the position. |
| **Entry price** | The price at which you opened your position. |
| **Equity** | Your collateral plus your PnL. What your account is really worth now. |
| **Index price** | The "real" price of the asset from outside markets, given by an **oracle**. |
| **Mark price** | The price the exchange uses to value your position and check your margin. In Flint it's the index price at launch. |
| **Funding** | Small regular payments between longs and shorts. They push the perp's trading price back toward the index price. |
| **Liquidation** | When your equity falls below maintenance margin, someone closes (part of) your position to stop bigger losses. |
| **Liquidation price** | The price at which you get liquidated. |
| **Bankrupt / bankruptcy** | Your equity went **below zero**. You lost more than you put in. |
| **Bad debt / deficit** | The money that is missing because someone went bankrupt. Somebody must cover it. |
| **Insurance fund** | A pot of money the exchange keeps to cover bad situations. |
| **ADL (auto-deleveraging)** | If a bankrupt position can't be closed normally, the exchange closes it **against a profitable trader on the other side**, who gives up some profit. |
| **Socialised loss** | A loss shared by a group (in Flint, only the lenders of one asset). |
| **Open interest (OI)** | The total size of all open positions in one market. |
| **Cross margin** | **All** your money backs **all** your positions together. A gain on one helps the others. A loss on one hurts all. |
| **Isolated margin** | Each position has its own separate collateral. |

**Example: a perp position.** You put $200 in and go long 10 SOL at $100. Notional is $1,000, leverage is 5×.
- SOL goes to $110: unrealised PnL = 10 × $10 = **+$100**. Equity = $300.
- SOL goes to $90: unrealised PnL = **−$100**. Equity = $100.
- SOL goes to $80: equity = $0. You are bankrupt.
- With 5% maintenance margin, you get liquidated earlier, at about **$84.21**.

### D. Lending words

| Word | Simple meaning |
|---|---|
| **Deposit** | Put money in your account. |
| **Lend** | Let others borrow your deposit. You earn interest. |
| **Borrow** | Take money from the lending pool. You pay interest. You need collateral. |
| **Utilisation** | How much of the pool is borrowed. $80 borrowed out of $100 = 80%. Higher utilisation = higher interest rate. |
| **Shares** | Instead of tracking every person's exact amount, the pool gives out "shares". As interest grows, each share is worth more. (Like mutual-fund units.) |
| **Collateral weight** | How much of your collateral's value counts. A weight of 90% means $100 of SOL counts as $90. This protects the exchange if SOL drops. |
| **Haircut** | Counting something at less than its full value. Same idea as weight. |

### E. Solana words

| Word | Simple meaning |
|---|---|
| **Program** | A smart contract on Solana. Flint is one big program. |
| **Account** | A box of data stored on-chain. Programs keep all their state in accounts. |
| **Transaction** | A message sent to the chain. It names every account it will read or write. |
| **Instruction** | One action inside a transaction, like "place order" or "liquidate". |
| **Read lock / write lock** | Many transactions can **read** an account at the same time. If one transaction **writes** an account, others that touch it must **wait**. |
| **Parallel execution** | Solana runs transactions at the same time if they don't write the same accounts. |
| **Contention** | Many transactions want the **same** account, so they wait in line. Slow. |
| **Slot** | Solana's clock tick, about 0.4 seconds. |
| **Keeper / crank** | A bot that calls "housekeeping" instructions: update prices, update funding, liquidate. Anyone can run one. |
| **Oracle** | A service that brings outside prices on-chain. Flint uses Pyth, Pyth Lazer and Chainlink. |
| **Event** | A record the program writes into the transaction, saying what happened. Others can read it later. |
| **Compute units (CU)** | Solana's limit on how much work one transaction can do. |

### F. Safety and control words

| Word | Simple meaning |
|---|---|
| **Admin** | The key that can list markets and propose changes. |
| **Multisig** | A wallet that needs several people to sign. Flint uses Squads. |
| **Timelock** | A forced wait before a change takes effect, so users can see it coming. Flint: 24 hours. |
| **Delegate** | A second key with **limited** power, given by the owner. |
| **Passkey** | A login key stored on your phone or laptop (Face ID, fingerprint). |

---

## Part 1: What Flint is (Introduction)

**In one line:** Flint is a perps exchange where **everything important runs inside one Solana program**, so nobody, not even Flint the company, can cheat.

Many "on-chain" exchanges actually do the matching and the risk checks on a company server, and only write the result on-chain. Then the chain is just a notebook of the company's decisions. You must trust the company.

Flint is different. The order book, the matching, the margin checks, the lending, the price checks, and the loss handling all happen **inside the program**. Every rule that moves your money can be checked by anyone from public data.

**Four big ideas in Flint:**
1. **One account, many kinds of collateral.** You can back your trades with SOL, USDC and other listed assets. You can also borrow.
2. **An order book built for market makers.** Professional makers stream prices into "Maker Books". Anyone can also post limit orders. The program merges them all.
3. **Careful price handling.** Several price sources must agree. If they don't, risky actions stop.
4. **The website and servers are optional.** You can trade with just a wallet and a Solana connection. Only "keeper" bots are needed, and anyone can run one.

---

## Part 2: The pieces of the system (§1)

**In one line:** The program holds a few kinds of accounts, and three kinds of people act on them.

### The main accounts

| Account | What's inside, simply |
|---|---|
| **Product Catalog** | The list of everything you can trade, with its risk settings. |
| **Spot Market** | One asset's vault (where the tokens sit), its lending pool, and its risk settings. |
| **Linear Perpetual** | One perp market (like SOL-PERP): its tick and lot size, funding settings, fees, limits, and liquidation settings. |
| **Trader Account** | **Everything about one trader**: balances, borrows, positions, and health numbers. |
| **Maker Books** | Up to **32** per market, **one per market maker**, where they post their prices. |
| **Limit Order Book** | Normal limit orders from anyone, for one market. |
| **Oracle Cache** | The latest checked prices for every asset. |
| **Insurance Fund** | Money to reward helpers in bad situations and to cover unpaid loans. **It never holds trading positions.** |

"Linear perpetual" just means a normal perp whose profit grows in a straight line with the price, settled in a stablecoin. Flint says it can add dated futures and options later.

### The three kinds of people

- **Traders and makers**: deposit, borrow, quote prices, trade.
- **Keepers**: bots that do the housekeeping. Anyone can run one. The program checks everything they send.
- **Admin**: Flint's multisig. Lists markets, approves market makers, proposes rule changes (which must wait 24 hours). A separate **pause key** can only switch some things **off**.

**The key rule:** only the program holds money and decides outcomes. Servers and bots can choose **when** to call something, but the program decides **if** and **how** it happens.

---

## Part 3: Running trades at the same time (§1.2)

**In one line:** Flint arranges its accounts so trades in different markets don't block each other.

**The Solana rule:** many transactions can **read** an account together, but if one **writes** it, the others must wait. So if every trade wrote one shared account, all trades would wait in one long line.

**What Flint does:**
- **Each market has its own accounts** (its own totals, its own Maker Books, its own limit order book). A SOL-PERP trade writes SOL-PERP accounts. An ETH-PERP trade writes ETH-PERP accounts. They don't block each other.
- **Shared data is only read during trading.** Prices, lending rates, and funding data live in three shared "caches". Trades only **read** them. Only keepers **write** them.
- **The price cache trick.** Keepers write new prices into a **working copy** first. Then one quick instruction copies the whole working copy over the real one in a single fast memory copy (memcpy). The real copy is locked for only a tiny moment, and nobody ever sees half-updated prices.

**The problem Flint admits is still open (the "research" part):** every fill writes the **maker's trader account**. A big market maker quotes **every** market. So a SOL trade and an ETH trade that both hit the same maker must wait for each other. The maker's account becomes a traffic jam. Flint says improving this is "ongoing research". (Your guide's §13 has ideas for it.)

**Simple picture:** imagine many shops (markets) on one street. Each shop has its own cash box, so customers in different shops don't wait for each other. But one big supplier (the maker) delivers to **every** shop using **one** delivery van. Every shop waits for that van.

---

## Part 4: How your account health is calculated (§2)

**In one line:** Flint adds up everything you own and owe into one dollar number (equity) and compares it with what you need (margin).

### Step by step, simply

1. **For each position, find your "safe" PnL:**
   - Losses count **100%**.
   - Gains count only **90%** (on most markets). Paper profit isn't real money yet.
   - Subtract a small amount set aside for fees you'd pay if you got closed out.
   - Subtract losses your waiting orders would have if they filled.
2. **Add that PnL to your stablecoin balance.**
3. **Equity** = value of everything you own (counted carefully, at a slightly **lower** price) − value of everything you owe (counted at a slightly **higher** price).
4. **Required margin** = for each position, notional × margin % (the % gets **bigger** for bigger positions), plus extra for any borrowing.

### What you can do depends on health

| Your situation | What you can do |
|---|---|
| Equity is above **initial margin** | Anything: open positions, borrow, withdraw (see below). |
| Equity is between **maintenance** and **initial** margin | You're safe, but you can only **reduce** risk. |
| Equity is below **maintenance** margin (or zero) | You **can be liquidated**. |

**Withdrawing is stricter:** when you withdraw, gains count at **0%**, and you must keep **initial margin + 5% extra**.

**Example:** you deposit $1,000 USDC and go long 10 SOL at $100. SOL rises to $110. (Say IM = 10%, MM = 5%.)
- Paper gain = $100, but it counts as **$90**. Equity for trading = **$1,090**.
- Notional = $1,100. IM = $110. MM = $55. You're healthy.
- For a withdrawal, the gain counts **$0**, so equity = $1,000. You must keep $110 × 1.05 = $115.50. So you can withdraw at most **$884.50**.

**Why gains count less:** so nobody can push a price up, or open a long in one account and a short in another, and **take out the paper profit** before the losing side has actually paid. This is exactly how **Mango Markets was drained in 2022** (over $100M).

**Small extra rules (just know they exist):**
- **Rounding always helps the exchange**, never the trader. Things you own round down; things you owe round up.
- **Your waiting orders also use margin.**
- If your stablecoin balance goes **negative**, it counts as a **loan**.
- You can set your own **leverage limit**.
- **Flash loans** (borrow and repay in one transaction) skip the normal checks in the middle, but must pass the strict withdrawal check at the end.

---

## Part 5: Collateral, lending and settlement (§3)

**In one line:** many assets can be collateral, profits and losses settle in a stablecoin, and if you owe money you don't have, Flint borrows it for you.

### Collateral pricing: the "price band"
Flint doesn't use one exact price. It uses a **small range** around the oracle price:
- Things you **own** are valued at the **low** end.
- Things you **owe** are valued at the **high** end.

**Example:** the oracle says SOL = $100 and the band is ±0.5%. Your SOL collateral counts at **$99.50**. If you owe SOL, the debt counts at **$100.50**.

If price sources start to disagree, the band gets **wider**, so the same collateral lets you borrow **less**. It's automatic safety.

**Forced actions** (liquidations etc.) don't use the band. They use one single "fair price" (Part 7).

### Unrealised vs realised PnL
- Unrealised (paper) PnL is valued at the mark price. Losses count fully. Gains count about 90% (0% for withdrawals).
- Realised PnL, funding and fees count **fully**. They sit on the position until someone **settles** them.

### Settlement: moving money between winners and losers
Each perp market settles in one stablecoin (for example USDC). It keeps **three pots**: one for realised PnL, one for funding, one for fees. **Anyone can call "settle"** for any position.
- If the trader is **owed** money, it's paid from the right pot.
- If the trader **owes** money, it's taken from: (1) what they're being paid in the same settle, then (2) their idle cash, then (3) their lent money, then (4) **the rest is borrowed for them automatically** from the lending pool.

### Lending pools
- Each spot asset has a **lending pool**. People who lend get **deposit shares**; borrowers get **borrow shares**.
- The interest rate rises as **utilisation** rises. At 100% use, the rate is around **72%–179% per year**. New markets start at 179%.
- The protocol takes at most **10%** of the interest (from the lenders' side).
- **Safety limits:** borrowed assets need at least **50%** initial margin; collateral counts at most **99%** of its value.

---

## Part 6: The order book (§4), the most important part

**In one line:** market makers post prices in their own Maker Books, anyone can post limit orders, and the program merges everything into one book called the **Composite Book**, filling **best price first, then pro rata**.

### Two kinds of liquidity
1. **Maker Books:** each approved market maker has **its own book** in each market. Only that maker can write to it.
2. **Limit Order Book:** anyone can rest normal limit orders here.

When a taker trades, the program **merges** all Maker Books and the Limit Order Book into one sorted list, the **Composite Book**.

**No time priority.** At the same price, makers are filled **pro rata** (by size), not by who was first. So makers compete on **better prices and bigger size**, not on speed.

**Why this suits Solana:** on Solana you can't control who lands first. Time priority would turn into a race of fees and fast connections. Pro rata removes that race.

### How a maker posts prices (3 ways)
Each Maker Book holds **one strategy**, up to 1 KiB of data:

| Strategy | Simple meaning |
|---|---|
| **Order list** | A simple list of prices and sizes. Up to **21 levels** per side. Each level has its own expiry time. |
| **Density** | The maker sets a **fair price** for each side, and **bands** that say "put X size per tick, from distance A to distance B away from the fair price". Up to **30 bands** per side. |
| **Relative density** | Same as density, but distances are a **percentage** of the price, so the curve scales with the price. |

**Why density is clever:** to move its whole curve, the maker only changes **two numbers** (the fair bid and fair ask). That's a tiny **32-byte update** it can send **every slot**. Very cheap. This is the prop AMM idea.

**Density example:** fair ask = $100.00, tick = $0.01. Band: "from 1 to 5 ticks away, 2 SOL per tick". So the maker offers 2 SOL at $100.01, $100.02, $100.03, $100.04 and $100.05. If SOL's price moves, the maker just changes the fair price and the whole curve moves with it.

### Protecting makers from old prices
Solana doesn't promise that transactions arrive **in the order you sent them**. A maker's old price update could arrive **after** a newer one and overwrite it. Then someone could trade against the old, wrong price.

So:
- Every price update carries a **sequence number** that must be **higher** than the last one. A late, older update is **rejected**.
- Order-list levels have an **expiry slot**. Density bands **expire** a few slots after the fair price was last updated. If a maker goes silent, its quotes stop.
- Every fill records which sequence numbers it matched, so it can be checked later.

### Limit Order Book rules
- Anyone can rest up to **8 orders per side** per market, one per price.
- Expired orders stop using margin right away, and get cleaned up later. Each taker order cleans up to 16 it passes, and anyone can clean them.
- If your account falls below initial margin, **anyone** can cancel your orders that would add risk.

### How a trade is matched, step by step
1. The taker's transaction must include **every live Maker Book**, sorted by account id. If one is missing, the order is **refused**. (This stops a taker from skipping a maker on purpose.)
2. The program merges all books into the Composite Book, best price first.
3. Before using a maker's price level, it checks the maker **can afford** it. If not, that maker is skipped.
4. It fills price level by price level. If a level is only partly needed, it's split **pro rata**.
5. At the end, the taker and **every maker that traded** must pass their margin check. If **anyone** fails, the **whole trade is cancelled**.

### The example from the whitepaper (learn this one)
A taker wants to **buy 120 SOL**, paying at most $180.05.

| Price | Who is selling | Total |
|---|---|---|
| $180.02 | Maker A 40, Maker B 20, limit orders 10 | 70 SOL |
| $180.03 | Maker A 50, Maker C 50 | 100 SOL |
| $180.05 | ... | ... |

- At $180.02 the taker needs more than 70, so it takes **all 70**. Still needs **50**.
- At $180.03 there are 100, but only 50 are needed. Pro rata: A has 50 of 100 (half), C has 50 of 100 (half). So **A sells 25, C sells 25**.
- Done. Average price ≈ **$180.024**. The $180.05 level is never touched.
- Last check: everyone must still pass margin, or the whole trade is cancelled.

### Market limits
- Each market has a **tick** and a **lot**. A market is only allowed if the oracle is precise enough to price one lot within half a tick.
- Each market has a maximum **open interest**, and maybe a per-trader limit.
- Each account can hold up to **8 perp positions**.

---

## Part 7: Prices from oracles (§5)

**In one line:** Flint gets prices from several sources, checks they agree, and gives a price **range**. If sources disagree, risky actions stop, but liquidations keep working.

### Sources
Each asset can have up to **4 price sources**, from Pyth, Pyth Lazer or Chainlink. Every price must be positive, not from the future, and newer than the last one. Old or replayed prices are ignored. Pyth and Pyth Lazer can't **both** count as separate votes, because they come from the same network (fake redundancy).

### Do the sources agree?
Every update, the program:
1. throws away prices that are too old or too uncertain,
2. checks the sources published at about the same time,
3. finds the biggest group of sources that agree with each other,
4. uses that group's main source as the price.

The result is one of five **modes**:

| Mode | Meaning | Can you take new risk? |
|---|---|---|
| **Quorum** | Most sources agree | Yes, normal |
| **Subquorum** | No majority, but 2+ backup sources agree | Yes, but the band slowly widens |
| **Solo** | Only one backup source is alive | Yes, but the band slowly widens |
| **Dispute** | Sources disagree | **No** |
| **Unavailable** | No source works | **No** |

### The band
The band's width is the **largest** of several "uncertainty" measures: the source's own confidence, how far the sources are from each other, how far the price is from its recent average (a 150-second TWAP, and an EMA), and a minimum floor. It has a maximum.

Then: **price for things you own = p × (1 − b)**, and **price for things you owe = p × (1 + b)**. In the code these are **different types**, so a programmer can't accidentally use one in place of the other.

### The "forced-action fair price"
Liquidations use the **last price that was accepted**, not the band. It stays valid for a while even if the oracles stop (from 2 hours for stablecoins up to 24 hours for small coins). **So new risk stops when prices are doubtful, but the exchange can still close dangerous accounts.**

### Tiers
Each asset is in one of four tiers: **longtail** (small coins), **liquid alt**, **major** (like SOL, ETH), **stable**. Riskier tiers get wider limits. A very big jump in price (for majors, 20%) resets the averages. You don't need to remember the table numbers.

### Publishing prices
Keepers write checked prices into the **working copy**, then copy it over in one step (Part 3). Trades only read the published copy, so they never wait for an oracle update and never see half-updated prices.

### Market hours
Some assets, like US stocks, have trading hours. Prices from a **closed** session are refused.

---

## Part 8: Mark price and funding (§6)

**In one line:** the mark price is the index price; funding payments push the order book's price back toward the index.

### Mark price
- **Nobody types in the mark price.** A keeper calls an instruction, and the program calculates it from the oracle.
- At launch, **mark = index**, rounded to the tick grid. Later, Flint may also use its own order book's price.
- The mark is valid only for a **short time**. If no keeper updates it, the mark expires and **trading in that market stops** (safely).

### Funding: why it exists
A perp has no expiry, so nothing forces its price to match the real price. Funding fixes this:
- If the order book trades **above** the index, **longs pay shorts**. Being long becomes expensive, so people sell, and the price comes down.
- If it trades **below** the index, **shorts pay longs**.

**Example:** you're long $1,000 of SOL-PERP, and the funding rate is +0.01% per hour. You pay $0.10 per hour to the shorts.

### How Flint measures "above or below"
The program pretends to buy and sell a fixed size (**1,000 units of the stablecoin**) in the Maker Books, using only prices within 5% of the mark. This gives an "impact bid" and "impact ask".
- If even the impact **bid** is above the index, the book is too high, so longs pay.
- If even the impact **ask** is below the index, the book is too low, so shorts pay.
- If the index is **between** them, funding is **zero**.

### Safety caps
- Funding is capped at **0.05% per hour** at launch, and never more than **0.75 × (initial margin % − maintenance margin %)** per hour. This means **funding alone can't push a healthy position into liquidation within one hour.**
- The rate changes **smoothly** within each hour (it moves halfway to the new value every 30 minutes).
- Funding builds up **every second** into running totals. Your payment = your size × how much the total changed since you last settled.
- One update charges at most **300 seconds** of funding. If keepers stop for an hour, nobody is charged a big surprise bill later.

---

## Part 9: Fees (§7)

**In one line:** takers pay a fee; makers pay a fee or get a rebate; liquidated accounts pay an extra fee.

- **Taker fee:** paid on every fill. Maximum 1% (100 bps).
- **Maker fee or rebate:** makers may pay, or may **get paid** a small rebate out of the taker fee.
- **Liquidation fee:** charged to the liquidated account. Maximum 5% (500 bps), never more than what's left in the account. Part goes to the liquidator.
- Leftover fees are split between the protocol, the insurance fund and others.

("bps" = basis points. 1 bps = 0.01%. 100 bps = 1%.)

---

## Part 10: When things go wrong: liquidation and losses (§8)

**In one line:** bad perp accounts go through **3 stages** (partial close → takeover → ADL). Unpaid loans are handled separately (insurance fund, then lenders).

### How Flint is different
Most exchanges: liquidate → insurance fund pays → ADL. Flint changes two things:
1. The **insurance fund never takes over positions** and doesn't directly pay perp losses. It only **pays a helper** (a "backstop liquidator") to take over a bad account.
2. A perp loss that nobody takes over is **never spread across the whole exchange**. It's handled only inside the **same market**, against profitable traders on the other side.

### Stage 1: partial liquidation
- When equity falls **below maintenance margin**, **anyone** can call liquidate.
- First, the account's waiting orders in that market are cancelled.
- Then **25%** of the position is closed against the order book (at least $1,000, at most $100,000 per call).
- It **stops** as soon as the account is back above maintenance margin + 1%.
- Each call must leave the account **no worse off**.

**Why partial?** Closing everything at once would push the price hard and cause more losses. Small steps are gentler.

### Stage 2: backstop takeover
If the account is **very** unhealthy, a "backstop liquidator" (a strong trader with lots of money) can **take over** the positions instead of closing them on the book.
- **Partial takeover:** when equity ≤ half of maintenance margin. The same % of **every** position moves to the backstop. The account must end with no positions, or at least $500 equity.
- **Full takeover:** when health is very low (below 0.1, including negative). The **whole** account moves over. The **insurance fund can pay a reward** to the backstop for doing this. (Rewards are off by default.)
- The backstop must still meet **initial margin** after taking over.

### Stage 3: ADL (auto-deleveraging)
If the account is **bankrupt** (it owes more than it has) and nobody took it over:
- Its losing positions are closed directly against **profitable traders on the other side of the same market**. Those traders give up some of their profit.
- **Who goes first?** Each trader on the other side gets a **score from 0 to 1**. High profit + high leverage = high score = picked first. (They gained most from the move and carry the most risk.)
- **When?** A "threshold" starts at 1 and falls toward 0 over time. You become eligible when the threshold drops to your score. It falls **faster** if the loss isn't being fixed: in about 3 minutes if nothing is healing, up to 30 minutes if it's healing well.
- **At what price?** Between the mark price and the bankrupt trader's entry price, depending on how big the hole is. A profitable trader is **never closed at a loss**.
- Each step closes **25%** of the chosen trader's position, then that position rests for up to 5 seconds.
- Every ADL step is recorded with its score, threshold, price and amount, so anyone can check it was fair.

**Simple example:** a bankrupt trader was long SOL at $100 (entry). Now SOL is $80 (mark), so they lost $20 per SOL. Suppose the missing money (the hole) is $5 per SOL. The ADL price moves from $80 toward $100 by 5/20 = 25%, so it's **$85**. A short trader who entered at $95 is closed at $85. They still make $10 per SOL, but give up $5 they would have made at $80.

### Separate path: unpaid loans (socialised loss)
This is **only for lending debt**, never for open perp positions.
- If someone has borrowed and all their collateral is gone, the debt is unpaid.
- First the **insurance fund** pays. Then the **lenders of that asset** share the remaining loss (a "haircut").
- **Money that was deposited but not lent is never touched.** A lender can only lose what they chose to lend.
- The admin can only do this for an account with no perp positions, almost no collateral (≤ $1), and real insolvency.
- If a pool loses more than everything it has, it's marked **bankrupt** and closed for lending, but unlent deposits can still be withdrawn.

---

## Part 11: Keys and permissions (§9)

**In one line:** the owner can give **limited** keys to bots or phones, so the main key stays safe.

| Delegate type | What it can do |
|---|---|
| **Trade** | Place and cancel orders, set leverage, manage a Maker Book. |
| **Quote** | Only update quotes and fair prices. |
| **Withdraw** | Withdraw money. |
| **Borrow-lend** | Lend, borrow, repay. |

- Each delegate key can have an **expiry** and a **counter (nonce)**. When revoked, the counter is kept, so an old key can **never** be reused.
- **Example:** a market maker's quoting bot uses a **Quote-only** key. If hackers break into that server, they can change quotes but **cannot withdraw money**.
- Flash loans and liquidating always need the **owner** key.
- **Passkeys:** you can trade with your phone's Face ID or fingerprint. The signature is checked on-chain using a special Solana feature (the secp256r1 precompile). Each signed order is tied to the exact order details and is valid for only about 1 minute (150 slots).

---

## Part 12: Rules for changing rules (§10)

**In one line:** risky changes wait 24 hours in public; safety changes can happen right away.

- Changes that could make an existing position unhealthy (margin %, collateral weights, funding, ADL settings) wait **24 hours**. Anyone can see them coming.
- Changes that only **reduce** risk can happen **immediately**.
- After 24 hours, **anyone** can apply the change. The admin can cancel it anytime. It expires if not applied within 7 days.
- **Admin role:** lists markets, approves makers, proposes changes, writes off unpaid loans. Handing it over needs two steps.
- **Pause key:** can only switch spot operations **off**, or switch funding on/off. It can't switch other things back on.
- At launch, Flint controls these keys through a **Squads multisig**. The plan is to give up this control over time.
- Even then, the admin **can't** move users' money, **can't** skip the 24-hour wait, and **can't** change a market's taker fee.
- **Flow limits:** each spot market limits how fast money can go in and out, to slow down attacks.

---

## Part 13: The parts outside the chain (§11)

**In one line:** you only need a wallet and a Solana connection to trade; keepers are the one thing the exchange needs, and anyone can run them.

### Keepers (needed)
Keepers are bots that:
- find markets,
- update oracle prices and publish them,
- update the mark price and funding,
- settle PnL,
- clean up expired orders,
- apply approved rule changes,
- run liquidations, takeovers and ADL.

Anyone can run a keeper. Many can run at once. Flint publishes one as a container. Without keepers, prices expire and **trading stops safely**.

### The Flint Server (optional)
- Reads all accounts and events, serves market data and history through an API, and forwards your signed transactions.
- It **never holds your keys**. It only forwards transactions you already signed.
- It has one key to **pay gas fees for you** (fee sponsorship), so you don't need SOL to trade.
- It calculates health using **the same Rust code as the program** ("pinned risk crates"), so its numbers match the program exactly.

### Terminal App (the website, optional)
- Reads markets, books and positions, and lets you trade with your wallet.
- **Chain-only mode:** a switch that turns off all Flint servers. The app then works with just a public Solana connection. If Flint's server goes down, the app switches to this mode automatically.
- Three ways to sign: your **wallet**, a **passkey**, or a **one-click trading key** that lives in the browser, can't be exported, can only trade, and expires.

### Maker Dashboard (optional)
A website for market makers (setup, keys, fill history) and a public risk page (exchange health, open interest, funding). It has no power of its own.

---

## Part 14: Checking that everything is honest (§12)

**In one line:** everything is recorded on-chain so anyone can check it; only four things still need trust.

- Every action writes a **typed event** into the transaction itself (not just a log line), like "Trade", "Funding updated", "Liquidated", "ADL executed".
- You can check: every fill was at the best price and pro rata; no risky action passed while an account was unhealthy; which price sources were used; what funding was charged; that liquidations and ADL followed the rules; that rule changes waited 24 hours; that the deployed program matches the published code (via checksums).

**Four things you still have to trust:**
1. **Oracles:** the program checks that sources agree, not that they're correct.
2. **Keepers:** someone must run them.
3. **The admin:** within its limited powers.
4. **Program upgrades:** the program can be replaced by the same multisig. That's why they publish verifiable builds.

---

## Part 15: The whole thing on one page

1. **One Solana program** holds all the money and makes all decisions.
2. **Market makers** post prices in their own **Maker Books** (often as a **prop-AMM-style curve**). Anyone can post **limit orders**.
3. A taker trades against the **Composite Book**: best price first, then **pro rata**. Then everyone must pass margin, or the trade is cancelled.
4. **One cross-margin account** per trader: many collateral types, borrowing built in. Gains count 90% (0% to withdraw). Rounding helps the exchange.
5. **Prices** from several oracles must agree. A **band** values what you own lower and what you owe higher. If oracles disagree, risk stops but liquidations continue.
6. **Funding** pushes the book's price toward the index. It's capped so it can't liquidate you within an hour.
7. **Losses:** partial liquidation → backstop takeover → ADL inside the same market. Unpaid loans: insurance fund, then lenders of that asset.
8. **Keepers** are needed, but anyone can run one. The **server and website are optional**.
9. **Open research problem:** every fill writes the maker's one account, so a maker quoting many markets slows trades across those markets.

If you can explain these 9 points in your own words, you understand Flint well enough for the first interview.
