//! State of a round and move validation.
//!
//! [`GameState`] is what you know about one round: your own seven tiles, who
//! opened, and every move so far. Other hands are never stored.
//!
//! Call [`GameState::apply`] for each move at the table. It rejects a move, and
//! leaves the state unchanged, when the move cannot happen: a tile that does not
//! fit or was already played, a tile that contradicts an earlier pass, or a pass
//! that leaves no possible way to deal the unseen tiles.
//!
//! ```
//! use domins::board::Side;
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
//!
//!     state.apply(Action::Play(hand[1], Side::Left))?; // You play 1-2.
//!     assert_eq!(state.board().ends(), Some((1, 2)));
//!     assert_eq!(state.current_player(), Player::ME.next());
//!
//!     // The same tile cannot be played twice.
//!     assert!(state.apply(Action::Play(hand[1], Side::Left)).is_err());
//!
//!     state.undo();
//!     assert!(state.history().is_empty());
//!     Ok(())
//! }
//! ```

use crate::board::{Board, Side};
use crate::moves::{Action, Move};
use crate::player::Player;
use crate::rules::OpeningRule;
use crate::tile::Tile;

/// Tiles each player is dealt.
pub const HAND_SIZE: usize = 7;

/// Primary record for one round. Only original data is stored
/// (initial hand, first player, history); everything else is derived.
#[derive(Clone, Debug)]
pub struct GameState {
    rule: OpeningRule,
    initial_hand: Vec<Tile>,
    first: Player,
    history: Vec<Move>,
    board: Board,
}

impl GameState {
    /// Starts a round from your seven tiles and the opening player.
    ///
    /// # Errors
    ///
    /// Fails unless `hand` holds seven different tiles.
    pub fn new(hand: &[Tile], first: Player) -> Result<GameState, String> {
        if hand.len() != HAND_SIZE {
            return Err(crate::i18n::fill(
                crate::i18n::msg().err_wrong_hand_size,
                &[&HAND_SIZE.to_string()],
            ));
        }
        for (i, tile) in hand.iter().enumerate() {
            if hand[..i].contains(tile) {
                return Err(crate::i18n::fill(
                    crate::i18n::msg().err_duplicate_tile,
                    &[&tile.to_string()],
                ));
            }
        }
        Ok(GameState {
            rule: OpeningRule::Free,
            initial_hand: hand.to_vec(),
            first,
            history: Vec::new(),
            board: Board::new(),
        })
    }

    /// Sets the opening rule (the first round requires 0-0, and so on).
    pub fn with_rule(mut self, rule: OpeningRule) -> GameState {
        self.rule = rule;
        self
    }

    /// The opening rule of this round.
    pub fn rule(&self) -> OpeningRule {
        self.rule
    }

    /// Legal moves from `hand`, including the opening rule.
    pub fn legal_moves(&self, hand: &[Tile]) -> Vec<(Tile, Side)> {
        let mut moves = self.board.legal_moves(hand);
        if self.board.is_empty() {
            moves.retain(|(tile, _)| self.rule.allows(*tile));
        }
        moves
    }

    /// The player who has played all their tiles, if any.
    pub fn emptied_by(&self) -> Option<Player> {
        Player::all()
            .into_iter()
            .find(|&p| self.tiles_played_by(p) == HAND_SIZE)
    }

    /// The board as it is now.
    pub fn board(&self) -> Board {
        self.board
    }

    /// All moves so far, oldest first.
    pub fn history(&self) -> &[Move] {
        &self.history
    }

    /// Turns always rotate; a pass also counts as a turn.
    pub fn current_player(&self) -> Player {
        let mut p = self.first;
        for _ in 0..self.history.len() {
            p = p.next();
        }
        p
    }

    /// Whether the tile is already on the board.
    pub fn is_played(&self, tile: Tile) -> bool {
        self.history.iter().any(|m| m.tile() == Some(tile))
    }

    /// Tiles in your hand that have not been played.
    pub fn my_hand(&self) -> Vec<Tile> {
        self.initial_hand
            .iter()
            .copied()
            .filter(|t| !self.is_played(*t))
            .collect()
    }

