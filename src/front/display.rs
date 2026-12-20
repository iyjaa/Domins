use crate::front::POLICY;
use crate::color::{bold, chance_style, cyan, error, green, paint, yellow};
use crate::board::Side;
use crate::engine::{Advice, Engine};
use crate::hand_score;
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
    println!("{}", bold("Ketik:"));
    println!("  3-4       keluarkan batu (juga 34, 3.4, atau 3 4)");
    println!("  3-4 ki    langsung pilih sisi (ki=kiri, ka=kanan)");
    println!("  r         jalankan batu rekomendasi");
    println!("  p         pass");
    println!("  u         batalkan input terakhir");
    println!("  s         lihat status");
    println!("  b         daftar batu yang belum keluar");
    println!("  3b        batu angka 3 yang belum keluar (0b sampai 6b)");
    println!("  keluar    berhenti");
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
        Side::Left => "kiri",
        Side::Right => "kanan",
    }
}

pub fn show_board(state: &GameState) {
    let text = format!(
        "Meja: {}  (sisa batumu: {})",
        state.board(),
        state.my_hand().len()
    );
    println!("{}", cyan(&text));
    show_summary(state);
}

/// Peluang menangmu dari keadaan sekarang, dihitung ulang setiap ada batu keluar.
pub fn show_chance(state: &GameState, mode: Mode) {
    if state.is_over() {
        return;
    }
    match live_chance::current_chance(state, mode, POLICY, 1000, time_seed()) {
        Some(c) => {
            let style = chance_style(c.value, c.error, mode);
            let text = format!(" PELUANG MENANG {:.0}% ", c.value * 100.0);
            println!("{} (+-{:.0})", paint(style, &text), c.error * 100.0);
        }
        None => println!(
            "{}",
            yellow("Peluang tidak bisa dihitung (cek input pass atau ketik 'u').")
        ),
    }
}

/// Jumlah batu yang belum terlihat untuk tiap angka, selalu tampil.
pub fn show_summary(state: &GameState) {
    let k = Knowledge::from_state(state);
    let parts: Vec<String> = (0..=6u8)
        .map(|n| format!("{}:{}", n, k.unseen_with(n).len()))
        .collect();
    println!("{}", cyan(&format!("Sisa per angka: {}", parts.join(" "))));
}

/// Perintah "3b": batu angka 3 apa saja yang belum keluar.
pub fn show_unseen_number(state: &GameState, n: u8) {
    let k = Knowledge::from_state(state);
    let tiles = k.unseen_with(n);
    if tiles.is_empty() {
        println!(
            "{}",
            cyan(&format!("Angka {}: tidak ada yang belum keluar", n))
        );
    } else {
        println!(
            "{}",
            cyan(&format!(
                "Angka {} belum keluar ({}): {}",
                n,
                tiles.len(),
                join(&tiles, " ")
            ))
        );
    }
}

pub fn show_status(state: &GameState, mode: Mode) {
    println!("{}", cyan(&format!("Meja: {}", state.board())));
    println!(
        "{}",
        cyan(&format!("Tanganmu: {}", join(&state.my_hand(), " ")))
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
        let line = format!(
            "{}: sisa {} batu, tidak punya: {}",
            mode.label(p),
            k.remaining(p),
            info
        );
        println!("{}", cyan(&line));
    }
}

pub fn show_unseen(state: &GameState) {
    let k = Knowledge::from_state(state);
    let unseen = k.unseen();
    println!(
        "{}",
        cyan(&format!(
            "Belum keluar ({}): {}",
            unseen.len(),
            join(unseen, " ")
        ))
    );
    let doubles: Vec<Tile> = unseen.iter().copied().filter(|t| t.is_double()).collect();
    if !doubles.is_empty() {
        println!(
            "{}",
            cyan(&format!("Balak belum keluar: {}", join(&doubles, " ")))
        );
    }
}

/// Perkiraan peluang menang dari batu yang didapat.
pub fn show_hand_chance(hand: &[Tile], first: Player, mode: Mode, rule: OpeningRule) {
    match hand_score::hand_chance(hand, first, mode, rule, 2000, time_seed()) {
        Some(s) => {
            let style = chance_style(s.chance, s.error, mode);
            let text = format!(" PELUANG MENANG {:.0}% ", s.chance * 100.0);
            let detail = format!(
                "(rata-rata {:.0}%, +-{:.0})",
                s.baseline * 100.0,
                s.error * 100.0
            );
            let verdict = if s.chance > s.baseline + 2.0 * s.error {
                "di atas rata-rata"
            } else if s.chance < s.baseline - 2.0 * s.error {
                "di bawah rata-rata"
            } else {
                "sekitar rata-rata"
            };
            println!("Batu ini: {} {} {}", paint(style, &text), detail, verdict);
        }
        None => println!(
            "{}",
            yellow("Peluang dari batu ini tidak bisa dihitung (cek pembuka dan batumu).")
        ),
    }
}

/// Petunjuk di giliranmu. Mengembalikan saran supaya 'r' bisa memakainya.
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
                format!(
                    "{}. Ketik 'r' atau 'p' untuk pass.",
                    state.rule().describe()
                )
            } else {
                "Kamu tidak punya batu yang cocok. Ketik 'r' atau 'p' untuk pass.".to_string()
            };
            println!("{}", yellow(&text));
        }
        Advice::OnlyMove(tile, side) => {
            let text = format!(
                "Satu-satunya langkah: {} ({}). Perhitungan dilewati. Ketik 'r' untuk menjalankan.",
                tile,
                side_name(*side)
            );
            println!("{}", yellow(&text));
        }
        Advice::Ranked { options, worlds } => {
            if let Some(best) = options.first() {
                let head = format!(
                    "Rekomendasi: {} ({}), peluang menang {:.0}%",
                    best.tile,
                    side_name(best.side),
                    best.score * 100.0
                );
                println!("{}", paint("1;33", &head));
            }
            for o in options.iter().take(5) {
                let line = format!(
                    "  {} {:<5} {:>3.0}%",
                    o.tile,
                    side_name(o.side),
                    o.score * 100.0
                );
                println!("{}", yellow(&line));
            }
            let foot = format!("({} simulation) Ketik 'r' untuk menjalankan.", worlds);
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
            show_chance(state, mode); // <-- baris baru
        }
        Err(e) => error(&e),
    }
}
