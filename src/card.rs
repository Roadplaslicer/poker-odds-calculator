//! Card parsing and the 64-bit hand mask.
//!
//! A card is a number 0..52: `rank * 4 + suit`, rank 0 = deuce .. 12 = ace,
//! suit 0..4 = clubs, diamonds, hearts, spades.
//! A set of cards is a `u64` with one 16-bit lane per suit and one bit per
//! rank inside the lane, so `(mask >> (16 * suit)) & 0x1fff` is the rank set
//! of that suit.

use std::fmt;

pub const RANKS: &[u8; 13] = b"23456789TJQKA";
pub const SUITS: &[u8; 4] = b"cdhs";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Card(pub u8);

impl Card {
    pub fn new(rank: u8, suit: u8) -> Card {
        assert!(rank < 13 && suit < 4);
        Card(rank * 4 + suit)
    }
    pub fn rank(self) -> u8 {
        self.0 / 4
    }
    pub fn suit(self) -> u8 {
        self.0 % 4
    }
    /// Bit of this card in a hand mask.
    #[inline]
    pub fn bit(self) -> u64 {
        1u64 << (16 * self.suit() as u32 + self.rank() as u32)
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}",
            RANKS[self.rank() as usize] as char,
            SUITS[self.suit() as usize] as char
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

fn parse_one(r: u8, s: u8) -> Result<Card, ParseError> {
    let r = r.to_ascii_uppercase();
    let s = s.to_ascii_lowercase();
    let rank = match r {
        b'1' => None,
        _ => RANKS.iter().position(|&x| x == r),
    }
    .ok_or_else(|| ParseError(format!("bad rank '{}'", r as char)))?;
    let suit = SUITS
        .iter()
        .position(|&x| x == s)
        .ok_or_else(|| ParseError(format!("bad suit '{}'", s as char)))?;
    Ok(Card::new(rank as u8, suit as u8))
}

/// Parse a run of cards such as `"AhKh"`, `"Qh 7h 2c"` or `"Td,9d"`.
/// `10` is accepted as a ten. Duplicates inside the string are an error.
pub fn parse_cards(text: &str) -> Result<Vec<Card>, ParseError> {
    let cleaned: Vec<u8> = text
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b',' && *b != b'-')
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cleaned.len() {
        if cleaned[i] == b'1' && cleaned.get(i + 1) == Some(&b'0') {
            let s = *cleaned
                .get(i + 2)
                .ok_or_else(|| ParseError(format!("missing suit in '{}'", text)))?;
            out.push(parse_one(b'T', s)?);
            i += 3;
            continue;
        }
        let s = *cleaned
            .get(i + 1)
            .ok_or_else(|| ParseError(format!("missing suit in '{}'", text)))?;
        out.push(parse_one(cleaned[i], s)?);
        i += 2;
    }
    let mut seen = 0u64;
    for c in &out {
        if seen & c.bit() != 0 {
            return Err(ParseError(format!("card {} appears twice", c)));
        }
        seen |= c.bit();
    }
    Ok(out)
}

/// Combine cards into a hand mask.
pub fn mask_of(cards: &[Card]) -> u64 {
    cards.iter().fold(0, |m, c| m | c.bit())
}

/// All 52 cards in a fixed order.
pub fn full_deck() -> Vec<Card> {
    (0..52u8).map(Card).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints() {
        let cards = parse_cards("Ah kd 10c 2s").unwrap();
        let shown: Vec<String> = cards.iter().map(|c| c.to_string()).collect();
        assert_eq!(shown, ["Ah", "Kd", "Tc", "2s"]);
    }

    #[test]
    fn rejects_duplicates_and_junk() {
        assert!(parse_cards("AhAh").is_err());
        assert!(parse_cards("Ax").is_err());
        assert!(parse_cards("A").is_err());
    }

    #[test]
    fn mask_has_one_bit_per_card() {
        let m = mask_of(&full_deck());
        assert_eq!(m.count_ones(), 52);
        assert_eq!(m, 0x1fff_1fff_1fff_1fff);
    }
}
