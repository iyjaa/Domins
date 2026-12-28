//! Data and rules for the domino game.
/// The board and its two open ends.
pub mod board;
/// Solo and duo, and how a round is won.
pub mod mode;
/// Actions and move history.
pub mod moves;
/// Seats at the table.
pub mod player;
/// Game variants and opening rules.
pub mod rules;
/// State of a round and move validation.
pub mod state;
/// Domino tiles.
pub mod tile;
