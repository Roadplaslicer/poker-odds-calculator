//! Hand evaluator for 5, 6 or 7 cards.
//!
//! The evaluator works on the 64-bit mask from [`crate::card`]. Rank counts
//! come from a bitwise adder over the four suit lanes; straights, flushes and
//! kickers come from three 8192-entry tables indexed by a 13-bit rank set.
//! The tables are built at compile time, so there is no start-up cost.
//!
//! The result is a `u32` where a larger number is a stronger hand:
//! `category << 20 | five 4-bit ranks`, best rank first.

pub const HIGH_CARD: u32 = 0;
pub const PAIR: u32 = 1;
pub const TWO_PAIR: u32 = 2;
pub const TRIPS: u32 = 3;
pub const STRAIGHT: u32 = 4;
pub const FLUSH: u32 = 5;
pub const FULL_HOUSE: u32 = 6;
pub const QUADS: u32 = 7;
pub const STRAIGHT_FLUSH: u32 = 8;

pub const CATEGORY_NAMES: [&str; 9] = [
    "high card",
    "one pair",
    "two pair",
    "three of a kind",
    "straight",
    "flush",
    "full house",
    "four of a kind",
    "straight flush",
];

/// Highest straight in a rank set, stored as `high rank + 1` (0 = none).
/// The wheel A-2-3-4-5 counts as a five-high straight.
static STRAIGHT_HIGH: [u8; 8192] = build_straight_table();

/// The five highest ranks of a rank set packed as nibbles, best first.
/// Sets with fewer than five ranks are packed into the high nibbles.
static KICKERS: [u32; 8192] = build_kicker_table();

/// Complete hand value for a single suit lane holding five or more cards.
static FLUSH_VALUE: [u32; 8192] = build_flush_table();

const fn build_straight_table() -> [u8; 8192] {
    let mut t = [0u8; 8192];
    let mut m = 0usize;
    while m < 8192 {
        let mut high = 12i32;
        let mut found = 0u8;
        while high >= 4 {
            let need = 0x1fusize << (high - 4);
            if m & need == need {
                found = high as u8 + 1;
                break;
            }
            high -= 1;
        }
        if found == 0 && (m & 0x100f) == 0x100f {
            found = 3 + 1;
        }
        t[m] = found;
        m += 1;
    }
    t
}

const fn build_kicker_table() -> [u32; 8192] {
    let mut t = [0u32; 8192];
    let mut m = 0usize;
    while m < 8192 {
        let mut packed = 0u32;
        let mut taken = 0u32;
        let mut r = 12i32;
        while r >= 0 && taken < 5 {
            if m & (1 << r) != 0 {
                packed |= (r as u32) << (16 - 4 * taken);
                taken += 1;
            }
            r -= 1;
        }
        t[m] = packed;
        m += 1;
    }
    t
}

const fn build_flush_table() -> [u32; 8192] {
    let straights = build_straight_table();
    let kickers = build_kicker_table();
    let mut t = [0u32; 8192];
    let mut m = 0usize;
    while m < 8192 {
        if (m as u32).count_ones() >= 5 {
            let s = straights[m];
            t[m] = if s != 0 {
                (STRAIGHT_FLUSH << 20) | ((s as u32 - 1) << 16)
            } else {
                (FLUSH << 20) | kickers[m]
            };
        }
        m += 1;
    }
    t
}

#[inline(always)]
fn top_rank(set: u32) -> u32 {
    31 - set.leading_zeros()
}

/// The `n` best ranks of `set`, packed low-aligned (n nibbles).
#[inline(always)]
fn top(set: u32, n: u32) -> u32 {
    KICKERS[set as usize] >> (4 * (5 - n))
}

