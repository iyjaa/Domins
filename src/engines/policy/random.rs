use super::Policy;
use crate::board::Side;
use crate::bot::View;
use crate::rng::Rng;
use crate::tile::Tile;

/// Plays any legal move with equal chance. A baseline for experiments.
#[derive(Debug)]
pub struct Random;

impl Policy for Random {
    fn name(&self) -> &'static str {
        "random"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["acak"]
    }

    fn choose(&self, _view: &View, moves: &[(Tile, Side)], rng: &mut Rng) -> Option<(Tile, Side)> {
        if moves.is_empty() {
            return None;
        }
        Some(moves[rng.below(moves.len())])
    }
}
