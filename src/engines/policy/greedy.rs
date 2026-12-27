use super::Policy;
use crate::board::Side;
use crate::bot::View;
use crate::rng::Rng;
use crate::tile::Tile;
use std::cmp::Ordering;

/// Plays the tile with the highest pip count, breaking ties randomly.
#[derive(Debug)]
pub struct Greedy;

impl Policy for Greedy {
    fn name(&self) -> &'static str {
        "greedy"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["biasa"]
    }

    fn choose(&self, _view: &View, moves: &[(Tile, Side)], rng: &mut Rng) -> Option<(Tile, Side)> {
        let (&first, rest) = moves.split_first()?;
        let mut best = first;
        let mut best_pips = first.0.pips();
        let mut ties = 1usize;
        for &m in rest {
            let pips = m.0.pips();
            match pips.cmp(&best_pips) {
                Ordering::Greater => {
                    best = m;
                    best_pips = pips;
                    ties = 1;
                }
                Ordering::Equal => {
                    // Reservoir sampling keeps every tied move equally likely.
                    ties += 1;
                    if rng.below(ties) == 0 {
                        best = m;
                    }
                }
                Ordering::Less => {}
            }
        }
        Some(best)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::bot::Memory;
    use crate::mode::Mode;
    use crate::player::Player;

    #[test]
    fn picks_highest_pip_tile() {
        let t = |a, b| Tile::new(a, b).unwrap();
        let hands = [vec![t(0, 1), t(5, 5)], vec![], vec![], vec![]];
        let view = View::new(
            Mode::Solo,
            Board::new(),
            Player::ME,
            &hands,
            [0; 7],
            0,
            Memory::default(),
        );
        let moves = [(t(0, 1), Side::Left), (t(5, 5), Side::Left)];
        assert_eq!(
            Greedy.choose(&view, &moves, &mut Rng::new(1)),
            Some((t(5, 5), Side::Left))
        );
    }
}
