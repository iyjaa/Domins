//! The board and its two open ends.
//!
//! Only the two open numbers matter for the rules, so a [`Board`] stores those
//! and not the whole chain. A tile is placed on the [`Side::Left`] or
//! [`Side::Right`] end.
//!
//! ```
//! use domins::board::{Board, Side};
//! use domins::tile::Tile;
//!
//! let mut board = Board::new();
//! board.place(Tile::new(2, 5).unwrap(), Side::Left).unwrap();
//! assert_eq!(board.ends(), Some((2, 5)));
//!
//! board.place(Tile::new(5, 6).unwrap(), Side::Right).unwrap();
//! assert_eq!(board.ends(), Some((2, 6)));
//!
//! // 3-4 fits neither end, so the board stays as it was.
//! assert!(board.legal_sides(Tile::new(3, 4).unwrap()).is_empty());
//! ```
//!
//! [`Board`] knows nothing about opening rules. Use
//! [`GameState::legal_moves`](crate::state::GameState::legal_moves) when a rule
//! may restrict the first tile.

use crate::tile::Tile;
use std::fmt;

/// One of the two open ends of the board.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// The left end.
    Left,
    /// The right end.
    Right,
}

/// Why a tile could not be placed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaceError {
    /// The tile does not match that end.
    DoesNotFit,
}

impl fmt::Display for PlaceError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PlaceError::DoesNotFit => write!(f, "{}", crate::i18n::msg().err_tile_does_not_fit),
        }
    }
}

/// Board: stores only the numbers at the left and right ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Board {
    ends: Option<(u8, u8)>,
}

impl Board {
    /// Creates an empty board.
    pub fn new() -> Board {
        Board { ends: None }
    }

    /// The open numbers as `(left, right)`, or `None` while empty.
    pub fn ends(&self) -> Option<(u8, u8)> {
        self.ends
    }

    /// True before the first tile is played.
    pub fn is_empty(&self) -> bool {
        self.ends.is_none()
    }

    /// Sides where this tile can be placed.
    /// If both ends match, returns only Left (the result would be identical).
    pub fn legal_sides(&self, tile: Tile) -> Vec<Side> {
        match self.ends {
            None => vec![Side::Left],
            Some((l, r)) => {
                let mut sides = Vec::new();
                if tile.fits(l) {
                    sides.push(Side::Left);
                }
                if l != r && tile.fits(r) {
                    sides.push(Side::Right);
                }
                sides
            }
        }
    }

    /// All legal moves for the tiles in a hand.
    pub fn legal_moves(&self, hand: &[Tile]) -> Vec<(Tile, Side)> {
        let mut moves = Vec::new();
        for &tile in hand {
            for side in self.legal_sides(tile) {
                moves.push((tile, side));
            }
        }
        moves
    }

    /// Places a tile. If it does not fit, the board remains unchanged.
    pub fn place(&mut self, tile: Tile, side: Side) -> Result<(), PlaceError> {
        match self.ends {
            None => {
                self.ends = Some((tile.low(), tile.high()));
                Ok(())
            }
            Some((l, r)) => match side {
                Side::Left => {
                    let new_end = tile.other_side(l).ok_or(PlaceError::DoesNotFit)?;
                    self.ends = Some((new_end, r));
                    Ok(())
                }
                Side::Right => {
                    let new_end = tile.other_side(r).ok_or(PlaceError::DoesNotFit)?;
                    self.ends = Some((l, new_end));
                    Ok(())
                }
            },
        }
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.ends {
            None => write!(f, "{}", crate::i18n::msg().empty_board),
            Some((l, r)) => write!(f, "[{} | {}]", l, r),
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
    fn first_tile_sets_board_ends() {
        let mut b = Board::new();
        assert!(b.is_empty());
        b.place(t(3, 5), Side::Left).unwrap();
        assert_eq!(b.ends(), Some((3, 5)));
    }

    #[test]
    fn places_tiles_on_both_sides() {
        let mut b = Board::new();
        b.place(t(3, 5), Side::Left).unwrap();
        b.place(t(5, 6), Side::Right).unwrap();
        assert_eq!(b.ends(), Some((3, 6)));
        b.place(t(3, 3), Side::Left).unwrap();
        assert_eq!(b.ends(), Some((3, 6)));
    }

    #[test]
    fn rejects_nonmatching_tile_without_changing_board() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap();
        let original_board = b;
        assert_eq!(b.place(t(2, 4), Side::Left), Err(PlaceError::DoesNotFit));
        assert_eq!(b, original_board);
    }

    #[test]
    fn legal_sides() {
        let mut b = Board::new();
        assert_eq!(b.legal_sides(t(1, 2)), vec![Side::Left]);
        b.place(t(3, 6), Side::Left).unwrap();
        assert_eq!(b.legal_sides(t(3, 6)), vec![Side::Left, Side::Right]);
        assert_eq!(b.legal_sides(t(3, 1)), vec![Side::Left]);
        assert!(b.legal_sides(t(1, 2)).is_empty());
    }

    #[test]
    fn matching_ends_allow_only_one_side() {
        let mut b = Board::new();
        b.place(t(3, 3), Side::Left).unwrap();
        assert_eq!(b.legal_sides(t(3, 5)), vec![Side::Left]);
    }

    #[test]
    fn legal_moves_from_hand() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap();
        let hand = [t(3, 5), t(6, 6), t(1, 2)];
        let moves = b.legal_moves(&hand);
        assert_eq!(moves, vec![(t(3, 5), Side::Left), (t(6, 6), Side::Right)]);
    }
}
