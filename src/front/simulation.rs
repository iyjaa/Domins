use crate::color::{cyan, green, yellow};
use crate::i18n::{self, fill};
use crate::mode::Mode;
use crate::sim::{self, SimConfig};
use crate::versus::{self, VersusConfig};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

pub fn run_sim_config(cfg: SimConfig) {
    let m = i18n::msg();

    let games_s = cfg.games.to_string();
    let mode_s = cfg.mode.to_string();
    let worlds_s = cfg.worlds.to_string();
    println!(
        "{}",
        cyan(&fill(m.sim_header, &[&games_s, &mode_s, &worlds_s]))
    );

    let eng_pol = cfg.engine_policy.label();
    let opp_pol = cfg.opponent_policy.label();
    println!("{}", cyan(&fill(m.sim_policy, &[eng_pol, opp_pol])));

    println!("{}", cyan(&fill(m.sim_seed, &[&cfg.seed.to_string()])));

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

    let base_pct = format!("{:.1}", result.baseline * 100.0);
    let base_err = format!("{:.1}", se_base * 100.0);
    println!("{}", fill(m.sim_baseline, &[&base_pct, &base_err]));

    let eng_pct = format!("{:.1}", result.with_engine * 100.0);
    let eng_err = format!("{:.1}", se_eng * 100.0);
    println!("{}", green(&fill(m.sim_engine, &[&eng_pct, &eng_err])));

    println!("{}", fill(m.sim_diff, &[&format!("{:+.1}", diff * 100.0)]));
    println!("  (+-{:.1})", result.diff_error * 100.0);

    if diff.abs() < 2.0 * result.diff_error {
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

pub fn run_versus_config(cfg: VersusConfig, csv: Option<&Path>) -> io::Result<()> {
    // Open the file first, so a bad path fails before a long run.
    let mut file = match csv {
        Some(path) => Some(BufWriter::new(File::create(path)?)),
        None => None,
    };
    let m = i18n::msg();
    let header = fill(
        m.versus_header,
        &[
            cfg.a.label(),
            cfg.b.label(),
            &cfg.mode.to_string(),
            &cfg.deals.to_string(),
        ],
    );
    println!("{}", cyan(&header));
    println!("{}", cyan(&fill(m.sim_seed, &[&cfg.seed.to_string()])));

    let mut written = Ok(());
    if let Some(out) = file.as_mut() {
        written = writeln!(
            out,
            "seed,policy_a,policy_b,mode,deal,a_seats,first_player,blocked,a_score"
        );
    }
    let result = versus::run_with(&cfg, |r| {
        let Some(out) = file.as_mut() else { return };
        if written.is_ok() {
            written = writeln!(
                out,
                "{},{},{},{},{},{},{},{},{}",
                cfg.seed,
                cfg.a.name(),
                cfg.b.name(),
                if cfg.mode == Mode::Duo { "duo" } else { "solo" },
                r.deal,
                if r.a_first { "1+3" } else { "2+4" },
                r.first.index() + 1,
                r.blocked,
                r.a_score
            );
        }
    });
    written?;
    if let Some(out) = file.as_mut() {
        out.flush()?;
    }
    let error = format!("{:.1}", result.std_error * 100.0);
    for (side, policy, score) in [
        ("A", cfg.a, result.a_score),
        ("B", cfg.b, 1.0 - result.a_score),
    ] {
        let score = format!("{:.1}", score * 100.0);
        let line = fill(m.versus_score, &[side, policy.label(), &score, &error]);
        println!("{}", green(&line));
    }
    if (result.a_score - 0.5).abs() <= 2.0 * result.std_error {
        println!("{}", yellow(m.sim_noise));
    }
    Ok(())
}
