//! The evaluator against the published hand-frequency tables
//! (https://en.wikipedia.org/wiki/Poker_probability): every 5-card and
//! every 7-card hand from a 52-card deck is evaluated once.

use pokerodds::{category, Card};
use std::collections::HashSet;

fn deck() -> Vec<u64> {
    (0..52u8).map(|c| Card(c).bit()).collect()
}

#[test]
fn all_5_card_hands() {
    let d = deck();
    let mut counts = [0u64; 9];
    let mut classes = HashSet::new();
    for a in 0..52 {
        for b in a + 1..52 {
            for c in b + 1..52 {
                for e in c + 1..52 {
                    for f in e + 1..52 {
                        let v = pokerodds::evaluate_mask(d[a] | d[b] | d[c] | d[e] | d[f]);
                        counts[category(v) as usize] += 1;
                        classes.insert(v);
                    }
                }
            }
        }
    }
    // high card .. straight flush (royal flushes included in the last bucket)
    assert_eq!(
        counts,
        [1_302_540, 1_098_240, 123_552, 54_912, 10_200, 5_108, 3_744, 624, 40]
    );
    assert_eq!(counts.iter().sum::<u64>(), 2_598_960);
    assert_eq!(classes.len(), 7_462);
}

#[test]
fn all_7_card_hands() {
    let d = deck();
    let mut counts = [0u64; 9];
    for a in 0..52 {
        for b in a + 1..52 {
            let ab = d[a] | d[b];
            for c in b + 1..52 {
                let abc = ab | d[c];
                for e in c + 1..52 {
                    let abce = abc | d[e];
                    for f in e + 1..52 {
                        let x = abce | d[f];
                        for g in f + 1..52 {
                            let y = x | d[g];
                            for h in g + 1..52 {
                                let v = pokerodds::evaluate_mask(y | d[h]);
                                counts[category(v) as usize] += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        counts,
        [
            23_294_460, 58_627_800, 31_433_400, 6_461_620, 6_180_020, 4_047_644, 3_473_184,
            224_848, 41_584
        ]
    );
    assert_eq!(counts.iter().sum::<u64>(), 133_784_560);
}
