use crate::input::{ask_yes_no, is_quit, parse_tiles, read_line};
use crate::display::show_unseen;
use crate::color::{bold, cyan, error, green, red, yellow};
use crate::endgame::{self, Verdict};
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
            .map_err(|_| "total titik harus angka, contoh t12".to_string());
    }
    let tiles = parse_tiles(line)?;
    if tiles.len() != expected {
        return Err(format!(
            "harus tepat {} batu (kamu mengetik {})",
            expected,
            tiles.len()
        ));
    }
    let mut total = 0u32;
    for (i, t) in tiles.iter().enumerate() {
        if !k.unseen().contains(t) {
            return Err(format!(
                "{} tidak mungkin ada (sudah keluar atau di tanganmu)",
                t
            ));
        }
        if tiles[..i].contains(t) {
            return Err(format!("{} dobel", t));
        }
        total += t.pips() as u32;
    }
    Ok(total)
}

pub fn ask_remaining_pips(k: &Knowledge, p: Player, mode: Mode) -> Option<u32> {
    let n = k.remaining(p);
    loop {
        let prompt = format!("Sisa {} ({} batu)> ", mode.label(p), n);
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
    println!("{}", cyan(&format!("Titikmu: {}", a.my_pips)));
    for p in Player::all() {
        if p == Player::ME {
            continue;
        }
        let (lo, hi) = a.bounds[p.index()];
        let line = format!(
            "{} ({} batu): titik mungkin {} sampai {}",
            mode.label(p),
            a.remaining[p.index()],
            lo,
            hi
        );
        println!("{}", cyan(&line));
    }
    match a.verdict {
        Verdict::SureWin => println!(
            "{}",
            green("Pasti menang: titik terkecil lawan pun masih di atas titikmu.")
        ),
        Verdict::SureLoss => println!(
            "{}",
            red("Pasti kalah: ada lawan yang titiknya pasti lebih kecil.")
        ),
        Verdict::Chance(c) => println!(
            "{}",
            yellow(&format!(
                "Belum pasti. Ada kombinasi lawan yang lebih kecil. Peluang menang sekitar {:.0}%.",
                c * 100.0
            ))
        ),
        Verdict::Unknown => error("data tidak konsisten, result tidak bisa diperkirakan"),
    }
}

pub fn show_result(state: &GameState, mode: Mode) -> Vec<Player> {
    let finish = match state.emptied_by() {
        Some(w) => {
            println!(
                "{}",
                green(&format!("{} menghabiskan batunya.", mode.label(w)))
            );
            Finish::Emptied(w)
        }
        None => {
            println!("{}", yellow("Meja terkunci, kartu diadu."));
            show_unseen(state);
            show_analysis(state, mode);
            if !ask_yes_no("Masukkan batu sisa lawan untuk result pasti? (y/n)> ") {
                return Vec::new();
            }
            println!(
                "{}",
                yellow("Ketik batunya (contoh 6-3 2-2) atau total titik (contoh t12).")
            );
            let pips = match ask_blocked_pips(state, mode) {
                Some(p) => p,
                None => {
                    println!("Hasil tidak dihitung.");
                    return Vec::new();
                }
            };
            let detail: Vec<String> = Player::all()
                .iter()
                .map(|&p| format!("{} {}", mode.label(p), pips[p.index()]))
                .collect();
            println!("{}", cyan(&format!("Titik sisa: {}", detail.join(", "))));
            Finish::Blocked { pips }
        }
    };

    let winners = mode.winners(finish);
    let names: Vec<String> = winners.iter().map(|&p| mode.label(p)).collect();
    println!("{}", bold(&format!("Pemenang: {}", names.join(" & "))));

    let value = mode.value(Player::ME, finish);
    let who = match mode {
        Mode::Duo => "Timmu",
        Mode::Solo => "Kamu",
    };
    if value >= 1.0 {
        println!("{}", green(&format!("{} menang!", who)));
    } else if value <= 0.0 {
        println!("{}", red(&format!("{} kalah.", who)));
    } else {
        println!("{}", yellow("Hasilnya seri."));
    }
    winners
}
