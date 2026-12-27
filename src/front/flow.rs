//! Game-flow rules shared by the line interface and the full-screen one.

use crate::board::Side;
use crate::endgame::Verdict;
use crate::i18n::{self, fill};
use crate::knowledge::Knowledge;
use crate::mode::Mode;
use crate::moves::Action;
use crate::player::Player;
use crate::rules::OpeningRule;
use crate::state::GameState;
use crate::tile::Tile;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Good,
    Even,
    Bad,
}

/// The first player, when it is already known. `None` means ask.
pub fn known_first(rule: OpeningRule, hand: &[Tile], chosen: Option<Player>) -> Option<Player> {
    match rule {
        OpeningRule::MustPlay(t) if hand.contains(&t) => Some(Player::ME),
        _ => chosen,
    }
}

/// Turns a typed tile into an action. `None` means the side must be asked.
pub fn resolve_play(state: &GameState, tile: Tile, side: Option<Side>) -> Option<Action> {
    let sides = state.board().legal_sides(tile);
    let side = match side {
        Some(s) => s,
        None if sides.len() == 2 => return None,
        // No legal side: let the state return the error message.
        None => sides.first().copied().unwrap_or(Side::Left),
    };
    Some(Action::Play(tile, side))
}

/// Compares a win chance with an even one.
pub fn chance_tone(value: f64, error: f64, mode: Mode) -> Tone {
    let even = if mode == Mode::Duo { 0.5 } else { 0.25 };
    if value > even + 2.0 * error {
        Tone::Good
    } else if value < even - 2.0 * error {
        Tone::Bad
    } else {
        Tone::Even
    }
}

/// Message for the estimated result of a blocked board.
pub fn verdict_message(verdict: Verdict) -> (Tone, String) {
    let m = i18n::msg();
    match verdict {
        Verdict::SureWin => (Tone::Good, m.result_sure_win.to_string()),
        Verdict::SureLoss => (Tone::Bad, m.result_sure_loss.to_string()),
        Verdict::Chance(c) => (
            Tone::Even,
            fill(m.result_chance, &[&format!("{:.0}", c * 100.0)]),
        ),
        Verdict::Unknown => (Tone::Bad, m.result_unknown.to_string()),
    }
}

/// The next opponent after `after` whose remaining tiles must be asked.
pub fn next_to_ask(k: &Knowledge, after: Player) -> Option<Player> {
    Player::all()
        .into_iter()
        .find(|&p| p.index() > after.index() && k.remaining(p) > 0)
}

pub fn my_pips(state: &GameState) -> u32 {
    state.my_hand().iter().map(|t| u32::from(t.pips())).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chance_is_compared_with_an_even_one() {
        assert_eq!(chance_tone(0.6, 0.02, Mode::Duo), Tone::Good);
        assert_eq!(chance_tone(0.4, 0.02, Mode::Duo), Tone::Bad);
        assert_eq!(chance_tone(0.26, 0.02, Mode::Solo), Tone::Even);
    }

    #[test]
    fn holder_of_the_opening_tile_moves_first() {
        let double_blank = Tile::new(0, 0).unwrap();
        let rule = OpeningRule::MustPlay(double_blank);
        assert_eq!(known_first(rule, &[double_blank], None), Some(Player::ME));
        assert_eq!(known_first(rule, &[], None), None);
    }
}