    /// How many tiles `player` has put down.
    pub fn tiles_played_by(&self, player: Player) -> usize {
        self.history
            .iter()
            .filter(|m| m.player == player && !m.is_pass())
            .count()
    }

    /// Ends when a player uses all 7 tiles or after 4 consecutive passes (blocked).
    pub fn is_over(&self) -> bool {
        let someone_out = Player::all()
            .iter()
            .any(|&p| self.tiles_played_by(p) == HAND_SIZE);
        let blocked =
            self.history.len() >= 4 && self.history.iter().rev().take(4).all(|m| m.is_pass());
        someone_out || blocked
    }

    /// Whether an earlier pass shows that `player` cannot hold `tile`.
    fn contradicts_pass(&self, player: Player, tile: Tile) -> bool {
        let mut board = Board::new();
        for m in &self.history {
            match m.action {
                Action::Play(t, side) => {
                    // History contains only validated moves.
                    let _ = board.place(t, side);
                }
                Action::Pass if m.player == player => {
                    let shown = match board.ends() {
                        Some((l, r)) => tile.fits(l) || tile.fits(r),
                        None => self.rule.excluded_by_pass().contains(&tile),
                    };
                    if shown {
                        return true;
                    }
                }
                Action::Pass => {}
            }
        }
        false
    }

    /// Whether the unseen tiles can still be split among the opponents so
    /// that each gets the right number and none contradicts a pass.
    /// By Hall's theorem, it is enough that every group of opponents has at
    /// least as many tiles open to it as it has to hold.
    fn can_be_dealt(&self) -> bool {
        let opponents: Vec<Player> = Player::all()
            .into_iter()
            .filter(|&p| p != Player::ME)
            .collect();
        // For each unseen tile, a bit per opponent who may hold it.
        let holders: Vec<u8> = Tile::all()
            .into_iter()
            .filter(|t| !self.initial_hand.contains(t) && !self.is_played(*t))
            .map(|t| {
                opponents
                    .iter()
                    .enumerate()
                    .filter(|&(_, &p)| !self.contradicts_pass(p, t))
                    .fold(0, |mask, (i, _)| mask | (1 << i))
            })
            .collect();
        (1u8..8).all(|group| {
            let needed: usize = opponents
                .iter()
                .enumerate()
                .filter(|&(i, _)| group & (1 << i) != 0)
                .map(|(_, &p)| HAND_SIZE.saturating_sub(self.tiles_played_by(p)))
                .sum();
            holders.iter().filter(|&&mask| mask & group != 0).count() >= needed
        })
    }

    /// Records a move for the current player.
    /// If invalid, returns a short message and leaves the state unchanged.
    pub fn apply(&mut self, action: Action) -> Result<Move, String> {
        if self.is_over() {
            return Err(crate::i18n::msg().err_game_over.to_string());
        }
        let player = self.current_player();

        match action {
            Action::Pass => {
                if player == Player::ME && !self.legal_moves(&self.my_hand()).is_empty() {
                    return Err(crate::i18n::msg().err_pass_with_legal_move.to_string());
                }
            }
            Action::Play(tile, side) => {
                if self.is_played(tile) {
                    return Err(crate::i18n::fill(
                        crate::i18n::msg().err_tile_played,
                        &[&tile.to_string()],
                    ));
                }
                let in_my_hand = self.initial_hand.contains(&tile);
                if player == Player::ME && !in_my_hand {
                    return Err(crate::i18n::fill(
                        crate::i18n::msg().err_tile_not_in_hand,
                        &[&tile.to_string()],
                    ));
                }
                if player != Player::ME && in_my_hand {
                    return Err(crate::i18n::fill(
                        crate::i18n::msg().err_tile_in_hand,
                        &[&tile.to_string()],
                    ));
                }
                if self.board.is_empty() && !self.rule.allows(tile) {
                    let message = match self.rule {
                        OpeningRule::MustPlay(required_tile) => crate::i18n::fill(
                            crate::i18n::msg().err_opening_tile_required,
                            &[&required_tile.to_string()],
                        ),
                        OpeningRule::MustPlayDouble => {
                            crate::i18n::msg().err_opening_rule_double.to_string()
                        }
                        OpeningRule::Free => {
                            crate::i18n::msg().err_invalid_opening_rule.to_string()
                        }
                    };
                    return Err(message);
                }
                if self.contradicts_pass(player, tile) {
                    return Err(crate::i18n::fill(
                        crate::i18n::msg().err_contradicts_pass,
                        &[&tile.to_string()],
                    ));
                }
                // If the tile does not fit, the board remains unchanged.
                self.board.place(tile, side).map_err(|e| e.to_string())?;
            }
        }

        let mv = Move { player, action };
        self.history.push(mv);
        if !self.can_be_dealt() {
            self.undo();
            return Err(crate::i18n::msg().err_impossible.to_string());
        }
        Ok(mv)
    }

