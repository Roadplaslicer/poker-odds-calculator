# Poker Odds Calculator

A poker odds calculator for Texas Hold'em that deals every board still possible and counts who wins, so the equity it prints is exact, with no sampling error. The core is a Rust crate with a command-line tool and Python bindings; aces against kings preflop come out at 81.255% when the suits do not overlap and 82.637% when they do.

![Poker odds calculator: exact Texas Hold'em equity by full board enumeration](assets/banner.webp)

```text
$ pokerodds AsAh KdKc
board: -   boards dealt: 1712304   time: 0.007s
hand      win %    tie % equity %
AsAh     81.065    0.382   81.255
KdKc     18.554    0.382   18.745
```

Updated 10.12.2026. Poker is gambling and the calculator is for 18+ players studying the game. Equity describes the cards, not your bankroll; set a limit before you play and stop when you reach it.

## How exact enumeration works

Two hole cards per player plus the known board leave a fixed deck. The calculator deals every combination of the missing board cards from that deck, evaluates each player's best five of seven, and gives the pot to the strongest hand. Split pots are shared evenly. Equity is the average share of the pot a hand takes across all boards, so it equals win % plus that hand's part of the tied boards.

The number of boards depends only on how many cards are still unseen:

| Spot | Unseen cards | Boards dealt |
|---|---|---|
| 2 players, preflop | 48 | C(48,5) = 1,712,304 |
| 3 players, preflop | 46 | C(46,5) = 1,370,754 |
| 6 players, preflop | 40 | C(40,5) = 658,008 |
| 2 players, flop | 45 | C(45,2) = 990 |
| 2 players, turn | 44 | 44 |
| 3 players, flop | 43 | C(43,2) = 903 |

More players means fewer boards, because each extra hand takes two cards out of the deck. Even the largest case is small enough to finish in a few milliseconds, which is why the tool never falls back to Monte Carlo. Pot shares are counted as integers in units of 1/2520 (the least common multiple of 1 to 10), so a three-way or seven-way split adds up without rounding drift.

Suits matter more than people expect. AA against KK across all 36 suit combinations averages 81.946% for the aces, but the exact figure moves by almost 1.4 points with the suits:

| Hands | AA equity | Why |
|---|---|---|
| AcAd vs KhKs | 81.255% | Kings have two flush draws the aces cannot share |
| AsAh vs KdKc | 81.255% | Same structure, different labels |
| AcAd vs KcKd | 82.637% | Any flush the kings make, an ace of that suit makes higher |
| 36-combination average | 81.946% | `cargo run --release --example aa_vs_kk` |

## Install (pip / cargo)

The crate and the Python package build from source, so you need a Rust toolchain from [rustup](https://rustup.rs) in both cases.

```bash
# command-line tool
cargo install --git https://github.com/Roadplaslicer/poker-odds-calculator

# Python package (maturin compiles the Rust core, abi3 wheel for Python 3.9+)
pip install git+https://github.com/Roadplaslicer/poker-odds-calculator
```

From a clone:

```bash
cargo test                          # 20 tests, including all 133,784,560 seven-card hands
cargo build --release               # target/release/pokerodds
pip install maturin && maturin develop --release
pytest python/tests
```

Python usage:

```python
import pokerodds

r = pokerodds.equity(["AhKh", "QsQd"], board="Qh7h2c3d")
print(r["boards"])                      # 44
for p in r["players"]:
    print(p["hand"], round(100 * p["equity"], 3))
# AhKh 15.909
# QsQd 84.091

pokerodds.evaluate("AsKsQsJsTs9h2c")    # (9175040, 'straight flush')
```

`equity()` returns a dict with `boards` and one entry per player holding `win`, `tie`, `equity` as fractions plus the raw `wins` and `ties` counts. The GIL is released while the boards are dealt, so other Python threads keep running.

## CLI examples

Cards are written as rank plus suit: ranks `2-9 T J Q K A`, suits `c d h s`. `10` is accepted for a ten.

```text
$ pokerodds AhKh QsQd
board: -   boards dealt: 1712304   time: 0.004s
hand      win %    tie % equity %
AhKh     46.018    0.393   46.214
QsQd     53.589    0.393   53.786

$ pokerodds Ah5h QcQd JsTs --board 9h8h2c
board: 9h8h2c   boards dealt: 903   time: 0.000s
hand      win %    tie % equity %
Ah5h     47.065    0.000   47.065
QcQd     39.646    0.000   39.646
JsTs     13.289    0.000   13.289

$ pokerodds 7c7d AsKs --board 2h3dQc --dead Ac --json
{"boards":946,"players":[{"hand":"7c7d","win":0.760042,"tie":0.000000,"equity":0.760042},{"hand":"AsKs","win":0.239958,"tie":0.000000,"equity":0.239958}]}
```

With the ace of clubs known to be gone, sevens on a 2-3-Q flop hold 76.004% against ace-king of spades over the 946 remaining turn and river pairs.

| Flag | Meaning |
|---|---|
| `--board`, `-b` | 0, 3, 4 or 5 community cards |
| `--dead`, `-d` | cards removed from the deck, such as a folded hand you saw |
| `--threads`, `-t` | worker threads, default all cores |
| `--json` | one JSON object for scripts |

Two to ten hands per run. Ranges and random hands are not supported; give each player exact cards. For a quick check in the browser, including a random opponent and a Monte Carlo mode, the [Texas Hold'em odds calculator page](https://roadplaslicer.github.io/slot-rtp-data/poker-odds-calculator/?utm_source=github&utm_medium=readme&utm_campaign=Roadplaslicer) runs the same kind of enumeration without installing anything.

## Hand evaluator design

A hand is a `u64` with one 16-bit lane per suit and one bit per rank, so adding a card is a single OR and the board loop never touches arrays of card structs.

The evaluator in `src/eval.rs` reads the four suit lanes and works on 13-bit rank sets:

1. If any lane holds five or more cards, a precomputed 8192-entry flush table returns the final value, straight flush included.
2. A bitwise adder over the four lanes gives every rank's count as three bit planes, which separates quads, trips and pairs without a loop.
3. An 8192-entry straight table gives the top of any straight, with A-2-3-4-5 ranked as five-high.
4. An 8192-entry kicker table packs the five best ranks of any rank set, and the category branches cut the kickers they need from it.

All three tables are built by `const fn` at compile time. The result is `category << 20` followed by five 4-bit ranks, so comparing two hands is comparing two integers.

The tests check the evaluator against the full frequency tables on [Wikipedia's poker probability page](https://en.wikipedia.org/wiki/Poker_probability). All 2,598,960 five-card hands produce exactly 7,462 distinct values and the textbook category counts (40 straight flushes, 624 quads, 3,744 full houses and so on). All 133,784,560 seven-card hands match the seven-card column, from 41,584 straight flushes to 23,294,460 high-card hands.

Equities were checked a second way. The spots in `tests/known_equities.rs` were enumerated board by board with [phevaluator](https://github.com/HenryRLee/PokerHandEvaluator), an unrelated perfect-hash evaluator, and every win, tie and equity figure agrees to three decimals. The script is `tools/check_phevaluator.py`.

## Performance

Measured with `cargo run --release --example bench` on an Apple M4 with 10 cores, best of five runs:

| Task | 1 thread | 10 threads |
|---|---|---|
| Evaluate all 133,784,560 seven-card hands | 0.34 s (388 million hands/s) | |
| AsAh vs KdKc, preflop, 1,712,304 boards | 13.4 ms | 2.7 ms |
| AhKd vs 8c8s vs 6h5h, preflop | 14.8 ms | 3.2 ms |
| Six hands preflop, 658,008 boards | 13.0 ms | 3.0 ms |
| Three hands on the flop, 903 boards | under 0.1 ms | 0.1 ms |

Threads split the work by the first board card and pull tasks from a shared counter, so the answer does not depend on the thread count (a test compares 1 and 8 threads). On tiny jobs such as flop spots, a single thread is faster than starting ten.

## FAQ

**How accurate is this poker odds calculator?**
Exact. Every possible board is dealt once, so there is no confidence interval. The only rounding is in how many decimals you print.

**Why is AA vs KK sometimes 81% and sometimes 82%?**
The suits decide it. When the kings hold suits the aces do not, they keep two flush draws of their own and the aces drop to 81.255%. When both kings share suits with the aces, the aces rise to 82.637%. Averaged over all 36 suit pairings it is 81.946%.

**What is the difference between win % and equity?**
Win % counts boards a hand wins alone. Equity adds that hand's share of split pots. In AsAh vs KdKc the aces win 81.065% of boards outright and chop 0.382%, which is worth 81.255% of the pot over time.

**Can it calculate odds against a range or a random hand?**
Not in this version. Exact enumeration against a random hand means 1,225 opponent holdings times every board, which is a different trade-off. The browser calculator linked above handles a random opponent. For which hand beats which, the [poker hand rankings and rules](https://roadplaslicer.github.io/slot-rtp-data/poker-rules/?utm_source=github&utm_medium=readme&utm_campaign=Roadplaslicer) page lists every category with examples.

**Does it support Omaha or short deck?**
No. The evaluator assumes a 52-card deck and best five of seven, which is Texas Hold'em. Omaha's two-from-hand rule needs a different combination step.

## License

MIT, see [LICENSE](LICENSE).
