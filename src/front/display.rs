use crate::board::Side;
use crate::color::{bold, chance_style, cyan, error, green, paint, yellow};
use crate::engine::{Advice, Engine};
use crate::front::POLICY;
use crate::hand_score;
use crate::i18n;
use crate::knowledge::Knowledge;
use crate::live_chance;
use crate::mode::Mode;
use crate::moves::Move;
use crate::player::Player;
use crate::rng::time_seed;
use crate::rules::OpeningRule;
use crate::state::GameState;
use crate::tile::Tile;

pub fn print_help() {
    let m = i18n::msg();
    println!("{}", bold(m.help_title));
    println!("  3-4       {}", m.help_play_tile);
    println!("  3-4 {}    {}", m.help_side_key, m.help_play_side);
    println!("  r         {}", m.help_recommend);
    println!("  p         {}", m.help_pass);
    println!("  u         {}", m.help_undo);
    println!("  s         {}", m.help_status);
    println!("  b         {}", m.help_unseen);
    println!("  3b        {}", m.help_unseen_number);
    println!("  q         {}", m.help_quit);
}

pub fn join<T: ToString>(items: &[T], sep: &str) -> String {
    items
        .iter()
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(sep)
}

pub fn side_name(side: Side) -> &'static str {
    match side {
        Side::Left => i18n::msg().side_left,
        Side::Right => i18n::msg().side_right,
    }
}

pub fn show_board(state: &GameState) {
    let text = i18n::fill(
        i18n::msg().board_hand,
        &[
            &state.board().to_string(),
            &state.my_hand().len().to_string(),
        ],
    );
    println!("{}", cyan(&text));
    show_summary(state);
}

/// Your win chance from the current state, recalculated whenever a tile is played.
pub fn show_chance(state: &GameState, mode: Mode) {
    if state.is_over() {
        return;
    }
    match live_chance::current_chance(state, mode, POLICY, 1000, time_seed()) {
        Some(c) => {
            let style = chance_style(c.value, c.error, mode);
            let text = i18n::fill(
                i18n::msg().win_chance,
                &[&format!("{:.0}", c.value * 100.0)],
            );
            println!("{} (+-{:.0})", paint(style, &text), c.error * 100.0);
        }
        None => println!("{}", yellow(i18n::msg().chance_unavailable)),
    }
}

/// Number of unseen tiles for each number, always displayed.
pub fn show_summary(state: &GameState) {
    let k = Knowledge::from_state(state);
    let parts: Vec<String> = (0..=6u8)
        .map(|n| format!("{}:{}", n, k.unseen_with(n).len()))
        .collect();
    println!(
        "{}",
        cyan(&i18n::fill(
            i18n::msg().unseen_per_number,
            &[&parts.join(" ")]
        ))
    );
}

/// The "3b" command: any unplayed tile containing 3.
pub fn show_unseen_number(state: &GameState, n: u8) {
    let k = Knowledge::from_state(state);
    let tiles = k.unseen_with(n);
    if tiles.is_empty() {
        println!(
            "{}",
            cyan(&i18n::fill(
                i18n::msg().unseen_number_empty,
                &[&n.to_string()],
            ))
        );
    } else {
        println!(
            "{}",
            cyan(&i18n::fill(
                i18n::msg().unseen_number_list,
                &[&n.to_string(), &tiles.len().to_string(), &join(&tiles, " ")],
            ))
        );
    }
}

pub fn show_status(state: &GameState, mode: Mode) {
    println!(
        "{}",
        cyan(&format!("{}: {}", i18n::msg().board_label, state.board()))
    );
    println!(
        "{}",
        cyan(&i18n::fill(
            i18n::msg().hand_label,
            &[&join(&state.my_hand(), " ")],
        ))
    );
    show_summary(state);
    let k = Knowledge::from_state(state);
    for p in Player::all() {
        if p == Player::ME {
            continue;
        }
        let lacks = k.lacking_numbers(p);
        let info = if lacks.is_empty() {
            "-".to_string()
        } else {
            join(&lacks, ", ")
        };
        let line = i18n::fill(
            i18n::msg().player_status,
            &[&mode.label(p), &k.remaining(p).to_string(), &info],
        );
        println!("{}", cyan(&line));
    }
}

