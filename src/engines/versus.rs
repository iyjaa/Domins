//! Head-to-head: two policies play each other directly, without the engine.

use crate::bot;
use crate::mode::{Finish, Mode};
use crate::moves::Action;
use crate::player::Player;
use crate::policy::PolicyRef;
use crate::rng::Rng;
use crate::rules::OpeningRule;
use crate::sim::{Hands, bot_action, deal};
use crate::state::GameState;

#[derive(Clone, Copy, Debug)]
pub struct VersusConfig {
    pub a: PolicyRef,
    pub b: PolicyRef,
    pub mode: Mode,
    pub rule: OpeningRule,
    pub deals: usize,
    pub seed: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct VersusResult {
    /// Average share of wins for policy A, from 0.0 to 1.0.
    pub a_score: f64,
    /// Standard error over deals.
    pub std_error: f64,
}

/// Outcome of one played round, for export and analysis.
#[derive(Clone, Copy, Debug)]
pub struct Round {
    /// Deal number, starting at 1. Each deal has two rounds.
    pub deal: usize,
    /// True when A sits in seats 1 and 3, false for seats 2 and 4.
    pub a_first: bool,
    pub first: Player,
    pub blocked: bool,
    /// Share of winners in A's seats.
    pub a_score: f64,
}

/// Plays one round. Returns the share of winners sitting in A's seats and
/// whether the board ended up blocked.
/// A sits in seats 1 and 3 when `a_first` is true, otherwise in seats 2 and 4.
fn play(cfg: &VersusConfig, cards: &Hands, first: Player, a_first: bool, seed: u64) -> (f64, bool) {
    let is_a = |p: Player| (p.index() % 2 == 0) == a_first;
    let mut rng = Rng::new(seed);
    let mut state = GameState::new(&cards[0], first)
        .expect("a deal has seven unique tiles")
        .with_rule(cfg.rule);
    let mut hands = cards.clone();
    let mut count = [0u8; 7];
    let mut pips = 0u32;

    while !state.is_over() {
        let player = state.current_player();
        let policy = if is_a(player) { cfg.a } else { cfg.b };
        let action = bot_action(
            policy, cfg.mode, &state, player, &hands, count, pips, &mut rng,
        );
        if let Action::Play(tile, side) = action {
            let hand = &mut hands[player.index()];
            assert!(
                state.legal_moves(hand).contains(&(tile, side)),
                "policy {} chose an illegal move",
                policy.name()
            );
            hand.retain(|&t| t != tile);
            bot::note_played(&mut count, &mut pips, tile);
        }
        state
            .apply(action)
            .unwrap_or_else(|e| panic!("policy {}: {e}", policy.name()));
    }

    let finish = match Player::all()
        .into_iter()
        .find(|p| hands[p.index()].is_empty())
    {
        Some(p) => Finish::Emptied(p),
        None => Finish::Blocked {
            pips: std::array::from_fn(|i| hands[i].iter().map(|t| u32::from(t.pips())).sum()),
        },
    };
    let blocked = matches!(finish, Finish::Blocked { .. });
    let winners = cfg.mode.winners(finish);
    let share = winners.iter().filter(|&&p| is_a(p)).count() as f64 / winners.len() as f64;
    (share, blocked)
}

/// Each deal is played twice with the policies swapping seats, so that
/// neither side benefits from better cards or from moving first.
pub fn run(cfg: &VersusConfig) -> VersusResult {
    run_with(cfg, |_| {})
}

/// Like [`run`], and calls `on_round` after every round.
pub fn run_with(cfg: &VersusConfig, mut on_round: impl FnMut(Round)) -> VersusResult {
    let mut rng = Rng::new(cfg.seed);
    let mut sum = 0.0;
    let mut squares = 0.0;
    for index in 0..cfg.deals {
        let cards = deal(&mut rng);
        let first = match cfg.rule {
            OpeningRule::MustPlay(t) => Player::all()
                .into_iter()
                .find(|p| cards[p.index()].contains(&t))
                .unwrap_or(Player::ME),
            _ => Player::all()[rng.below(4)],
        };
        let seed = rng.next_u64();
        let mut score = 0.0;
        for a_first in [true, false] {
            let (a_score, blocked) = play(cfg, &cards, first, a_first, seed);
            score += a_score / 2.0;
            on_round(Round {
                deal: index + 1,
                a_first,
                first,
                blocked,
                a_score,
            });
        }
        sum += score;
        squares += score * score;
    }
    let n = cfg.deals.max(1) as f64;
    let mean = sum / n;
    VersusResult {
        a_score: mean,
        std_error: ((squares / n - mean * mean).max(0.0) / n).sqrt(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{Greedy, LockAware};

    fn config(a: PolicyRef, b: PolicyRef, mode: Mode, rule: OpeningRule) -> VersusConfig {
        VersusConfig {
            a,
            b,
            mode,
            rule,
            deals: 100,
            seed: 7,
        }
    }

    #[test]
    fn a_policy_against_itself_is_exactly_even() {
        for mode in [Mode::Duo, Mode::Solo] {
            for rule in [OpeningRule::Free, OpeningRule::MustPlayDouble] {
                let r = run(&config(&LockAware, &LockAware, mode, rule));
                assert!((r.a_score - 0.5).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn swapping_policies_mirrors_the_score() {
        let x = run(&config(&LockAware, &Greedy, Mode::Duo, OpeningRule::Free));
        let y = run(&config(&Greedy, &LockAware, Mode::Duo, OpeningRule::Free));
        // Random tie breaks may differ slightly once seats are exchanged.
        assert!((x.a_score + y.a_score - 1.0).abs() < 0.05);
    }
}
