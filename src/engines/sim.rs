//! Measures the engine over many rounds.
//!
//! [`run`] answers "does following the engine help?". Each deal is played twice:
//! once with P1 playing like the other bots, and once with P1 following the
//! engine. `diff_error` is the standard error of the difference.
//!
//! This measures the engine, not a policy. To compare two policies directly, use
//! [`versus`](crate::versus).
//!
//! ```
//! use domins::mode::Mode;
//! use domins::policy::{Greedy, LockAware};
//! use domins::rules::OpeningRule;
//! use domins::sim::{self, SimConfig};
//!
//! let result = sim::run(
//!     &SimConfig {
//!         rule: OpeningRule::Free,
//!         games: 3,
//!         mode: Mode::Duo,
//!         worlds: 10,
//!         engine_policy: &LockAware,
//!         opponent_policy: &Greedy,
//!         seed: 1,
//!     },
//!     |done, total| println!("{done}/{total}"),
//! );
//! assert_eq!(result.games, 3);
//! ```

use crate::bot::{self, Memory, View};
use crate::engine::{Advice, Budget, Engine};
use crate::mode::{Finish, Mode};
use crate::moves::Action;
use crate::player::Player;
use crate::policy::PolicyRef;
use crate::rng::Rng;
use crate::rules::OpeningRule;
use crate::state::GameState;
use crate::tile::Tile;
use std::time::Duration;

const MAX_TURNS: usize = 200;

pub(crate) type Hands = [Vec<Tile>; 4];

/// Settings for [`run`].
#[derive(Clone, Copy, Debug)]
pub struct SimConfig {
    /// Opening rule of every round.
    pub rule: OpeningRule,
    /// Number of deals.
    pub games: usize,
    /// Solo or duo.
    pub mode: Mode,
    /// Number of sampled worlds per engine decision.
    pub worlds: usize,
    /// How the engine models other players.
    pub engine_policy: PolicyRef,
    /// How the three other players (and P1 in the baseline run) actually play.
    pub opponent_policy: PolicyRef,
    /// Same seed and settings give the same result.
    pub seed: u64,
}

/// Result of [`run`].
#[derive(Clone, Copy, Debug)]
pub struct SimResult {
    /// Number of deals played.
    pub games: usize,
    /// Average score (win 1, tie 0.5) when P1 plays like a regular bot.
    pub baseline: f64,
    /// Average score when P1 is assisted by the engine.
    pub with_engine: f64,
    /// Standard error of the per-deal difference (both runs share each deal).
    pub diff_error: f64,
}

/// Standard error estimate for mean p across n rounds.
pub fn std_error(p: f64, n: usize) -> f64 {
    if n == 0 {
        0.0
    } else {
        (p * (1.0 - p) / n as f64).sqrt()
    }
}