pub fn show_unseen(state: &GameState) {
    let k = Knowledge::from_state(state);
    let unseen = k.unseen();
    println!(
        "{}",
        cyan(&i18n::fill(
            i18n::msg().unseen_tiles,
            &[&unseen.len().to_string(), &join(unseen, " ")],
        ))
    );
    let doubles: Vec<Tile> = unseen.iter().copied().filter(|t| t.is_double()).collect();
    if !doubles.is_empty() {
        println!(
            "{}",
            cyan(&i18n::fill(
                i18n::msg().unseen_doubles,
                &[&join(&doubles, " ")],
            ))
        );
    }
}

/// Estimated win chance from the dealt hand.
pub fn show_hand_chance(hand: &[Tile], first: Player, mode: Mode, rule: OpeningRule) {
    match hand_score::hand_chance(hand, first, mode, rule, 2000, time_seed()) {
        Some(s) => {
            let style = chance_style(s.chance, s.error, mode);
            let text = i18n::fill(
                i18n::msg().win_chance,
                &[&format!("{:.0}", s.chance * 100.0)],
            );
            let detail = i18n::fill(
                i18n::msg().hand_chance_detail,
                &[
                    &format!("{:.0}", s.baseline * 100.0),
                    &format!("{:.0}", s.error * 100.0),
                ],
            );
            let verdict = if s.chance > s.baseline + 2.0 * s.error {
                i18n::msg().above_average
            } else if s.chance < s.baseline - 2.0 * s.error {
                i18n::msg().below_average
            } else {
                i18n::msg().around_average
            };
            println!(
                "{}",
                i18n::fill(
                    i18n::msg().hand_chance_line,
                    &[&paint(style, &text), &detail, verdict],
                )
            );
        }
        None => println!("{}", yellow(i18n::msg().hand_chance_unavailable)),
    }
}

/// Hint for your turn. Returns advice so 'r' can apply it.
pub fn show_my_turn_hint(state: &GameState, engine: &mut Engine) -> Option<Advice> {
    let advice = match engine.advise(state) {
        Ok(a) => a,
        Err(e) => {
            error(&e);
            return None;
        }
    };
    match &advice {
        Advice::MustPass => {
            let text = if state.board().is_empty() {
                i18n::fill(i18n::msg().must_pass_hint, &[&state.rule().describe()])
            } else {
                i18n::msg().no_matching_tile_hint.to_string()
            };
            println!("{}", yellow(&text));
        }
        Advice::OnlyMove(tile, side) => {
            let text = i18n::fill(
                i18n::msg().only_move_hint,
                &[&tile.to_string(), side_name(*side)],
            );
            println!("{}", yellow(&text));
        }
        Advice::Ranked { options, worlds } => {
            if crate::explain::enabled() {
                for line in crate::explain::lines(options, *worlds, |s| side_name(s).to_string()) {
                    println!("{}", cyan(&line));
                }
            }
            if let Some(best) = options.first() {
                let head = i18n::fill(
                    i18n::msg().recommendation_hint,
                    &[
                        &best.tile.to_string(),
                        side_name(best.side),
                        &format!("{:.0}", best.score * 100.0),
                    ],
                );
                println!("{}", paint("1;33", &head));
            }
            for (i, o) in options.iter().take(5).enumerate() {
                let close =
                    i > 0 && options[0].score - o.score <= options[0].std_error.hypot(o.std_error);
                let mark = if close { i18n::msg().near_equal } else { "" };
                let line = format!(
                    "  {} {:<5} {:>3.0}% {mark}",
                    o.tile,
                    side_name(o.side),
                    o.score * 100.0
                );
                println!("{}", yellow(&line));
            }
            let foot = i18n::fill(i18n::msg().recommendation_footer, &[&worlds.to_string()]);
            println!("{}", yellow(&foot));
        }
    }
    Some(advice)
}

pub fn report(result: Result<Move, String>, state: &GameState, mode: Mode) {
    match result {
        Ok(m) => {
            println!("{}", green(&format!("OK: {}", m.describe(mode))));
            show_board(state);
            show_chance(state, mode); // Add a new line.
        }
        Err(e) => error(&e),
    }
}
