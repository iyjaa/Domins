//! What the history reveals about hidden tiles.
//!
//! Passing reveals something: the player has neither open number. [`Knowledge`]
//! collects this from the history, together with which tiles are still unseen
//! and how many tiles each player holds.
//!
//! ```
//! use domins::board::Side;
//! use domins::knowledge::Knowledge;
//! use domins::moves::Action;
//! use domins::player::Player;
//! use domins::state::GameState;
//! use domins::tile::Tile;
//!
//! fn main() -> Result<(), String> {
//!     let hand: Vec<Tile> = ["00", "12", "34", "56", "11", "22", "33"]
//!         .iter()
//!         .map(|text| text.parse())
//!         .collect::<Result<_, _>>()?;
//!     let mut state = GameState::new(&hand, Player::ME)?;
//!     state.apply(Action::Play(hand[1], Side::Left))?; // Ends: 1 and 2.
//!     state.apply(Action::Pass)?; // P2 passes.
//!
//!     let p2 = Player::ME.next();
//!     let known = Knowledge::from_state(&state);
//!     assert!(known.lacks_number(p2, 1) && known.lacks_number(p2, 2));
//!     assert!(!known.can_hold(p2, Tile::new(2, 6).unwrap()));
//!     assert_eq!(known.remaining(p2), 7);
//!     Ok(())
//! }
//! ```

use crate::board::Board;
use crate::moves::Action;
use crate::player::{PLAYER_COUNT, Player};
use crate::state::{GameState, HAND_SIZE};
use crate::tile::{MAX_PIP, Tile};

const N: usize = PLAYER_COUNT as usize;

/// Represents a number as a bit (number 3 -> bit 3).
fn bit(n: u8) -> u8 {
    if n <= MAX_PIP { 1 << n } else { 0 }
}

/// What the engine knows about other players' tiles.
#[derive(Clone, Debug)]
pub struct Knowledge {
    /// Tiles each player certainly does not hold (from passes on an empty board).
    banned: [Vec<Tile>; N],
    /// Numbers each player certainly does not have (from passes).
    lacks: [u8; N],
    /// Number of tiles each player still holds.
    remaining: [usize; N],
    /// Tiles not in your hand that have not been played.
    unseen: Vec<Tile>,
}

impl Knowledge {
    /// Derives the knowledge from a round.
    pub fn from_state(state: &GameState) -> Knowledge {
        let mut lacks = [0u8; N];
        let mut banned: [Vec<Tile>; N] = Default::default();
        let mut board = Board::new();

        for m in state.history() {
            match m.action {
                Action::Play(tile, side) => {
                    // History contains only validated moves.
                    let _ = board.place(tile, side);
                }
                Action::Pass => match board.ends() {
                    Some((l, r)) => lacks[m.player.index()] |= bit(l) | bit(r),
                    // A pass on an empty board means the player lacks the tile
                    // required by the opening rule (a double or 0-0).
                    None => banned[m.player.index()].extend(state.rule().excluded_by_pass()),
                },
            }
        }

        let mut remaining = [HAND_SIZE; N];
        for p in Player::all() {
            remaining[p.index()] = HAND_SIZE.saturating_sub(state.tiles_played_by(p));
        }

        let mine = state.my_hand();
        let unseen: Vec<Tile> = Tile::all()
            .into_iter()
            .filter(|t| !mine.contains(t) && !state.is_played(*t))
            .collect();

        Knowledge {
            lacks,
            remaining,
            unseen,
            banned,
        }
    }

    /// Unseen tiles containing number n.
    pub fn unseen_with(&self, n: u8) -> Vec<Tile> {
        self.unseen.iter().copied().filter(|t| t.fits(n)).collect()
    }

    /// Tiles left in the hand of `player`.
    pub fn remaining(&self, player: Player) -> usize {
        self.remaining[player.index()]
    }

    /// Tiles that are neither played nor yours.
    pub fn unseen(&self) -> &[Tile] {
        &self.unseen
    }