/// Evaluate a hand mask holding 5, 6 or 7 cards.
#[inline]
pub fn evaluate_mask(mask: u64) -> u32 {
    let c = (mask & 0x1fff) as u32;
    let d = ((mask >> 16) & 0x1fff) as u32;
    let h = ((mask >> 32) & 0x1fff) as u32;
    let s = ((mask >> 48) & 0x1fff) as u32;

    for lane in [c, d, h, s] {
        if lane.count_ones() >= 5 {
            return FLUSH_VALUE[lane as usize];
        }
    }

    // Per-rank card count as three bit planes: count = b0 + 2*b1 + 4*b2.
    let (t1, c1) = (c ^ d, c & d);
    let (t2, c2) = (h ^ s, h & s);
    let b0 = t1 ^ t2;
    let b1 = c1 ^ c2 ^ (t1 & t2);
    let quads = c1 & c2;
    let trips = b0 & b1;
    let pairs = b1 & !b0;
    let ranks = c | d | h | s;

    if quads != 0 {
        let q = top_rank(quads);
        return (QUADS << 20) | (q << 16) | (top(ranks & !(1 << q), 1) << 12);
    }
    if trips != 0 {
        let t = top_rank(trips);
        let rest = (trips & !(1 << t)) | pairs;
        if rest != 0 {
            return (FULL_HOUSE << 20) | (t << 16) | (top_rank(rest) << 12);
        }
    }
    let st = STRAIGHT_HIGH[ranks as usize] as u32;
    if st != 0 {
        return (STRAIGHT << 20) | ((st - 1) << 16);
    }
    if trips != 0 {
        let t = top_rank(trips);
        return (TRIPS << 20) | (t << 16) | (top(ranks & !(1 << t), 2) << 8);
    }
    if pairs != 0 {
        let p1 = top_rank(pairs);
        let others = pairs & !(1 << p1);
        if others != 0 {
            let p2 = top_rank(others);
            let kick = top(ranks & !(1 << p1) & !(1 << p2), 1);
            return (TWO_PAIR << 20) | (p1 << 16) | (p2 << 12) | (kick << 8);
        }
        return (PAIR << 20) | (p1 << 16) | (top(ranks & !(1 << p1), 3) << 4);
    }
    (HIGH_CARD << 20) | KICKERS[ranks as usize]
}

/// Category index (0 = high card .. 8 = straight flush) of a hand value.
pub fn category(value: u32) -> u32 {
    value >> 20
}

pub fn category_name(value: u32) -> &'static str {
    CATEGORY_NAMES[category(value) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::{mask_of, parse_cards};

    fn ev(s: &str) -> u32 {
        evaluate_mask(mask_of(&parse_cards(s).unwrap()))
    }

    #[test]
    fn categories() {
        assert_eq!(category_name(ev("AsKsQsJsTs9h2c")), "straight flush");
        assert_eq!(category_name(ev("5d4d3d2dAd")), "straight flush");
        assert_eq!(category_name(ev("9c9d9h9s2c3d4h")), "four of a kind");
        assert_eq!(category_name(ev("9c9d9hKsKc3d4h")), "full house");
        assert_eq!(category_name(ev("9c9d9hKsKcKd4h")), "full house");
        assert_eq!(category_name(ev("Ah9h5h3h2hKdKc")), "flush");
        assert_eq!(category_name(ev("Ah2c3d4s5hKdKc")), "straight");
        assert_eq!(category_name(ev("7c7d7hAs2c3d9h")), "three of a kind");
        assert_eq!(category_name(ev("7c7dAhAs2c2d9h")), "two pair");
        assert_eq!(category_name(ev("7c7dAhKs2c4d9h")), "one pair");
        assert_eq!(category_name(ev("7c8dAhKs2c4d9h")), "high card");
    }

    #[test]
    fn ordering_inside_categories() {
        // Wheel loses to a six-high straight.
        assert!(ev("Ah2c3d4s5h") < ev("2c3d4s5h6c"));
        // Kings full of aces beats queens full of aces.
        assert!(ev("KcKdKhAsAc") > ev("QcQdQhAsAc"));
        // Third pair plays as a kicker: AA KK Q beats AA KK J.
        assert!(ev("AcAdKcKdQh2c2d") > ev("AcAdKcKdJh2c2d"));
        // Fifth kicker decides.
        assert!(ev("AcKdQh9s7c") > ev("AcKdQh9s6c"));
        // Higher flush card wins.
        assert!(ev("Ah9h5h3h2h") > ev("Kh9h5h3h2h"));
    }

    #[test]
    fn best_five_of_seven() {
        // The board plays: both seven-card hands are the same straight.
        assert_eq!(ev("TcJdQhKsAc2d3h"), ev("TcJdQhKsAc4d5h"));
    }
}
