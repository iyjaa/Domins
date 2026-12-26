use crate::color::{cyan, green, yellow};
use crate::i18n::{self, fill};
use crate::sim::{self, SimConfig};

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
