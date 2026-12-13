# Jayesh Shukla, for Flint's Full-Stack role

Hi Flint team,

I read your perps whitepaper from start to end. To really understand how your order book works, I built a small version of it in Rust.

**All the code and tests are here: [github.com/haildlord/flint-lite](https://github.com/haildlord/flint-lite).** The README explains how it works, and `cargo test` runs everything.

[GitHub](https://github.com/haildlord) · [X](https://x.com/hail_d_lord) · [LinkedIn](https://www.linkedin.com/in/jayeshshukla16081997/) · [Telegram](https://t.me/hail_d_lord) · [Code4rena](https://code4rena.com/@hail_the_lord) · [Sherlock](https://audits.sherlock.xyz/watson/hail_the_lord)

---

## About me

I'm a backend engineer (5+ years: Node.js, TypeScript, Postgres, Redis, WebSockets) who moved into smart contracts and security 2+ years ago, on both Solana and EVM. I've found **15 High and 14 Medium bugs across 24+ public audits**, so while I build something, I'm always asking how it could break.

---

## Proof of work

| Project | What I built | Links |
| --- | --- | --- |
| **flint-lite** (new) | A Rust model of Flint's Composite Book: it merges all the books, fills the best price first, then splits a shared price by size. Density quotes, and makers who can't pay are skipped. Your whitepaper's 120 SOL example runs as a test. 17 tests. | [Code](https://github.com/haildlord/flint-lite) |
| **LordsPot Exchange** | An order-matching engine in TypeScript/Bun: price-time priority, partial fills, limit and market orders, whole-number tick maths. 36 tests and 1,130 checks run on the book after every operation. Live market data over WebSockets. | [Live](https://lordspot-cex.address-book.workers.dev/) · [Code](https://github.com/haildlord/lordspot_centralised_exchange) |
| **Panoptic V2** (deep study) | I studied how Panoptic's perpetual options on Uniswap work: ERC-4626 collateral vaults, interest and liquidation maths, and its internal median oracle. | [Write-up](https://github.com/haildlord/haildlord/blob/main/README.md#panoptic) |
| **Security research** | Phi: ranked 15th, 4 High and 2 Medium. Telcoin Network: a High-severity state-change bug. Also Virtuals, RAAC, TraitForge. Two denial-of-service issues reported privately to Switchboard about its oracle system. | [Phi report](https://code4rena.com/reports/2024-08-phi) · [Telcoin](https://cantina.xyz/competitions/26d5255b-6f68-46cf-be55-81dd565d9d16) · [PoCs](https://github.com/haildlord/Smart_Contract_Researcher_POC) |
| **Solana → Base payment relayer, built for Megapot** | Lets Solana users buy into Megapot's jackpot on Base. Helius webhooks feed BullMQ queues and workers. Every payment is processed exactly once: 3 layers of duplicate checks, an 8-step order state machine, and a database row saved before every transaction is sent. A Solana program where payouts need both the user's and the backend's signature, with a cap per claim. A Base vault contract. (Devnet and Base Sepolia.) | [Live](https://solana-lordspot.vercel.app/) · [Code](https://github.com/haildlord/solana_lordspot) · [Solana program](https://explorer.solana.com/address/5M2BS7XuZgFtKWBBGdyNy4g3UkgdMvd7gvaFVvabcGWo?cluster=devnet) · [Base vault](https://sepolia.basescan.org/address/0xE11b2B80fD954eA7e6a9B6e4E9A5Af406a2De4f5) |
| **LordsPot Jackpot** (Solana, Anchor) | Megapot's jackpot rebuilt on Solana: a fair random draw with Switchboard VRF, prize claims, a liquidity vault with two-step withdrawals, and support for SPL Token and Token-2022. (Devnet.) | [Program](https://explorer.solana.com/address/2cm7EMzH5ne9N8A8fDn6e2ZHtpBxwaFrYNGkpQcn8DAi?cluster=devnet) · [Code](https://github.com/haildlord/lordspot) · [Demo](https://www.youtube.com/watch?v=GPXtTj3zpIk) |
| **lordspot-sdk** | A TypeScript SDK for the relayer. It checks every payout before the user signs it. 48 tests and CI. | [npm](https://www.npmjs.com/package/lordspot-sdk) · [Code](https://github.com/haildlord/lordspot-sdk) |

---

## flint-lite in 30 seconds

- It takes quotes from several market makers plus normal limit orders, and fills a buy order the way your whitepaper describes: **best price first**, and when several makers offer the same price, **each one gets a share based on their size**.
- Your **120 SOL example (§4.4)** runs as a test and gives the same answer: A 40, B 20 and limit orders 10, then A 25 and C 25.
- **Density quotes**: a maker sends one fair price plus a few bands, and that becomes its whole curve. Moving the fair price moves everything.
- **Makers who can't pay are skipped**, and the other makers keep filling, as in §4.4.
- **17 tests**, including one that tries about 100,000 small cases to check that the numbers always add up and that no maker ever sells more than they offered.
- **Next:** an on-chain version with sequence numbers on quote updates.

---

## What I like in your design

- **Makers share a price by size, not by who came first.** On Solana you can't control which transaction lands first, so "first come, first served" would turn into a race for fees and speed. Sharing by size makes makers compete on better prices instead.
- **When price feeds disagree, risky trades stop, but closing unsafe accounts still works.** Safe and still running.
- **Paper profit can't be withdrawn until the other side has actually paid.** This is the hole that drained Mango Markets in 2022.

---

## Questions I'd love to ask

1. **Does one trade block every active maker?** A taker has to include every active maker in the transaction (§4.4), and Solana locks accounts before the program runs. So does a trade block all active makers in that market, not only the ones it actually trades with?
2. **Can old quotes come back?** "Turn on" and "turn off" for a Maker Book don't carry a sequence number (§4.2). If a maker turns quotes off, but an older "turn on" lands later, do the old quotes come back?
3. **Do maker quotes lock up margin, like limit orders do?** If not, the book could look bigger than what makers can really pay for.

---

## One idea for the maker-account problem (§1.2)

Today a maker has **one account for all markets**, so a SOL trade and an ETH trade with the same maker have to wait for each other.

One idea: let each maker set aside **a separate budget for each market**, in its own small account. Trades in different markets would then stop waiting on each other, and the safety check would still happen inside every trade.

The cost: some of the maker's money sits unused in each budget, and budgets need topping up.

Have you looked at something like this?

---

Thanks for reading. I'd be happy to walk through the code, or any of this, on a call.
