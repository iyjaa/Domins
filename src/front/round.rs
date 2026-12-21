use crate::board::Side;
use crate::color::{error, green, yellow};
use crate::display::{
    print_help, report, show_board, show_chance, show_hand_chance, show_my_turn_hint, show_status,
    show_unseen, show_unseen_number,
};
use crate::engine::{Advice, Budget, Engine};
use crate::front::POLICY;
use crate::i18n::{self, fill};
use crate::input::{Command, ask_first, ask_hand, ask_side, ask_yes_no, parse_command, read_line};
use crate::mode::Mode;
use crate::moves::Action;
use crate::player::Player;
use crate::result::show_result;
use crate::rng::time_seed;
use crate::rules::{OpeningRule, Variant};
use crate::state::GameState;
use crate::tile::Tile;

/// Converts engine advice into an action that can be applied.
pub fn advice_to_action(advice: &Advice) -> Option<Action> {
    match advice {
        Advice::MustPass => Some(Action::Pass),
        Advice::OnlyMove(tile, side) => Some(Action::Play(*tile, *side)),
        Advice::Ranked { options, .. } => options.first().map(|o| Action::Play(o.tile, o.side)),
    }
}

pub fn setup_round(
    mode: Mode,
    variant: Variant,
    round: u32,
    last_winners: &[Player],
    first_arg: Option<Player>,
) -> Option<GameState> {
    let m = i18n::msg();
    let rule = variant.opening_rule(round);

    if matches!(rule, OpeningRule::Free) {
        println!("{}", yellow(&format!("{} {}", m.round_title, round)));
    } else {
        println!(
            "{}",
            yellow(&fill(
                m.round_title_line,
                &[m.round_title, &round.to_string(), &rule.describe()],
            ))
        );
    }

    let hand = ask_hand()?;

    let first = match rule {
        OpeningRule::MustPlay(t) if hand.contains(&t) => {
            println!(
                "{}",
                yellow(&fill(m.player_first_because_holds_tile, &[&t.to_string()],))
            );
            Player::ME
        }
        _ => {
            if matches!(rule, OpeningRule::MustPlayDouble) && !last_winners.is_empty() {
                let names: Vec<String> = last_winners.iter().map(|&p| mode.label(p)).collect();
                println!("{}", yellow(&fill(m.last_winners, &[&names.join(" & ")])));
            }
            match first_arg {
                Some(p) => p,
                None => ask_first(mode)?,
            }
        }
    };

    show_hand_chance(&hand, first, mode, rule);

    match GameState::new(&hand, first) {
        Ok(state) => Some(state.with_rule(rule)),
        Err(e) => {
            error(&e);
            None
        }
    }
}

pub fn handle_play(state: &mut GameState, tile: Tile, side: Option<Side>, mode: Mode) {
    let sides = state.board().legal_sides(tile);
    let chosen = match (side, sides.len()) {
        (Some(s), _) => s,
        (None, 2) => match ask_side(tile) {
            Some(s) => s,
            None => {
                println!("{}", yellow(&format!("{}.", i18n::msg().cancelled)));
                return;
            }
        },
        // One side: use it. No sides: let the state return the error message.
        _ => sides.first().copied().unwrap_or(Side::Left),
    };
    let result = state.apply(Action::Play(tile, chosen));
    report(result, state, mode);
}

/// Returns true to start a new round, false to stop.
pub fn play_round(mut state: GameState, mode: Mode) -> Option<Vec<Player>> {
    let mut engine = Engine::new(mode, Budget::default(), time_seed()).with_policy(POLICY);
    show_status(&state, mode);
    let mut hinted_at: Option<usize> = None;
    let mut cached: Option<Advice> = None;

    loop {
        if state.is_over() {
            println!("{}", green(i18n::msg().round_finished));
            let winners = show_result(&state, mode);
            return if ask_yes_no(i18n::msg().prompt_new_round) {
                Some(winners)
            } else {
                None
            };
        }

        let player = state.current_player();
        if player == Player::ME && hinted_at != Some(state.history().len()) {
            cached = show_my_turn_hint(&state, &mut engine);
            hinted_at = Some(state.history().len());
        }

        let prompt = fill(i18n::msg().prompt_turn, &[&mode.label(player)]);
        let line = match read_line(&prompt) {
            Some(l) => l,
            None => break None,
        };
        if line.is_empty() {
            continue;
        }

        match parse_command(&line) {
            Err(e) => error(&e),
            Ok(Command::Quit) => return None,
            Ok(Command::UnseenNumber(n)) => show_unseen_number(&state, n),
            Ok(Command::Help) => print_help(),
            Ok(Command::Status) => show_status(&state, mode),
            Ok(Command::Unseen) => show_unseen(&state),
            Ok(Command::Undo) => {
                match state.undo() {
                    Some(m) => {
                        println!(
                            "{}",
                            yellow(&fill(i18n::msg().undo_move, &[&m.describe(mode)],))
                        );
                        show_board(&state);
                        show_chance(&state, mode);
                    }
                    None => error(i18n::msg().no_undo),
                }
                hinted_at = None;
                cached = None;
            }
            Ok(Command::Recommend) => {
                if player != Player::ME {
                    error(i18n::msg().recommend_only_on_turn);
                } else {
                    let advice = match cached.take() {
                        Some(a) => Some(a),
                        None => match engine.advise(&state) {
                            Ok(a) => Some(a),
                            Err(e) => {
                                error(&e);
                                None
                            }
                        },
                    };
                    if let Some(a) = advice {
                        match advice_to_action(&a) {
                            Some(action) => {
                                let result = state.apply(action);
                                report(result, &state, mode);
                            }
                            None => error(i18n::msg().no_recommendation),
                        }
                    }
                }
            }
            Ok(Command::Pass) => {
                let result = state.apply(Action::Pass);
                report(result, &state, mode);
            }
            Ok(Command::Play(tile, side)) => handle_play(&mut state, tile, side, mode),
        }
    }
}
