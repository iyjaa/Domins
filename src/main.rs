use domins::player::Player;
use domins::front::input::{ask_mode, ask_variant};
use domins::front::round::{play_round, setup_round};
use domins::front::simulation::run_sim;
use domins::front::color::{bold, cyan};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s.as_str()) == Some("sim") {
        run_sim(&args[1..]);
        return;
    }
    println!(
        "{}",
        bold("Domins - bantuan main gaple. Ketik 'bantu' kapan saja.")
    );
    let mode = match ask_mode() {
        Some(m) => m,
        None => return,
    };
    let variant = match ask_variant() {
        Some(v) => v,
        None => return,
    };
    println!("{}", cyan(&format!("Mode: {}, aturan: {}", mode, variant)));

    let mut round = 1u32;
    let mut last_winners: Vec<Player> = Vec::new();
    while let Some(state) = setup_round(mode, variant, round, &last_winners) {
        match play_round(state, mode) {
            Some(winners) => {
                last_winners = winners;
                round += 1;
            }
            None => break,
        }
    }
    println!("Sampai jumpa.");
}
