use clap::{CommandFactory, FromArgMatches};
use domins::cli::{Cli, Commands};
use domins::front::color::{bold, cyan};
use domins::front::round::{play_round, setup_round};
use domins::front::simulation::{run_sim_config, run_versus_config};
use domins::i18n;
use domins::mode::Mode;
use domins::player::Player;
use domins::rng::time_seed;
use domins::rules::Variant;
use domins::sim::SimConfig;
use domins::versus::VersusConfig;

/// `println!` panics when the reader goes away (`domins ... | head`).
/// Exit quietly instead.
fn exit_quietly_on_broken_pipe() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.to_string().contains("Broken pipe") {
            std::process::exit(0);
        }
        default(info);
    }));
}

fn main() {
    exit_quietly_on_broken_pipe();
    // Fixed language detection of arguments for runtime messages in game.
    i18n::set_lang(i18n::lang_from_args(std::env::args_os().skip(1)));

    // Clap's help stays in English.
    let command = Cli::command();

    let matches = match command.try_get_matches_from(std::env::args_os()) {
        Ok(matches) => matches,
        Err(error) => {
            let exit_code = error.exit_code();
            if matches!(
                error.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) {
                error.exit();
            }
            let messages = i18n::msg();
            eprintln!(
                "{}: {}",
                messages.cli_error_label, messages.cli_invalid_args
            );
            // Clap's own message names the option and the accepted values.
            eprint!("{error}");
            std::process::exit(exit_code);
        }
    };

    let cli = Cli::from_arg_matches(&matches).expect("validated CLI arguments");

    match cli.command {
        Commands::Play {
            lang,
            solo,
            rules,
            first,
            tui,
            explain,
            ..
        } => {
            i18n::set_lang(lang);
            domins::explain::set_enabled(explain);
            if tui {
                let game_mode = if solo { Mode::Solo } else { Mode::Duo };
                if let Err(e) = domins::front::tui::run(game_mode, rules.into(), first) {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
                return;
            }
            let m = i18n::msg();

            let game_mode = if solo { Mode::Solo } else { Mode::Duo };
            let variant: Variant = rules.into();

            println!("{}", bold(m.welcome));
            println!(
                "{}",
                cyan(&i18n::fill(
                    m.mode_variant_summary,
                    &[
                        m.mode_label,
                        &game_mode.to_string(),
                        m.variant_label,
                        &variant.to_string(),
                    ],
                ))
            );

            let mut round = 1u32;
            let mut last_winners: Vec<Player> = Vec::new();

            while let Some(state) = setup_round(game_mode, variant, round, &last_winners, first) {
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
            seed,
        } => {
            i18n::set_lang(lang);
            let cfg = SimConfig {
                rule,
                games,
                mode,
                worlds,
                engine_policy,
                opponent_policy,
                seed: seed.unwrap_or_else(time_seed),
            };
            run_sim_config(cfg);
        }

        Commands::Versus {
            lang,
            a,
            b,
            mode,
            games,
            rule,
            seed,
            csv,
        } => {
            i18n::set_lang(lang);
            let cfg = VersusConfig {
                a,
                b,
                mode,
                rule,
                deals: games,
                seed: seed.unwrap_or_else(time_seed),
            };
            if let Err(e) = run_versus_config(cfg, csv.as_deref()) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
}
