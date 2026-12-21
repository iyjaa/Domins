use crate::color::{bold, cyan, error, green, red, yellow};
use crate::display::show_unseen;
use crate::endgame::{self, Verdict};
use crate::i18n::{self, fill};
use crate::input::{ask_yes_no, is_quit, parse_tiles, read_line};
use crate::knowledge::Knowledge;
use crate::mode::{Finish, Mode};
use crate::player::Player;
use crate::rng::time_seed;
use crate::state::GameState;

/// Parses one player's remaining tiles: a tile list or a pip total prefixed with t.
pub fn parse_remaining(line: &str, k: &Knowledge, expected: usize) -> Result<u32, String> {
    let lower = line.trim().to_lowercase();
    if let Some(rest) = lower.strip_prefix('t') {
        return rest
            .trim()
            .parse::<u32>()
            .map_err(|_| i18n::msg().err_remaining_pips_number.to_string());
    }
    let tiles = parse_tiles(line)?;
    if tiles.len() != expected {
        return Err(fill(
            i18n::msg().err_wrong_remaining_tile_count,
            &[&expected.to_string(), &tiles.len().to_string()],
        ));
    }
    let mut total = 0u32;
    for (i, t) in tiles.iter().enumerate() {
        if !k.unseen().contains(t) {
            return Err(fill(i18n::msg().err_tile_not_possible, &[&t.to_string()]));
        }
        if tiles[..i].contains(t) {
            return Err(fill(i18n::msg().err_duplicate_tile, &[&t.to_string()]));
        }
        total += t.pips() as u32;
    }
    Ok(total)
}

pub fn ask_remaining_pips(k: &Knowledge, p: Player, mode: Mode) -> Option<u32> {
    let n = k.remaining(p);
    loop {
        let prompt = fill(
            i18n::msg().prompt_remaining,
            &[&mode.label(p), &n.to_string()],
        );
        let line = read_line(&prompt)?;
        if line.is_empty() {
            continue;
        }
        if is_quit(&line) {
            return None;
        }
        match parse_remaining(&line, k, n) {
            Ok(total) => return Some(total),
            Err(e) => error(&e),
        }
    }
}

pub fn ask_blocked_pips(state: &GameState, mode: Mode) -> Option<[u32; 4]> {
    let k = Knowledge::from_state(state);
    let mut pips = [0u32; 4];
    pips[Player::ME.index()] = state.my_hand().iter().map(|t| t.pips() as u32).sum();
    for p in Player::all() {
        if p == Player::ME || k.remaining(p) == 0 {
            continue;
        }
        pips[p.index()] = ask_remaining_pips(&k, p, mode)?;
    }
    Some(pips)
}

/// Analysis when the game is blocked: based on each player's tile count and unseen tiles.
pub fn show_analysis(state: &GameState, mode: Mode) {
    let a = endgame::analyze(state, mode, 3000, time_seed());
    println!(
        "{}",
        cyan(&fill(i18n::msg().result_my_pips, &[&a.my_pips.to_string()],))
    );
    for p in Player::all() {
        if p == Player::ME {
            continue;
        }
        let (lo, hi) = a.bounds[p.index()];
        let line = fill(
            i18n::msg().result_player_pips,
            &[
                &mode.label(p),
                &a.remaining[p.index()].to_string(),
                &lo.to_string(),
                &hi.to_string(),
            ],
        );
        println!("{}", cyan(&line));
    }
    match a.verdict {
        Verdict::SureWin => println!("{}", green(i18n::msg().result_sure_win)),
        Verdict::SureLoss => println!("{}", red(i18n::msg().result_sure_loss)),
        Verdict::Chance(c) => println!(
            "{}",
            yellow(&fill(
                i18n::msg().result_chance,
                &[&format!("{:.0}", c * 100.0)],
            ))
        ),
        Verdict::Unknown => error(i18n::msg().result_unknown),
    }
}

pub fn show_result(state: &GameState, mode: Mode) -> Vec<Player> {
    let finish = match state.emptied_by() {
        Some(w) => {
            println!(
                "{}",
                green(&fill(i18n::msg().result_player_out, &[&mode.label(w)],))
            );
            Finish::Emptied(w)
        }
        None => {
            println!("{}", yellow(i18n::msg().result_blocked));
            show_unseen(state);
            show_analysis(state, mode);
            if !ask_yes_no(i18n::msg().prompt_blocked_result) {
                return Vec::new();
            }
            println!("{}", yellow(i18n::msg().result_enter_tiles_hint));
            let pips = match ask_blocked_pips(state, mode) {
                Some(p) => p,
                None => {
                    println!("{}", i18n::msg().result_not_calculated);
                    return Vec::new();
                }
            };
            let detail: Vec<String> = Player::all()
                .iter()
                .map(|&p| format!("{} {}", mode.label(p), pips[p.index()]))
                .collect();
            println!(
                "{}",
                cyan(&fill(
                    i18n::msg().result_remaining_pips,
                    &[&detail.join(", ")],
                ))
            );
            Finish::Blocked { pips }
        }
    };

    let winners = mode.winners(finish);
    let names: Vec<String> = winners.iter().map(|&p| mode.label(p)).collect();
    println!(
        "{}",
        bold(&fill(i18n::msg().result_winners, &[&names.join(" & ")]))
    );

    let value = mode.value(Player::ME, finish);
    let who = match mode {
        Mode::Duo => i18n::msg().result_your_team,
        Mode::Solo => i18n::msg().result_you,
    };
    if value >= 1.0 {
        println!("{}", green(&fill(i18n::msg().result_win, &[who])));
    } else if value <= 0.0 {
        println!("{}", red(&fill(i18n::msg().result_loss, &[who])));
    } else {
        println!("{}", yellow(i18n::msg().result_tie));
    }
    winners
}