    /// Undoes the last move by rebuilding the board from history.
    pub fn undo(&mut self) -> Option<Move> {
        let removed = self.history.pop()?;
        self.board = Self::rebuild_board(&self.history);
        Some(removed)
    }

    fn rebuild_board(history: &[Move]) -> Board {
        let mut board = Board::new();
        for m in history {
            if let Action::Play(tile, side) = m.action {
                // History contains only validated moves.
                let _ = board.place(tile, side);
            }
        }
        board
    }
}

/// A blocked round that can really happen: every tile with a 0 is played and
/// both ends show 0. You hold 1-1, 1-3, 1-4 and 2-2 (15 pips) when it ends.
#[cfg(test)]
pub(crate) fn blocked_game() -> GameState {
    let t = |a, b| Tile::new(a, b).unwrap();
    let hand = [
        t(0, 0),
        t(0, 3),
        t(5, 6),
        t(1, 1),
        t(1, 3),
        t(1, 4),
        t(2, 2),
    ];
    let mut g = GameState::new(&hand, Player::ME).unwrap();
    g.apply(Action::Play(t(0, 0), Side::Left)).unwrap();
    for (a, b) in [
        (0, 1),
        (1, 2),
        (0, 2),
        (0, 3),
        (3, 4),
        (0, 4),
        (0, 5),
        (5, 6),
        (0, 6),
    ] {
        g.apply(Action::Play(t(a, b), Side::Right)).unwrap();
    }
    for _ in 0..4 {
        g.apply(Action::Pass).unwrap();
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Side;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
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
    fn hand_must_contain_seven_unique_tiles() {
        assert!(GameState::new(&sample_hand()[..6], Player::ME).is_err());
        let mut duplicate_tiles = sample_hand();
        duplicate_tiles[1] = duplicate_tiles[0];
        assert!(GameState::new(&duplicate_tiles, Player::ME).is_err());
    }

    #[test]
    fn turns_rotate() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        assert_eq!(g.current_player(), Player::ME);
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        assert_eq!(g.current_player(), Player::all()[1]);
        g.apply(Action::Pass).unwrap();
        assert_eq!(g.current_player(), Player::all()[2]);
    }

    #[test]
    fn invalid_input_does_not_change_state() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        let history_before = g.history().len();
        assert!(g.apply(Action::Play(t(6, 6), Side::Left)).is_err()); // Already played.
        assert!(g.apply(Action::Play(t(5, 6), Side::Left)).is_err()); // In your hand.
        assert!(g.apply(Action::Play(t(2, 2), Side::Left)).is_err()); // Does not fit.
        assert_eq!(g.history().len(), history_before);
        assert_eq!(g.board().ends(), Some((6, 6)));
    }

    #[test]
    fn rejects_pass_when_a_legal_tile_is_available() {
        let mut g = GameState::new(&sample_hand(), Player::all()[1]).unwrap();
        g.apply(Action::Play(t(2, 2), Side::Left)).unwrap();
        g.apply(Action::Pass).unwrap();
        g.apply(Action::Pass).unwrap();
        assert_eq!(g.current_player(), Player::ME);
        assert!(g.apply(Action::Pass).is_err()); // You have 2-3.
    }

    #[test]
    fn rejects_tile_that_contradicts_an_earlier_pass() {
        let p1 = Player::all()[1];
        let mut g = GameState::new(&sample_hand(), p1).unwrap();
        g.apply(Action::Play(t(2, 2), Side::Left)).unwrap(); // P1 (index 1).
        g.apply(Action::Pass).unwrap(); // Index 2 has no 2.
        g.apply(Action::Play(t(2, 4), Side::Left)).unwrap(); // Ends: 4 | 2.
        g.apply(Action::Play(t(2, 3), Side::Right)).unwrap(); // Me.
        g.apply(Action::Play(t(3, 4), Side::Right)).unwrap(); // Index 1.
        let before = g.history().len();
        assert!(g.apply(Action::Play(t(2, 4), Side::Left)).is_err()); // Already played.
        assert!(g.apply(Action::Play(t(2, 5), Side::Left)).is_err()); // Passed on 2.
        assert_eq!(g.history().len(), before);
        assert!(g.apply(Action::Play(t(4, 6), Side::Left)).is_ok());
    }

    #[test]
    fn rejects_passes_that_no_deal_can_explain() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        g.apply(Action::Play(t(0, 1), Side::Left)).unwrap();
        g.apply(Action::Pass).unwrap();
        // Two players without a 0 or 1 would need 14 tiles; only 10 unseen fit.
        assert!(g.apply(Action::Pass).is_err());
        assert_eq!(g.history().len(), 2);
    }

    #[test]
    fn undo_restores_previous_state() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        assert!(g.undo().is_none());
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        g.apply(Action::Play(t(0, 6), Side::Left)).unwrap();
        assert_eq!(g.board().ends(), Some((0, 6)));
        let undone = g.undo().unwrap();
        assert_eq!(undone.player, Player::all()[1]);
        assert_eq!(g.board().ends(), Some((6, 6)));
        assert_eq!(g.current_player(), Player::all()[1]);
        assert!(!g.is_played(t(0, 6)));
    }

    #[test]
    fn hand_shrinks_after_playing() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        assert_eq!(g.my_hand().len(), 7);
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        assert_eq!(g.my_hand().len(), 6);
        assert!(!g.my_hand().contains(&t(6, 6)));
    }

    #[test]
    fn first_round_opening_rule() {
        let zero_zero = t(0, 0);
        let hand = vec![
            t(0, 0),
            t(0, 1),
            t(1, 1),
            t(2, 3),
            t(3, 3),
            t(4, 5),
            t(5, 6),
        ];
        let mut g = GameState::new(&hand, Player::ME)
            .unwrap()
            .with_rule(OpeningRule::MustPlay(zero_zero));
        assert_eq!(g.legal_moves(&g.my_hand()), vec![(zero_zero, Side::Left)]);
        assert!(g.apply(Action::Play(t(1, 1), Side::Left)).is_err());
        assert!(g.apply(Action::Pass).is_err()); // You have 0-0, so you cannot pass.
        assert!(g.apply(Action::Play(zero_zero, Side::Left)).is_ok());
    }

    #[test]
    fn must_pass_without_a_double_at_opening() {
        let hand = vec![
            t(0, 1),
            t(2, 3),
            t(4, 5),
            t(0, 2),
            t(1, 3),
            t(2, 4),
            t(3, 5),
        ];
        let mut g = GameState::new(&hand, Player::ME)
            .unwrap()
            .with_rule(OpeningRule::MustPlayDouble);
        assert!(g.legal_moves(&g.my_hand()).is_empty());
        assert!(g.apply(Action::Play(t(0, 1), Side::Left)).is_err()); // Not a double.
        assert!(g.apply(Action::Pass).is_ok());
        // The next player must also play a double while the board is empty.
        assert!(g.apply(Action::Play(t(2, 5), Side::Left)).is_err());
        assert!(g.apply(Action::Play(t(4, 4), Side::Left)).is_ok());
    }

    #[test]
    fn round_ends_when_blocked() {
        let mut g = blocked_game();
        assert!(g.is_over());
        assert!(g.apply(Action::Pass).is_err());
    }
}
