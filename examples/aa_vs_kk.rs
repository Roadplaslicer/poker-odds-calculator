//! AA against KK over all 36 suit combinations, plus the two extremes.
//! cargo run --release --example aa_vs_kk

use pokerodds::{equity, Card};

fn main() {
    let pairs = |rank: u8| {
        let mut v = Vec::new();
        for a in 0..4u8 {
            for b in a + 1..4u8 {
                v.push(vec![Card::new(rank, a), Card::new(rank, b)]);
            }
        }
        v
    };
    let (mut sum, mut lo, mut hi) = (0.0, (1.0, String::new()), (0.0, String::new()));
    let mut boards = 0u64;
    for aa in pairs(12) {
        for kk in pairs(11) {
            let r = equity(&[aa.clone(), kk.clone()], &[], &[], 0).unwrap();
            let e = r.equity(0);
            boards += r.boards;
            let label = format!("{}{} vs {}{}", aa[0], aa[1], kk[0], kk[1]);
            if e < lo.0 {
                lo = (e, label.clone());
            }
            if e > hi.0 {
                hi = (e, label);
            }
            sum += e;
        }
    }
    println!("AA vs KK, 36 suit combinations, {} boards", boards);
    println!("average equity of AA: {:.3}%", 100.0 * sum / 36.0);
    println!("lowest:  {} {:.3}%", lo.1, 100.0 * lo.0);
    println!("highest: {} {:.3}%", hi.1, 100.0 * hi.0);
}
