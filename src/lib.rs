pub mod analyzing;
pub mod cli;
pub mod engines;
pub mod front;
pub mod i18n;
pub mod plays;

// Modules remain available through the legacy paths, such as domins::tile::Tile.
pub use analyzing::{endgame, explain, hand_score, knowledge, live_chance};
pub use engines::{bot, engine, policy, rng, sim, versus};
pub use front::{color, display, flow, input, result, round, simulation};
pub use plays::{board, mode, moves, player, rules, state, tile};
