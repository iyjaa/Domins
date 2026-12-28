//! Domins is a terminal sandbox for researching gaple (Indonesian dominoes)
//! and experimenting with move policies.
//!
//! Most people want the command-line tool: `cargo install domins`.
//! The library exposes the same building blocks:
//!
//! - [`policy`]: the [`policy::Policy`] trait and the built-in strategies.
//! - [`versus`]: play two policies against each other on the same deals.
//! - [`sim`]: measure the recommendation engine over many rounds.
//! - [`state`]: the board, turns, and validation of moves.
//!
//! # Guides
//!
//! - [`guide::user`]: play, experiment, and write your own policy or rule.
//! - [`guide::contributor`]: how the code is organised and how to contribute.
//!
//! # Comparing two policies
//!
//! ```
//! use domins::mode::Mode;
//! use domins::policy::{Greedy, LockAware};
//! use domins::rules::OpeningRule;
//! use domins::versus::{self, VersusConfig};
//!
//! let result = versus::run(&VersusConfig {
//!     a: &LockAware,
//!     b: &Greedy,
//!     mode: Mode::Duo,
//!     rule: OpeningRule::Free,
//!     deals: 100,
//!     seed: 1,
//! });
//! assert!(result.a_score > 0.0 && result.a_score < 1.0);
//! ```

pub mod analyzing;
pub mod guide;
#[doc(hidden)]
pub mod cli;
pub mod engines;
#[doc(hidden)]
pub mod front;
#[doc(hidden)]
pub mod i18n;
pub mod plays;

// Modules remain available through the legacy paths, such as domins::tile::Tile.
pub use analyzing::{endgame, explain, hand_score, knowledge, live_chance};
pub use engines::{bot, engine, policy, rng, sim, versus};
#[doc(hidden)]
pub use front::{color, display, flow, input, result, round, simulation};
pub use plays::{board, mode, moves, player, rules, state, tile};