    /// Whether this player certainly lacks number n.
    pub fn lacks_number(&self, player: Player, n: u8) -> bool {
        self.lacks[player.index()] & bit(n) != 0
    }

    /// Numbers this player certainly lacks, for display.
    pub fn lacking_numbers(&self, player: Player) -> Vec<u8> {
        (0..=MAX_PIP)
            .filter(|&n| self.lacks_number(player, n))
            .collect()
    }

    /// Could this other player hold this tile?
    /// Always false for yourself (use `state.my_hand()` instead).
    pub fn can_hold(&self, player: Player, tile: Tile) -> bool {
        player != Player::ME
            && self.unseen.contains(&tile)
            && !self.lacks_number(player, tile.low())
            && !self.lacks_number(player, tile.high())
            && !self.banned[player.index()].contains(&tile)
    }

    /// All unseen tiles this player could still hold.
    pub fn possible_tiles(&self, player: Player) -> Vec<Tile> {
        self.unseen
            .iter()
            .copied()
            .filter(|&t| self.can_hold(player, t))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Side;
    use crate::rules::OpeningRule;
    #[test]
    fn pass_on_empty_board_excludes_doubles() {
        let mut g = GameState::new(&sample_hand(), p(1))
            .unwrap()
            .with_rule(OpeningRule::MustPlayDouble);
        g.apply(Action::Pass).unwrap(); // P1 has no double.
        let k = Knowledge::from_state(&g);
        assert!(!k.can_hold(p(1), t(5, 5)));
        assert!(k.can_hold(p(1), t(0, 5)));
        assert!(k.can_hold(p(2), t(5, 5)));
    }

    #[test]
    fn unseen_tiles_by_number() {
        let g = GameState::new(&sample_hand(), Player::ME).unwrap();
        let k = Knowledge::from_state(&g);
        // Seven tiles contain 6. You hold 5-6 and 6-6, so five remain unseen.
        assert_eq!(k.unseen_with(6).len(), 5);
        assert!(k.unseen_with(6).iter().all(|t| t.fits(6)));
        assert!(k.unseen_with(7).is_empty());
    }

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    fn p(n: u8) -> Player {
        Player::all()[n as usize]
    }

    fn sample_hand() -> Vec<Tile> {
        vec![
            t(0, 1),
            t(1, 1),
            t(2, 3),
            t(3, 3),
            t(4, 5),
            t(5, 6),
            t(6, 6),
        ]
    }

    #[test]
    fn initial_state() {
        let g = GameState::new(&sample_hand(), Player::ME).unwrap();
        let k = Knowledge::from_state(&g);
        assert_eq!(k.unseen().len(), 21);
        for n in 0..4 {
            assert_eq!(k.remaining(p(n)), 7);
        }
        assert_eq!(k.possible_tiles(p(1)).len(), 21);
        assert!(k.possible_tiles(Player::ME).is_empty());
        assert!(k.lacking_numbers(p(1)).is_empty());
    }

    #[test]
    fn pass_provides_information() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap(); // Ends: 6 | 6.
        g.apply(Action::Pass).unwrap(); // P1 passes.
        let k = Knowledge::from_state(&g);

        assert_eq!(k.lacking_numbers(p(1)), vec![6]);
        assert!(!k.can_hold(p(1), t(0, 6)));
        assert!(k.can_hold(p(1), t(0, 2)));
        assert!(!k.can_hold(p(1), t(6, 6))); // Already played.
        assert_eq!(k.possible_tiles(p(1)).len(), 16);
        // P2 and P3 have not passed, so they may still have a 6.
        assert!(k.can_hold(p(2), t(0, 6)));
    }

    #[test]
    fn tile_counts_remain_consistent() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        g.apply(Action::Play(t(4, 6), Side::Left)).unwrap(); // P1.
        let k = Knowledge::from_state(&g);

        assert_eq!(k.remaining(p(1)), 6);
        let total_others = k.remaining(p(1)) + k.remaining(p(2)) + k.remaining(p(3));
        assert_eq!(total_others, k.unseen().len());
    }
}
