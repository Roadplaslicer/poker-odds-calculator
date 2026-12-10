//! pokerodds AhKh QsQd [--board Qh7h2c] [--dead 3d] [--threads N] [--json]

use pokerodds::{equity, parse_cards, Card};
use std::process::exit;
use std::time::Instant;

const USAGE: &str = "usage: pokerodds HAND HAND [HAND...] [--board CARDS] [--dead CARDS] [--threads N] [--json]
  HAND   two cards, e.g. AhKh or 'Ah Kh' (ranks 2-9 T J Q K A, suits c d h s)
  --board  0, 3, 4 or 5 community cards, e.g. Qh7h2c
  --dead   cards removed from the deck
  --threads  worker threads (default: all cores)
  --json   print one JSON object instead of a table";

fn fail(msg: &str) -> ! {
    eprintln!("pokerodds: {}\n{}", msg, USAGE);
    exit(2)
}

fn parse(text: &str) -> Vec<Card> {
    parse_cards(text).unwrap_or_else(|e| fail(&e.0))
}

fn main() {
    let mut hands_text = Vec::new();
    let mut board = Vec::new();
    let mut dead = Vec::new();
    let mut threads = 0usize;
    let mut json = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                println!("{}", USAGE);
                return;
            }
            "--board" | "-b" => board = parse(&args.next().unwrap_or_else(|| fail("--board needs cards"))),
            "--dead" | "-d" => dead = parse(&args.next().unwrap_or_else(|| fail("--dead needs cards"))),
            "--threads" | "-t" => {
                threads = args
                    .next()
                    .and_then(|x| x.parse().ok())
                    .unwrap_or_else(|| fail("--threads needs a number"))
            }
            "--json" => json = true,
            _ if a.starts_with('-') => fail(&format!("unknown option {}", a)),
            _ => hands_text.push(a),
        }
    }
    let hands: Vec<Vec<Card>> = hands_text.iter().map(|h| parse(h)).collect();
    let started = Instant::now();
    let r = equity(&hands, &board, &dead, threads).unwrap_or_else(|e| fail(&e.0));
    let secs = started.elapsed().as_secs_f64();

    let name = |i: usize| hands[i].iter().map(|c| c.to_string()).collect::<String>();
    if json {
        let players: Vec<String> = (0..hands.len())
            .map(|i| {
                format!(
                    "{{\"hand\":\"{}\",\"win\":{:.6},\"tie\":{:.6},\"equity\":{:.6}}}",
                    name(i),
                    r.win(i),
                    r.tie(i),
                    r.equity(i)
                )
            })
            .collect();
        println!("{{\"boards\":{},\"players\":[{}]}}", r.boards, players.join(","));
        return;
    }
    let board_text: String = board.iter().map(|c| c.to_string()).collect();
    println!(
        "board: {}   boards dealt: {}   time: {:.3}s",
        if board_text.is_empty() { "-".to_string() } else { board_text },
        r.boards,
        secs
    );
    println!("{:<6} {:>8} {:>8} {:>8}", "hand", "win %", "tie %", "equity %");
    for i in 0..hands.len() {
        println!(
            "{:<6} {:>8.3} {:>8.3} {:>8.3}",
            name(i),
            100.0 * r.win(i),
            100.0 * r.tie(i),
            100.0 * r.equity(i)
        );
    }
}
