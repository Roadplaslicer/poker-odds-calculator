//! cargo run --release --example bench
//! Times the evaluator over all 133,784,560 seven-card hands on one thread,
//! then a few equity runs on one thread and on all cores.

use pokerodds::{equity, evaluate_mask, parse_cards, Card};
use std::time::Instant;

fn main() {
    let d: Vec<u64> = (0..52u8).map(|c| Card(c).bit()).collect();
    let t = Instant::now();
    let mut n = 0u64;
    let mut check = 0u64;
    for a in 0..52 {
        for b in a + 1..52 {
            for c in b + 1..52 {
                for e in c + 1..52 {
                    for f in e + 1..52 {
                        for g in f + 1..52 {
                            let x = d[a] | d[b] | d[c] | d[e] | d[f] | d[g];
                            for h in g + 1..52 {
                                check = check.wrapping_add(evaluate_mask(x | d[h]) as u64);
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    let s = t.elapsed().as_secs_f64();
    println!(
        "evaluator: {} hands in {:.2}s, {:.0} million hands/s (checksum {})",
        n,
        s,
        n as f64 / s / 1e6,
        check
    );

    let cores = std::thread::available_parallelism().map(|x| x.get()).unwrap_or(1);
    for (hands, board) in [
        (vec!["AsAh", "KdKc"], ""),
        (vec!["AhKd", "8c8s", "6h5h"], ""),
        (vec!["AhKh", "QsQd", "JcTc", "9d9s", "7h6h", "5c5d"], ""),
        (vec!["Ah5h", "QcQd", "JsTs"], "9h8h2c"),
    ] {
        let hs: Vec<_> = hands.iter().map(|h| parse_cards(h).unwrap()).collect();
        let board = parse_cards(board).unwrap();
        let mut row = format!("{:<48}", hands.join(" vs "));
        for threads in [1, cores] {
            let best = (0..5)
                .map(|_| {
                    let t = Instant::now();
                    let r = equity(&hs, &board, &[], threads).unwrap();
                    std::hint::black_box(r);
                    t.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min);
            row += &format!(" {:>3} thr {:>8.1} ms", threads, best * 1e3);
        }
        println!("{}", row);
    }
}
