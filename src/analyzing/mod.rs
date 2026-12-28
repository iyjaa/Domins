//! Infers game states and calculates chances.
/// Verdict for a blocked board.
pub mod endgame;
pub mod explain;
/// Win chance of a dealt hand.
pub mod hand_score;
/// What the history reveals about hidden tiles.
pub mod knowledge;
/// Win chance during a round.
pub mod live_chance;