pub(crate) fn deal(rng: &mut Rng) -> Hands {
    let mut tiles = Tile::all();
    rng.shuffle(&mut tiles);
    let mut hands: Hands = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for (i, t) in tiles.into_iter().enumerate() {
        hands[i % 4].push(t);
    }
    hands
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn bot_action(
    policy: PolicyRef,
    mode: Mode,
    state: &GameState,
    player: Player,
    hands: &Hands,
    count: [u8; 7],
    pips: u32,
    rng: &mut Rng,
) -> Action {
    let moves = state.legal_moves(&hands[player.index()]);
    let view = View::new(
        mode,
        state.board(),
        player,
        hands,
        count,
        pips,
        Memory::from_state(state),
    );
    match policy.choose(&view, &moves, rng) {
        Some((tile, side)) => Action::Play(tile, side),
        None => Action::Pass,
    }
}

/// Plays a full round and returns its score for P1.
pub(crate) fn play_game(
    cfg: &SimConfig,
    deal: &Hands,
    first: Player,
    use_engine: bool,
    seed: u64,
) -> f64 {
    let mut rng = Rng::new(seed);
    let budget = Budget {
        time: Duration::from_secs(3600),
        max_worlds: cfg.worlds,
    };
    let mut engine =
        Engine::new(cfg.mode, budget, seed ^ 0x5DEE_CE66D).with_policy(cfg.engine_policy);

    let mut state = match GameState::new(&deal[0], first) {
        Ok(s) => s.with_rule(cfg.rule),
        Err(_) => return 0.0,
    };
    let mut hands = deal.clone();
    let mut count = [0u8; 7];
    let mut pips = 0u32;

    for _ in 0..MAX_TURNS {
        if state.is_over() {
            break;
        }
        let player = state.current_player();

        let action = if use_engine && player == Player::ME {
            match engine.advise(&state) {
                Ok(Advice::MustPass) => Action::Pass,
                Ok(Advice::OnlyMove(tile, side)) => Action::Play(tile, side),
                Ok(Advice::Ranked { options, .. }) => match options.first() {
                    Some(best) => Action::Play(best.tile, best.side),
                    None => Action::Pass,
                },
                Err(_) => bot_action(
                    cfg.opponent_policy,
                    cfg.mode,
                    &state,
                    player,
                    &hands,
                    count,
                    pips,
                    &mut rng,
                ),
            }
        } else {
            bot_action(
                cfg.opponent_policy,
                cfg.mode,
                &state,
                player,
                &hands,
                count,
                pips,
                &mut rng,
            )
        };

        if state.apply(action).is_err() {
            break;
        }
        if let Action::Play(tile, _side) = action {
            let hand = &mut hands[player.index()];
            if let Some(i) = hand.iter().position(|&t| t == tile) {
                hand.swap_remove(i);
            }
            bot::note_played(&mut count, &mut pips, tile);
        }
    }

    let finish = Finish::from_hands(&hands);
    cfg.mode.value(Player::ME, finish)
}

/// Who opens a random deal: the holder of the required tile, else anyone.
pub(crate) fn first_player(rule: OpeningRule, hands: &Hands, rng: &mut Rng) -> Player {
    match rule {
        OpeningRule::MustPlay(t) => Player::all()
            .into_iter()
            .find(|p| hands[p.index()].contains(&t))
            .unwrap_or(Player::ME),
        _ => Player::all()[rng.below(4)],
    }
}

/// Runs a simulation. Calls `on_progress(completed, total)` after each round.
pub fn run<F: FnMut(usize, usize)>(cfg: &SimConfig, mut on_progress: F) -> SimResult {
    let mut rng = Rng::new(cfg.seed);
    let mut base = 0.0;
    let mut eng = 0.0;
    let mut diff = 0.0;
    let mut diff_sq = 0.0;
    for g in 0..cfg.games {
        let hands = deal(&mut rng);
        let first = first_player(cfg.rule, &hands, &mut rng);
        let seed = cfg
            .seed
            .wrapping_add((g as u64).wrapping_mul(7919))
            .wrapping_add(1);
        let b = play_game(cfg, &hands, first, false, seed);
        let e = play_game(cfg, &hands, first, true, seed);
        base += b;
        eng += e;
        diff += e - b;
        diff_sq += (e - b) * (e - b);
        on_progress(g + 1, cfg.games);
    }
    let n = cfg.games.max(1) as f64;
    SimResult {
        games: cfg.games,
        baseline: base / n,
        with_engine: eng / n,
        diff_error: ((diff_sq / n - (diff / n).powi(2)).max(0.0) / n).sqrt(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy;

    #[test]
    fn simulation_with_opening_rules() {
        for rule in [
            OpeningRule::MustPlayDouble,
            OpeningRule::MustPlay(Tile::new(0, 0).unwrap()),
        ] {
            let cfg = SimConfig {
                rule,
                ..small_config(Mode::Solo)
            };
            let r = run(&cfg, |_, _| {});
            assert!((0.0..=1.0).contains(&r.baseline));
            assert!((0.0..=1.0).contains(&r.with_engine));
        }
    }

    fn small_config(mode: Mode) -> SimConfig {
        SimConfig {
            rule: OpeningRule::Free,
            games: 6,
            mode,
            worlds: 5,
            engine_policy: &policy::LockAware,
            opponent_policy: &policy::Greedy,
            seed: 11,
        }
    }

    #[test]
    fn deals_all_tiles() {
        let mut rng = Rng::new(9);
        let hands = deal(&mut rng);
        for h in &hands {
            assert_eq!(h.len(), 7);
        }
        let mut all: Vec<Tile> = hands.iter().flatten().copied().collect();
        assert_eq!(all.len(), 28);
        all.sort_by_key(|t| (t.low(), t.high()));
        all.dedup();
        assert_eq!(all.len(), 28);
    }

    #[test]
    fn simulation_finishes_with_reasonable_values() {
        for mode in [Mode::Duo, Mode::Solo] {
            let r = run(&small_config(mode), |_, _| {});
            assert_eq!(r.games, 6);
            assert!((0.0..=1.0).contains(&r.baseline));
            assert!((0.0..=1.0).contains(&r.with_engine));
        }
    }

    #[test]
    fn same_seed_produces_same_results() {
        let a = run(&small_config(Mode::Solo), |_, _| {});
        let b = run(&small_config(Mode::Solo), |_, _| {});
        assert_eq!(a.baseline, b.baseline);
        assert_eq!(a.with_engine, b.with_engine);
    }
}
