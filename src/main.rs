use clap::Parser;
use domins::cli::{Cli, Commands};
use domins::front::color::{bold, cyan};
use domins::front::round::{play_round, setup_round};
use domins::front::simulation::run_sim_config;
use domins::i18n;
use domins::mode::Mode;
use domins::player::Player;
use domins::rng::time_seed;
use domins::rules::Variant;
use domins::sim::SimConfig;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Play {
            lang,
            solo,
            mode,
            first,
        } => {
            i18n::set_lang(lang);
            let m = i18n::msg();

            let game_mode = if solo { Mode::Solo } else { Mode::Duo };
            let variant: Variant = mode.into();

            println!("{}", bold(m.welcome));
            println!(
                "{}",
                cyan(&format!(
                    "{}: {}, {}: {}",
                    m.mode_label, game_mode, m.variant_label, variant
                ))
            );

            let mut round = 1u32;
            let mut last_winners: Vec<Player> = Vec::new();

            while let Some(state) =
                setup_round(game_mode, variant, round, &last_winners, first)
            {
                match play_round(state, game_mode) {
                    Some(winners) => {
                        last_winners = winners;
                        round += 1;
                    }
                    None => break,
                }
            }

            println!("{}", m.goodbye);
        }

        Commands::Sim {
            lang,
            mode,
            games,
            worlds,
            engine_policy,
            opponent_policy,
            rule,
        } => {
            i18n::set_lang(lang);
            let cfg = SimConfig {
                rule,
                games,
                mode,
                worlds,
                engine_policy,
                opponent_policy,
                seed: time_seed(),
            };
            run_sim_config(cfg);
        }
    }
}