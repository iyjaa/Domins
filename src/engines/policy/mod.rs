//! Strategies for choosing a move.
//!
//! A policy gets the legal moves and picks one. Three are built in:
//!
//! | Policy | Behaviour |
//! |---|---|
//! | [`Greedy`] | Plays the tile with the most pips. |
//! | [`LockAware`] | Also weighs staying playable, blocking, and helping the partner. |
//! | [`Random`] | Any legal move. A baseline for experiments. |
//!
//! Implement [`Policy`] to write your own, and use [`find`] to look one up by
//! name.
//!
//! ```
//! use domins::policy::{self, POLICIES};
//!
//! assert_eq!(policy::find("lock-aware").unwrap().name(), "lock-aware");
//! for p in POLICIES {
//!     println!("{}", p.name());
//! }
//! ```
//!
//! To add a built-in policy, create a file in `src/engines/policy/`, declare the
//! module in `mod.rs`, and add the type to [`POLICIES`].

use crate::board::Side;
use crate::bot::View;
use crate::rng::Rng;
use crate::tile::Tile;
use std::fmt;

mod greedy;
mod lock_aware;
mod random;

pub use greedy::Greedy;
pub use lock_aware::LockAware;
pub use random::Random;

/// A strategy for choosing a move.
///
/// A policy sees its own hand and public information only, through [`View`].
///
/// # Example
///
/// ```
/// use domins::board::Side;
/// use domins::bot::View;
/// use domins::policy::Policy;
/// use domins::rng::Rng;
/// use domins::tile::Tile;
///
/// /// Plays the lightest tile first.
/// #[derive(Debug)]
/// struct Lightest;
///
/// impl Policy for Lightest {
///     fn name(&self) -> &'static str {
///         "lightest"
///     }
///
///     fn choose(&self, _view: &View, moves: &[(Tile, Side)], _rng: &mut Rng) -> Option<(Tile, Side)> {
///         moves.iter().copied().min_by_key(|(tile, _)| tile.pips())
///     }
/// }
/// ```
///
/// To compare it with another policy, see [`versus::run`](crate::versus::run).
pub trait Policy: fmt::Debug + Sync {
    /// Name used on the command line. Must be unique.
    fn name(&self) -> &'static str;

    /// Other accepted names.
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }

    /// Name shown to the user.
    fn label(&self) -> &'static str {
        self.name()
    }

    /// Picks one of `moves`. Return `None` only when `moves` is empty.
    /// Called very often inside simulations, so keep it fast.
    fn choose(&self, view: &View, moves: &[(Tile, Side)], rng: &mut Rng) -> Option<(Tile, Side)>;
}

/// A policy that can be copied around freely.
pub type PolicyRef = &'static dyn Policy;

/// Every policy that can be selected by name.
pub static POLICIES: &[PolicyRef] = &[&Greedy, &LockAware, &Random];

/// Looks a policy up by name, label, or alias (case-insensitive).
pub fn find(value: &str) -> Result<PolicyRef, String> {
    let value = value.trim();
    POLICIES
        .iter()
        .copied()
        .find(|p| {
            [p.name(), p.label()]
                .iter()
                .chain(p.aliases())
                .any(|n| n.eq_ignore_ascii_case(value))
        })
        .ok_or_else(|| {
            let names: Vec<&str> = POLICIES.iter().map(|p| p.name()).collect();
            format!("{} ({})", crate::i18n::msg().err_policy, names.join(", "))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::bot::Memory;
    use crate::mode::Mode;
    use crate::player::Player;

    #[test]
    fn finds_policies_by_name_and_alias() {
        assert_eq!(find("greedy").unwrap().name(), "greedy");
        assert_eq!(find("Kunci").unwrap().name(), "lock-aware");
        assert!(find("unknown").is_err());
    }

    /// New policies are checked automatically once they are registered.
    #[test]
    fn every_policy_has_unique_names_and_returns_a_legal_move() {
        let mut seen = Vec::new();
        let tile = |a, b| Tile::new(a, b).unwrap();
        let hands = [
            vec![tile(0, 1), tile(5, 5)],
            vec![tile(1, 1)],
            vec![tile(2, 2)],
            vec![tile(3, 3)],
        ];
        let board = Board::new();
        let moves = board.legal_moves(&hands[0]);
        for p in POLICIES {
            for name in [p.name()].iter().chain(p.aliases()) {
                let name = name.to_lowercase();
                assert!(!seen.contains(&name), "duplicate name: {name}");
                seen.push(name);
            }
            let view = View::new(
                Mode::Duo,
                board,
                Player::ME,
                &hands,
                [0; 7],
                0,
                Memory::default(),
            );
            let mut rng = Rng::new(1);
            let choice = p.choose(&view, &moves, &mut rng).expect("a move");
            assert!(
                moves.contains(&choice),
                "{} chose an illegal move",
                p.name()
            );
            assert!(p.choose(&view, &[], &mut rng).is_none());
        }
    }
}
