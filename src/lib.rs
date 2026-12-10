//! Poker odds calculator: exact Texas Hold'em equity by full board enumeration.
//!
//! ```
//! use pokerodds::{equity, parse_cards};
//!
//! let hands = vec![parse_cards("AsAh").unwrap(), parse_cards("KdKc").unwrap()];
//! let r = equity(&hands, &[], &[], 0).unwrap();
//! assert_eq!(r.boards, 1_712_304);
//! assert!((r.equity(0) - 0.81255).abs() < 0.00001);
//! ```

pub mod card;
pub mod equity;
pub mod eval;

#[cfg(feature = "python")]
mod python;

pub use card::{mask_of, parse_cards, Card};
pub use equity::{choose, equity, EquityError, EquityResult, PlayerResult};
pub use eval::{category, category_name, evaluate_mask};

/// Evaluate 5 to 7 cards given as text, e.g. `"AsKsQsJsTs9h2c"`.
pub fn evaluate(text: &str) -> Result<u32, card::ParseError> {
    let cards = parse_cards(text)?;
    if !(5..=7).contains(&cards.len()) {
        return Err(card::ParseError(format!(
            "evaluate takes 5 to 7 cards, got {}",
            cards.len()
        )));
    }
    Ok(evaluate_mask(mask_of(&cards)))
}
