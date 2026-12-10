//! Exact Hold'em equity: deal every possible remaining board and count.

use crate::card::{mask_of, Card};
use crate::eval::evaluate_mask;
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Split pots are counted in units of 1/2520, the least common multiple of
/// 1..=10, so a pot shared by any number of players stays an exact integer.
pub const SHARE_UNIT: u64 = 2520;
pub const MAX_PLAYERS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquityError(pub String);

impl fmt::Display for EquityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EquityError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlayerResult {
    /// Boards this player wins alone.
    pub wins: u64,
    /// Boards where this player shares the best hand.
    pub ties: u64,
    /// Pot shares in units of 1/[`SHARE_UNIT`].
    pub shares: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquityResult {
    /// Number of boards dealt.
    pub boards: u64,
    pub players: Vec<PlayerResult>,
}

impl EquityResult {
    pub fn win(&self, i: usize) -> f64 {
        self.players[i].wins as f64 / self.boards as f64
    }
    pub fn tie(&self, i: usize) -> f64 {
        self.players[i].ties as f64 / self.boards as f64
    }
    /// Share of the pot this hand takes on average (wins plus split shares).
    pub fn equity(&self, i: usize) -> f64 {
        self.players[i].shares as f64 / (self.boards * SHARE_UNIT) as f64
    }
}

fn check_inputs(hands: &[Vec<Card>], board: &[Card], dead: &[Card]) -> Result<(), EquityError> {
    if hands.len() < 2 || hands.len() > MAX_PLAYERS {
        return Err(EquityError(format!(
            "need 2 to {} hands, got {}",
            MAX_PLAYERS,
            hands.len()
        )));
    }
    for h in hands {
        if h.len() != 2 {
            return Err(EquityError(format!(
                "a Hold'em hand has 2 cards, got {}",
                h.len()
            )));
        }
    }
    if ![0, 3, 4, 5].contains(&board.len()) {
        return Err(EquityError(format!(
            "board must have 0, 3, 4 or 5 cards, got {}",
            board.len()
        )));
    }
    let mut seen = 0u64;
    for c in hands.iter().flatten().chain(board).chain(dead) {
        if seen & c.bit() != 0 {
            return Err(EquityError(format!("card {} is used twice", c)));
        }
        seen |= c.bit();
    }
    Ok(())
}

struct Tally {
    boards: u64,
    wins: Vec<u64>,
    ties: Vec<u64>,
    shares: Vec<u64>,
}

impl Tally {
    fn new(n: usize) -> Tally {
        Tally {
            boards: 0,
            wins: vec![0; n],
            ties: vec![0; n],
            shares: vec![0; n],
        }
    }

    #[inline]
    fn score(&mut self, hands: &[u64], board: u64, values: &mut [u32]) {
        let mut best = 0u32;
        let mut count = 0u64;
        for (v, h) in values.iter_mut().zip(hands) {
            *v = evaluate_mask(h | board);
            if *v > best {
                best = *v;
                count = 1;
            } else if *v == best {
                count += 1;
            }
        }
        self.boards += 1;
        let share = SHARE_UNIT / count;
        for (i, v) in values.iter().enumerate() {
            if *v == best {
                self.shares[i] += share;
                if count == 1 {
                    self.wins[i] += 1;
                } else {
                    self.ties[i] += 1;
                }
            }
        }
    }

    fn merge(&mut self, other: &Tally) {
        self.boards += other.boards;
        for i in 0..self.wins.len() {
            self.wins[i] += other.wins[i];
            self.ties[i] += other.ties[i];
            self.shares[i] += other.shares[i];
        }
    }
}

fn walk(deck: &[u64], start: usize, left: usize, acc: u64, hands: &[u64], t: &mut Tally, v: &mut [u32]) {
    if left == 0 {
        t.score(hands, acc, v);
        return;
    }
    for i in start..=deck.len() - left {
        walk(deck, i + 1, left - 1, acc | deck[i], hands, t, v);
    }
}

/// Exact equity of each hand, dealing every board that can still come.
///
/// `hands` are two-card Hold'em hands, `board` holds 0, 3, 4 or 5 known
/// community cards, `dead` cards are removed from the deck (folded or seen).
/// Work is spread over `threads` OS threads (0 = all available cores).
pub fn equity(
    hands: &[Vec<Card>],
    board: &[Card],
    dead: &[Card],
    threads: usize,
) -> Result<EquityResult, EquityError> {
    check_inputs(hands, board, dead)?;
    let n = hands.len();
    let hand_masks: Vec<u64> = hands.iter().map(|h| mask_of(h)).collect();
    let board_mask = mask_of(board);
    let used = hand_masks.iter().fold(board_mask | mask_of(dead), |a, b| a | b);
    let deck: Vec<u64> = (0..52u8)
        .map(|c| Card(c).bit())
        .filter(|b| used & b == 0)
        .collect();
    let left = 5 - board.len();
    if deck.len() < left {
        return Err(EquityError("not enough cards left to finish the board".into()));
    }

    let mut total = Tally::new(n);
    if left == 0 {
        let mut v = vec![0u32; n];
        total.score(&hand_masks, board_mask, &mut v);
    } else {
        let threads = if threads == 0 {
            std::thread::available_parallelism().map(|x| x.get()).unwrap_or(1)
        } else {
            threads
        };
        // Each task fixes the first board card; tasks are pulled from a counter.
        let tasks = deck.len() - left + 1;
        let next = AtomicUsize::new(0);
        let sink = Mutex::new(Tally::new(n));
        std::thread::scope(|scope| {
            for _ in 0..threads.min(tasks) {
                scope.spawn(|| {
                    let mut local = Tally::new(n);
                    let mut v = vec![0u32; n];
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= tasks {
                            break;
                        }
                        walk(&deck, i + 1, left - 1, board_mask | deck[i], &hand_masks, &mut local, &mut v);
                    }
                    sink.lock().unwrap().merge(&local);
                });
            }
        });
        total = sink.into_inner().unwrap();
    }

    Ok(EquityResult {
        boards: total.boards,
        players: (0..n)
            .map(|i| PlayerResult {
                wins: total.wins[i],
                ties: total.ties[i],
                shares: total.shares[i],
            })
            .collect(),
    })
}

/// Number of k-card combinations from n cards.
pub fn choose(n: u64, k: u64) -> u64 {
    if k > n {
        return 0;
    }
    (0..k).fold(1, |acc, i| acc * (n - i) / (i + 1))
}
