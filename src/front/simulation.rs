use crate::bot::Policy;
use crate::color::{cyan, error, green, yellow};
use crate::i18n::{self, fill};
use crate::mode::Mode;
use crate::rng::time_seed;
use crate::rules::OpeningRule;
use crate::sim::{self, SimConfig};
use std::str::FromStr;

pub fn arg_or<T: FromStr>(args: &[String], i: usize, default: T) -> Result<T, String> {
    match args.get(i) {
        None => Ok(default),
        Some(s) => s
            .parse::<T>()
            .map_err(|_| format!("argumen ke-{} tidak valid: '{}'", i + 1, s)),
    }
}

pub fn run_sim_config(cfg: SimConfig) {
    let m = i18n::msg();

    let games_s = cfg.games.to_string();
    let mode_s = cfg.mode.to_string();
    let worlds_s = cfg.worlds.to_string();
    println!(
        "{}",
        cyan(&fill(m.sim_header, &[&games_s, &mode_s, &worlds_s]))
    );

    let eng_pol = cfg.engine_policy.to_string();
    let opp_pol = cfg.opponent_policy.to_string();
    println!("{}", cyan(&fill(m.sim_policy, &[&eng_pol, &opp_pol])));

    let started = std::time::Instant::now();
    let result = sim::run(&cfg, |done, total| {
        if done % 5 == 0 || done == total {
            eprint!("\r{}/{}", done, total);
        }
    });
    eprintln!();

    let se_base = sim::std_error(result.baseline, result.games);
    let se_eng = sim::std_error(result.with_engine, result.games);
    let diff = result.with_engine - result.baseline;
    let se_diff = (se_base * se_base + se_eng * se_eng).sqrt();

    let base_pct = format!("{:.1}", result.baseline * 100.0);
    let base_err = format!("{:.1}", se_base * 100.0);
    println!("{}", fill(m.sim_baseline, &[&base_pct, &base_err]));

    let eng_pct = format!("{:.1}", result.with_engine * 100.0);
    let eng_err = format!("{:.1}", se_eng * 100.0);
    println!("{}", green(&fill(m.sim_engine, &[&eng_pct, &eng_err])));

    println!("{}", fill(m.sim_diff, &[&format!("{:+.1}", diff * 100.0)]));

    if diff.abs() < 2.0 * se_diff {
        println!("{}", yellow(m.sim_noise));
    }

    println!(
        "{}",
        fill(
            m.sim_time,
            &[&format!("{:.0}", started.elapsed().as_secs_f64())]
        )
    );
}

pub fn parse_sim_args(args: &[String]) -> Result<SimConfig, String> {
    Ok(SimConfig {
        rule: arg_or(args, 5, OpeningRule::MustPlayDouble)?,
        mode: arg_or(args, 0, Mode::Solo)?,
        games: arg_or(args, 1, 200usize)?,
        worlds: arg_or(args, 2, 100usize)?,
        engine_policy: arg_or(args, 3, Policy::LockAware)?,
        opponent_policy: arg_or(args, 4, Policy::Greedy)?,
        seed: time_seed(),
    })
}

/// cargo run --release -- sim [duo|solo] [round] [worlds] [engine] [opponents]
pub fn run_sim(args: &[String]) {
    let cfg = match parse_sim_args(args) {
        Ok(c) => c,
        Err(e) => {
            error(&e);
            println!("pakai: sim [duo|solo] [round] [dunia] [greedy|kunci] [greedy|kunci]");
            return;
        }
    };
    run_sim_config(cfg);
    println!(
        "{}",
        cyan(&format!(
            "Simulasi {} round, mode {}, {} dunia per keputusan.",
            cfg.games, cfg.mode, cfg.worlds
        ))
    );
    println!(
        "{}",
        cyan(&format!(
            "Engine membayangkan lawan: {}. Lawan sebenarnya: {}.",
            cfg.engine_policy, cfg.opponent_policy
        ))
    );

    let started = std::time::Instant::now();
    let result = sim::run(&cfg, |done, total| {
        if done % 5 == 0 || done == total {
            eprint!("\r{}/{}", done, total);
        }
    });
    eprintln!();

    let se_base = sim::std_error(result.baseline, result.games);
    let se_eng = sim::std_error(result.with_engine, result.games);
    let diff = result.with_engine - result.baseline;
    let se_diff = (se_base * se_base + se_eng * se_eng).sqrt();

    println!(
        "Tanpa bantuan (bot biasa): {:.1}% (+-{:.1})",
        result.baseline * 100.0,
        se_base * 100.0
    );
    println!(
        "{}",
        green(&format!(
            "Dengan Domins:             {:.1}% (+-{:.1})",
            result.with_engine * 100.0,
            se_eng * 100.0
        ))
    );
    println!("Selisih: {:+.1} poin", diff * 100.0);
    if diff.abs() < 2.0 * se_diff {
        println!(
            "{}",
            yellow("Selisih masih dalam batas kebetulan. Tambah jumlah round.")
        );
    }
    println!("Waktu: {:.0} detik", started.elapsed().as_secs_f64());
}
