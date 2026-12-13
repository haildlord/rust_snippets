use std::collections::BTreeMap;

fn main() {
    // Maps: price -> total lots available at that price
    let mut book: BTreeMap<u64, u64> = BTreeMap::new();
    println!("{:?}", *book.entry(0).or_insert(100));
}

use crate::book::Level;
use std::collections::BTreeMap;

pub const MAX_BANDS: usize = 30; // whitepaper: up to 30 bands per side

/// `size_per_tick` lots at every tick from `from` to `to` ticks away from the fair price.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub from: u64,
    pub to: u64,
    pub size_per_tick: u64,
}

/// Ask side of a density quote. Moving `fair_ask` moves the whole curve,
/// which is why a maker can requote with a tiny update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DensityAsks {
    pub fair_ask: u64,
    pub bands: Vec<Band>,
}

/// Turns the curve into price levels, best (lowest) price first.
/// Overlapping bands add up. Bands past MAX_BANDS are ignored.
pub fn expand_asks(q: &DensityAsks) -> Vec<Level> {
    
    let mut by_price: BTreeMap<u64, u64> = BTreeMap::new();

    // ❌ PANICS at runtime if `q.bands.len() < 30`!
    // for band in &q.bands[..MAX_BANDS] { ... }

    // Option<T> (opt.take()) : Steals the value out of Some(x) and leaves None in its place.

    for band in q.bands.iter().take(MAX_BANDS) {
        for dist in band.from..=band.to {
            *by_price.entry(q.fair_ask + dist).or_insert(0) += band.size_per_tick;
        }
    }

    by_price
        .into_iter()
        .filter(|&(_, size)| size > 0)
        .map(|(price, size)| Level { price, size })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::{take_buy, totals, Fill};

    #[test]
    fn one_band() {
        let q = DensityAsks { fair_ask: 18000, bands: vec![Band { from: 2, to: 4, size_per_tick: 10 }] };
        assert_eq!(
            expand_asks(&q),
            vec![
                Level { price: 18002, size: 10 },
                Level { price: 18003, size: 10 },
                Level { price: 18004, size: 10 },
            ]
        );
    }

    #[test]
    fn overlapping_bands_add_up() {
        let q = DensityAsks {
            fair_ask: 18000,
            bands: vec![
                Band { from: 1, to: 2, size_per_tick: 5 },
                Band { from: 2, to: 3, size_per_tick: 3 },
            ],
        };
        assert_eq!(
            expand_asks(&q),
            vec![
                Level { price: 18001, size: 5 },
                Level { price: 18002, size: 8 },
                Level { price: 18003, size: 3 },
            ]
        );
    }

    #[test]
    fn moving_fair_price_moves_whole_curve() {
        let mut q = DensityAsks { fair_ask: 18000, bands: vec![Band { from: 1, to: 3, size_per_tick: 4 }] };
        let before = expand_asks(&q);
        q.fair_ask = 18010;
        let after = expand_asks(&q);
        for (b, a) in before.iter().zip(after.iter()) {
            assert_eq!(a.price, b.price + 10);
            assert_eq!(a.size, b.size);
        }
    }

    #[test]
    fn density_maker_in_composite_book() {
        // density maker (source 0) next to a plain maker (source 1)
        let density = expand_asks(&DensityAsks {
            fair_ask: 18000,
            bands: vec![Band { from: 1, to: 3, size_per_tick: 10 }],
        });
        let plain = vec![Level { price: 18002, size: 10 }];

        let fills = take_buy(&[density, plain], 25, u64::MAX, 0);

        // 18001: only the curve, 10. 15 left, 18002 has 10 + 10 -> 7.5 each -> 7/7, leftover lot to source 0
        assert_eq!(
            fills,
            vec![
                Fill { source: 0, price: 18001, lots: 10 },
                Fill { source: 0, price: 18002, lots: 8 },
                Fill { source: 1, price: 18002, lots: 7 },
            ]
        );
        assert_eq!(totals(&fills).0, 25);
    }
}