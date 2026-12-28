//! Game-flow rules shared by the line interface and the full-screen one.

use crate::board::Side;
use crate::endgame::Verdict;
use crate::engine::Advice;
use crate::i18n::{self, fill};
use crate::input::Command;
use crate::knowledge::Knowledge;
use crate::mode::Mode;
use crate::moves::Action;
use crate::player::Player;
use crate::round::advice_to_action;
use crate::rules::OpeningRule;
use crate::state::GameState;
use crate::tile::Tile;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Good,
    Even,
    Bad,
}

/// How the opening player of a round is decided.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Opener {
    Known(Player),
    /// Ask, and accept only one of these players.
    Ask(Vec<Player>),
}

/// `chosen` is the `--first` option, which applies to the first round only.
/// When a double must open, only the previous winners may do so.
pub fn opener(
    rule: OpeningRule,
    hand: &[Tile],
    round: u32,
    chosen: Option<Player>,
    winners: &[Player],
) -> Opener {
    match rule {
        OpeningRule::MustPlay(t) if hand.contains(&t) => return Opener::Known(Player::ME),
        OpeningRule::MustPlayDouble if !winners.is_empty() => {
            return match winners {
                [only] => Opener::Known(*only),
                _ => Opener::Ask(winners.to_vec()),
            };
        }
        _ => {}
    }
    match chosen {
        Some(p) if round == 1 => Opener::Known(p),
        _ => Opener::Ask(Player::all().to_vec()),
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

/// Something to show; each interface renders it its own way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Info {
    Unseen,
    UnseenNumber(u8),
    Status,
    Help,
}

/// What an interface has to do for a command.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Apply(Action),
    AskSide(Tile),
    Undo,
    Show(Info),
    Quit,
}

/// Decides what a command means. `advise` is only called for a recommendation
/// on your own turn.
pub fn interpret(
    state: &GameState,
    command: Command,
    advise: impl FnOnce(&GameState) -> Result<Advice, String>,
) -> Result<Step, String> {
    Ok(match command {
        Command::Play(tile, side) => match resolve_play(state, tile, side) {
            Some(action) => Step::Apply(action),
            None => Step::AskSide(tile),
        },
        Command::Pass => Step::Apply(Action::Pass),
        Command::Recommend => {
            if state.current_player() != Player::ME {
                return Err(i18n::msg().recommend_only_on_turn.to_string());
            }
            match advice_to_action(&advise(state)?) {
                Some(action) => Step::Apply(action),
                None => return Err(i18n::msg().no_recommendation.to_string()),
            }
        }
        Command::Undo => Step::Undo,
        Command::Unseen => Step::Show(Info::Unseen),
        Command::UnseenNumber(n) => Step::Show(Info::UnseenNumber(n)),
        Command::Status => Step::Show(Info::Status),
        Command::Help => Step::Show(Info::Help),
        Command::Quit => Step::Quit,
    })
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

/// Who can have won a blocked round when the tiles were not entered.
/// Empty means it cannot be told.
pub fn possible_winners(verdict: Verdict, mode: Mode) -> Vec<Player> {
    let mine = match verdict {
        Verdict::SureWin => true,
        Verdict::SureLoss => false,
        _ => return Vec::new(),
    };
    Player::all()
        .into_iter()
        .filter(|&p| mode.allies(Player::ME, p) == mine)
        .collect()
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
    fn a_certain_result_limits_who_can_have_won() {
        let [me, p2, p3, p4] = Player::all();
        assert_eq!(possible_winners(Verdict::SureWin, Mode::Solo), vec![me]);
        assert_eq!(possible_winners(Verdict::SureWin, Mode::Duo), vec![me, p3]);
        assert_eq!(possible_winners(Verdict::SureLoss, Mode::Duo), vec![p2, p4]);
        assert!(possible_winners(Verdict::Unknown, Mode::Duo).is_empty());
    }

    #[test]
    fn holder_of_the_opening_tile_moves_first() {
        let blank = Tile::new(0, 0).unwrap();
        let rule = OpeningRule::MustPlay(blank);
        assert_eq!(
            opener(rule, &[blank], 1, None, &[]),
            Opener::Known(Player::ME)
        );
    }

    #[test]
    fn first_option_applies_to_the_first_round_only() {
        let p2 = Player::all()[1];
        let free = OpeningRule::Free;
        assert_eq!(opener(free, &[], 1, Some(p2), &[]), Opener::Known(p2));
        assert_eq!(
            opener(free, &[], 2, Some(p2), &[]),
            Opener::Ask(Player::all().to_vec())
        );
    }

    #[test]
    fn only_a_previous_winner_opens_with_a_double() {
        let [_, p2, p3, p4] = Player::all();
        let rule = OpeningRule::MustPlayDouble;
        assert_eq!(opener(rule, &[], 2, Some(p2), &[p3]), Opener::Known(p3));
        assert_eq!(
            opener(rule, &[], 2, None, &[p2, p4]),
            Opener::Ask(vec![p2, p4])
        );
    }
}
