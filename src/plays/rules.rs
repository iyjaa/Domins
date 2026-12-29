//! Game variants and opening rules.
//!
//! Rules differ only in which tile may open a round. A [`Variant`] is the game a
//! user picks, and it gives an [`OpeningRule`] for each round.
//!
//! | Variant | Round 1 | Later rounds |
//! |---|---|---|
//! | [`Variant::Standard`] | any tile | any tile |
//! | [`Variant::Spilang`] | 0-0 | a double |
//!
//! ```
//! use domins::rules::{OpeningRule, Variant};
//! use domins::tile::Tile;
//!
//! let first = Variant::Spilang.opening_rule(1);
//! assert!(first.allows(Tile::new(0, 0).unwrap()));
//! assert!(!first.allows(Tile::new(6, 6).unwrap()));
//!
//! assert_eq!(Variant::Spilang.opening_rule(2), OpeningRule::MustPlayDouble);
//! assert_eq!(Variant::Standard.opening_rule(2), OpeningRule::Free);
//! ```

use crate::tile::Tile;
use std::fmt;
use std::str::FromStr;

/// Rule for the first tile on an empty board.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpeningRule {
    /// Any tile is allowed.
    Free,
    /// This specific tile is required (0-0 in the first round).
    MustPlay(Tile),
    /// A double is required. Pass if you do not have one.
    MustPlayDouble,
}

impl OpeningRule {
    /// House rule: 0-0 is required in the first round, then a double in each following round.
    pub fn for_round(round: u32) -> OpeningRule {
        if round <= 1 {
            match Tile::new(0, 0) {
                Some(t) => OpeningRule::MustPlay(t),
                None => OpeningRule::Free,
            }
        } else {
            OpeningRule::MustPlayDouble
        }
    }

    /// Whether `tile` may be the first tile on the board.
    pub fn allows(&self, tile: Tile) -> bool {
        match self {
            OpeningRule::Free => true,
            OpeningRule::MustPlay(t) => tile == *t,
            OpeningRule::MustPlayDouble => tile.is_double(),
        }
    }

    /// Tiles certainly not held by a player who passes on an empty board.
    pub fn excluded_by_pass(&self) -> Vec<Tile> {
        if matches!(self, OpeningRule::Free) {
            return Vec::new();
        }
        Tile::all()
            .into_iter()
            .filter(|&t| self.allows(t))
            .collect()
    }

    /// Short description in the current language.
    pub fn describe(&self) -> String {
        match self {
            OpeningRule::Free => crate::i18n::msg().opening_rule_free.to_string(),
            OpeningRule::MustPlay(t) => {
                crate::i18n::fill(crate::i18n::msg().opening_rule_tile, &[&t.to_string()])
            }
            OpeningRule::MustPlayDouble => crate::i18n::msg().opening_rule_double.to_string(),
        }
    }
}

impl FromStr for OpeningRule {
    type Err = String;

    fn from_str(s: &str) -> Result<OpeningRule, String> {
        match s.trim().to_lowercase().as_str() {
            "bebas" | "free" => Ok(OpeningRule::Free),
            "00" | "0-0" => Tile::new(0, 0)
                .map(OpeningRule::MustPlay)
                .ok_or_else(|| crate::i18n::msg().err_invalid_opening_rule.to_string()),
            "balak" | "double" => Ok(OpeningRule::MustPlayDouble),
            _ => Err(crate::i18n::msg()
                .err_invalid_opening_rule_options
                .to_string()),
        }
    }
}

/// Game variant: standard rules or the local "spilang" rule.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// No opening rule.
    Standard,
    /// Round 1 requires 0-0; in later rounds, the winner must play a double.
    Spilang,
}

impl Variant {
    /// The opening rule that applies in the given round (starting at 1).
    pub fn opening_rule(&self, round: u32) -> OpeningRule {
        match self {
            Variant::Standard => OpeningRule::Free,
            Variant::Spilang => OpeningRule::for_round(round),
        }
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Variant::Standard => write!(f, "{}", crate::i18n::msg().variant_standard),
            Variant::Spilang => write!(f, "spilang"),
        }
    }
}

impl FromStr for Variant {
    type Err = String;

    fn from_str(s: &str) -> Result<Variant, String> {
        let value = s.trim().to_lowercase();
        if value == crate::i18n::msg().variant_standard.to_lowercase()
            || matches!(value.as_str(), "biasa" | "standard" | "b")
        {
            Ok(Variant::Standard)
        } else {
            match value.as_str() {
                "spilang" | "s" => Ok(Variant::Spilang),
                _ => Err(crate::i18n::msg().err_variant.to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    #[test]
    fn rule_for_each_round() {
        assert_eq!(OpeningRule::for_round(1), OpeningRule::MustPlay(t(0, 0)));
        assert_eq!(OpeningRule::for_round(2), OpeningRule::MustPlayDouble);
        assert_eq!(OpeningRule::for_round(5), OpeningRule::MustPlayDouble);
    }

    #[test]
    fn allows_required_tiles() {
        assert!(OpeningRule::MustPlay(t(0, 0)).allows(t(0, 0)));
        assert!(!OpeningRule::MustPlay(t(0, 0)).allows(t(1, 1)));
        assert!(OpeningRule::MustPlayDouble.allows(t(4, 4)));
        assert!(!OpeningRule::MustPlayDouble.allows(t(3, 4)));
        assert!(OpeningRule::Free.allows(t(3, 4)));
    }

    #[test]
    fn pass_on_empty_board_excludes_tiles() {
        assert_eq!(OpeningRule::MustPlayDouble.excluded_by_pass().len(), 7);
        assert_eq!(OpeningRule::MustPlay(t(0, 0)).excluded_by_pass().len(), 1);
        assert!(OpeningRule::Free.excluded_by_pass().is_empty());
    }

    #[test]
    fn parses_opening_rule_from_text() {
        assert_eq!(
            "balak".parse::<OpeningRule>(),
            Ok(OpeningRule::MustPlayDouble)
        );
        assert_eq!(
            "00".parse::<OpeningRule>(),
            Ok(OpeningRule::MustPlay(t(0, 0)))
        );
        assert_eq!("bebas".parse::<OpeningRule>(), Ok(OpeningRule::Free));
        assert!("acak".parse::<OpeningRule>().is_err());
    }

    #[test]
    fn opening_rule_depends_on_variant() {
        assert_eq!(Variant::Standard.opening_rule(1), OpeningRule::Free);
        assert_eq!(Variant::Standard.opening_rule(3), OpeningRule::Free);
        assert_eq!(
            Variant::Spilang.opening_rule(1),
            OpeningRule::MustPlay(t(0, 0))
        );
        assert_eq!(
            Variant::Spilang.opening_rule(2),
            OpeningRule::MustPlayDouble
        );
    }

    #[test]
    fn parses_variant_from_text() {
        assert_eq!("biasa".parse::<Variant>(), Ok(Variant::Standard));
        assert_eq!(" Spilang ".parse::<Variant>(), Ok(Variant::Spilang));
        assert!("lain".parse::<Variant>().is_err());
    }
}
