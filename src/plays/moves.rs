//! Actions and move history.
//!
//! An [`Action`] is what a player wants to do. A [`Move`] is that action recorded
//! together with the player, as kept in
//! [`GameState::history`](crate::state::GameState::history).
//!
//! ```
//! use domins::board::Side;
//! use domins::moves::Move;
//! use domins::player::Player;
//! use domins::tile::Tile;
//!
//! let tile = Tile::new(1, 4).unwrap();
//! let played = Move::play(Player::ME, tile, Side::Left);
//! assert_eq!(played.tile(), Some(tile));
//!
//! let passed = Move::pass(Player::ME.next());
//! assert!(passed.is_pass());
//! ```

use crate::board::Side;
use crate::mode::Mode;
use crate::player::Player;
use crate::tile::Tile;
use std::fmt;

/// What a player does on their turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Place a tile on one end.
    Play(Tile, Side),
    /// Skip the turn: no legal tile.
    Pass,
}

/// One history entry: who did what.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    /// Who acted.
    pub player: Player,
    /// What they did.
    pub action: Action,
}

impl Move {
    /// A move that places a tile.
    pub fn play(player: Player, tile: Tile, side: Side) -> Move {
        Move {
            player,
            action: Action::Play(tile, side),
        }
    }

    /// A move that passes.
    pub fn pass(player: Player) -> Move {
        Move {
            player,
            action: Action::Pass,
        }
    }

    /// The tile played, or `None` for a pass.
    pub fn tile(&self) -> Option<Tile> {
        match self.action {
            Action::Play(tile, _) => Some(tile),
            Action::Pass => None,
        }
    }

    /// True if the move was a pass.
    pub fn is_pass(&self) -> bool {
        self.action == Action::Pass
    }

    fn text(&self, who: &str) -> String {
        match self.action {
            Action::Play(tile, side) => {
                let side_name = match side {
                    Side::Left => crate::i18n::msg().side_left,
                    Side::Right => crate::i18n::msg().side_right,
                };
                crate::i18n::fill(
                    crate::i18n::msg().move_played,
                    &[who, &tile.to_string(), side_name],
                )
            }
            Action::Pass => crate::i18n::fill(crate::i18n::msg().move_passed, &[who]),
        }
    }

    /// Sentence using the player name for the current mode (partner appears only in duo).
    pub fn describe(&self, mode: Mode) -> String {
        self.text(&mode.label(self.player))
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.text(&self.player.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    fn p(n: usize) -> Player {
        Player::all()[n]
    }

    #[test]
    fn formats_play_move() {
        let m = Move::play(p(1), t(3, 5), Side::Left);
        assert_eq!(m.to_string(), "P2 mengeluarkan 3-5 (kiri)");
    }

    #[test]
    fn formats_pass_move() {
        let m = Move::pass(p(2));
        assert_eq!(m.to_string(), "P3 melewati giliran");
    }

    #[test]
    fn pass_has_no_tile() {
        let m = Move::pass(Player::ME);
        assert!(m.is_pass());
        assert_eq!(m.tile(), None);
    }

    #[test]
    fn player_label_depends_on_mode() {
        let m = Move::pass(p(2));
        assert_eq!(m.describe(Mode::Duo), "P3 (teman) melewati giliran");
        assert_eq!(m.describe(Mode::Solo), "P3 melewati giliran");
    }
}
