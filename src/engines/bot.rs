//! What a player can know, used by policies.
//!
//! [`View`] is everything a [`Policy`](crate::policy::Policy) may look at when it
//! chooses a move. It never exposes another player's tiles.
//!
//! | Item | Meaning |
//! |---|---|
//! | `mode`, `board`, `me` | Solo or duo, the open ends, and the seat choosing. |
//! | [`View::own_hand`] | The tiles of that seat. |
//! | [`View::hand_size`] | How many tiles any seat holds. |
//! | `played_count[n]` | Played tiles that contain number `n` (7 exist). |
//! | `played_pips` | Pips of all played tiles. |
//! | `memory` | Numbers each player has opened or passed on. |
//!
//! [`Memory`] stores numbers as bits. To test whether a player passed on `n`:
//!
//! ```
//! use domins::bot::Memory;
//! use domins::player::Player;
//!
//! let memory = Memory::default();
//! let passed_on_3 = memory.passed(Player::ME) & (1 << 3) != 0;
//! assert!(!passed_on_3);
//! ```

use crate::board::Board;
use crate::mode::Mode;
use crate::moves::Action;
use crate::player::Player;
use crate::state::GameState;
use crate::tile::Tile;

/// Public information remembered from earlier turns, one bit per number.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Memory {
    /// Numbers each player has put on an end of the board.
    pub(crate) led: [u8; 4],
    /// Numbers each player passed on.
    pub(crate) lack: [u8; 4],
}

impl Memory {
    /// Numbers `player` has put on an end, one bit per number.
    pub fn opened(&self, player: Player) -> u8 {
        self.led[player.index()]
    }

    /// Numbers `player` has passed on, one bit per number.
    pub fn passed(&self, player: Player) -> u8 {
        self.lack[player.index()]
    }

    /// Records a played tile: the board just before and just after it.
    pub fn note_play(&mut self, player: Player, before: Board, after: Board) {
        if let Some((l, r)) = after.ends() {
            for end in [l, r] {
                if before.ends().is_none_or(|(a, b)| end != a && end != b) {
                    self.led[player.index()] |= 1 << end;
                }
            }
        }
    }

    /// Records a pass, which shows that `player` has neither number on the ends.
    pub fn note_pass(&mut self, player: Player, board: Board) {
        if let Some((l, r)) = board.ends() {
            self.lack[player.index()] |= (1 << l) | (1 << r);
        }
    }

    /// Rebuilds the memory by replaying the history of a round.
    pub fn from_state(state: &GameState) -> Memory {
        let mut memory = Memory::default();
        let mut board = Board::new();
        for m in state.history() {
            match m.action {
                Action::Play(tile, side) => {
                    let before = board;
                    // History contains only validated moves.
                    let _ = board.place(tile, side);
                    memory.note_play(m.player, before, board);
                }
                Action::Pass => memory.note_pass(m.player, board),
            }
        }
        memory
    }
}

/// Information available to a player when choosing a move.
/// Other players' hands are hidden; only their tile counts are visible.
pub struct View<'a> {
    /// Solo or duo.
    pub mode: Mode,
    /// Current board.
    pub board: Board,
    /// The player who is choosing.
    pub me: Player,
    /// Private so that a policy cannot peek at other players' tiles.
    hands: &'a [Vec<Tile>; 4],
    /// Number of played tiles containing each number.
    pub played_count: [u8; 7],
    /// Total pips of all tiles played so far.
    pub played_pips: u32,
    /// What everyone has shown through plays and passes.
    pub memory: Memory,
}

impl<'a> View<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        mode: Mode,
        board: Board,
        me: Player,
        hands: &'a [Vec<Tile>; 4],
        played_count: [u8; 7],
        played_pips: u32,
        memory: Memory,
    ) -> View<'a> {
        View {
            mode,
            board,
            me,
            hands,
            played_count,
            played_pips,
            memory,
        }
    }

    /// Tiles of the player who is choosing.
    pub fn own_hand(&self) -> &[Tile] {
        &self.hands[self.me.index()]
    }

    /// How many tiles a player holds (public information).
    pub fn hand_size(&self, player: Player) -> usize {
        self.hands[player.index()].len()
    }
}

/// Records a played tile.
pub fn note_played(count: &mut [u8; 7], pips: &mut u32, tile: Tile) {
    count[tile.low() as usize] += 1;
    if !tile.is_double() {
        count[tile.high() as usize] += 1;
    }
    *pips += tile.pips() as u32;
}

/// Summary of tiles played in a game.
pub fn played_summary(state: &GameState) -> ([u8; 7], u32) {
    let mut count = [0u8; 7];
    let mut pips = 0u32;
    for m in state.history() {
        if let Some(tile) = m.tile() {
            note_played(&mut count, &mut pips, tile);
        }
    }
    (count, pips)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    #[test]
    fn tracks_played_tiles() {
        let mut count = [0u8; 7];
        let mut pips = 0u32;
        note_played(&mut count, &mut pips, t(4, 4));
        note_played(&mut count, &mut pips, t(0, 4));
        assert_eq!(count, [1, 0, 0, 0, 2, 0, 0]);
        assert_eq!(pips, 12);
    }
}
