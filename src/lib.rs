pub mod analyzing;
pub mod engines;
pub mod plays;
pub mod front;

// Modules remain available through the legacy paths, such as domins::tile::Tile.
pub use analyzing::{endgame, hand_score, knowledge, live_chance};
pub use engines::{bot, engine, rng, sim};
pub use plays::{board, mode, moves, player, rules, state, tile};
pub use front::{result, color, input, simulation, display, round};
