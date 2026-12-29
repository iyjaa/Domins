//! Verdict for a blocked board.
//!
//! After a blocked round you may not know what the others hold. [`analyze`] first
//! checks whether the result is already certain from the lowest and highest pip
//! totals each player could have. If it is not, it estimates the chance by
//! sampling.
//!
//! | [`Verdict`] | Meaning |
//! |---|---|
//! | `SureWin` | No opponent can have as few pips as you. |
//! | `SureLoss` | An opponent certainly has fewer pips than your side. |
//! | `Chance` | Estimated chance of winning. |
//! | `Unknown` | The history does not allow any deal. |

use crate::engine::sample_world;
use crate::knowledge::Knowledge;
use crate::mode::{Finish, Mode};
use crate::player::Player;
use crate::rng::Rng;
use crate::state::GameState;

/// Conclusion when the board is blocked and hands are compared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Even the opponent with the fewest pips has more than you.
    SureWin,
    /// An opponent is certain to have fewer pips.
    SureLoss,
    /// Uncertain. Contains the estimated win chance (0.0 to 1.0).
    Chance(f64),
    /// Data is inconsistent and cannot be estimated.
    Unknown,
}

/// Estimate for a blocked round.
#[derive(Clone, Debug)]
pub struct Analysis {
    /// Your remaining pips.
    pub my_pips: u32,
    /// Minimum and maximum possible pips for each player.
    pub bounds: [(u32, u32); 4],
    /// Tiles left in each hand.
    pub remaining: [usize; 4],
    /// Who wins, as far as it can be told.
    pub verdict: Verdict,
}

/// Minimum and maximum possible pips for this player:
/// the sums of the n lowest- and highest-pip tiles they could hold.
fn pip_bounds(k: &Knowledge, p: Player) -> (u32, u32) {
    let n = k.remaining(p);
    let mut pips: Vec<u32> = k
        .possible_tiles(p)
        .iter()
        .map(|t| t.pips() as u32)
        .collect();
    pips.sort_unstable();
    let lo: u32 = pips.iter().take(n).sum();
    let hi: u32 = pips.iter().rev().take(n).sum();
    (lo, hi)
}

/// Determines a certain outcome from bounds alone, without sampling.
fn bounds_verdict(mode: Mode, bounds: &[(u32, u32); 4]) -> Option<Verdict> {
    let me = Player::ME;
    let mine = bounds[me.index()].0;

    let mut opponents_all_above = true;
    let mut team_low = u32::MAX; // Lowest possible pip total on your team.
    for p in Player::all() {
        let (lo, _) = bounds[p.index()];
        if mode.allies(me, p) {
            team_low = team_low.min(lo);
        } else if lo <= mine {
            opponents_all_above = false;
        }
    }
    if opponents_all_above {
        return Some(Verdict::SureWin);
    }
    for p in Player::all() {
        if !mode.allies(me, p) && bounds[p.index()].1 < team_low {
            return Some(Verdict::SureLoss);
        }
    }
    None
}

/// Estimates the win chance by sampling opponents' tile distributions.
fn estimate(state: &GameState, k: &Knowledge, mode: Mode, samples: usize, seed: u64) -> Verdict {
    let mut rng = Rng::new(seed);
    let mut total = 0.0;
    let mut done = 0usize;
    for _ in 0..samples {
        if let Some(hands) = sample_world(state, k, &mut rng) {
            let mut pips = [0u32; 4];
            for (i, h) in hands.iter().enumerate() {
                pips[i] = h.iter().map(|t| t.pips() as u32).sum();
            }
            total += mode.value(Player::ME, Finish::Blocked { pips });
            done += 1;
        }
    }
    if done == 0 {
        Verdict::Unknown
    } else {
        Verdict::Chance(total / done as f64)
    }
}

/// Judges a blocked round by sampling the hidden tiles.
pub fn analyze(state: &GameState, mode: Mode, samples: usize, seed: u64) -> Analysis {
    let k = Knowledge::from_state(state);
    let my_pips: u32 = state.my_hand().iter().map(|t| t.pips() as u32).sum();

    let mut bounds = [(0u32, 0u32); 4];
    let mut remaining = [0usize; 4];
    for p in Player::all() {
        remaining[p.index()] = k.remaining(p);
        bounds[p.index()] = if p == Player::ME {
            (my_pips, my_pips)
        } else {
            pip_bounds(&k, p)
        };
    }

    let verdict = match bounds_verdict(mode, &bounds) {
        Some(v) => v,
        None => estimate(state, &k, mode, samples, seed),
    };
    Analysis {
        my_pips,
        bounds,
        remaining,
        verdict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_prove_a_sure_win() {
        let bounds = [(15, 15), (30, 50), (36, 60), (30, 55)];
        assert_eq!(bounds_verdict(Mode::Solo, &bounds), Some(Verdict::SureWin));
        assert_eq!(bounds_verdict(Mode::Duo, &bounds), Some(Verdict::SureWin));
    }

    #[test]
    fn bounds_prove_a_sure_loss_in_solo_mode() {
        let bounds = [(15, 15), (3, 10), (20, 40), (30, 55)];
        assert_eq!(bounds_verdict(Mode::Solo, &bounds), Some(Verdict::SureLoss));
    }

    #[test]
    fn duo_bounds_account_for_partner() {
        // Your partner could have 3 pips, so an opponent with at most 10 is not a certain winner.
        let uncertain_bounds = [(15, 15), (3, 10), (3, 30), (30, 55)];
        assert_eq!(bounds_verdict(Mode::Duo, &uncertain_bounds), None);
        // Your partner has at least 12 pips, while P1 is certainly below 12.
        let losing_bounds = [(15, 15), (3, 10), (12, 30), (30, 55)];
        assert_eq!(
            bounds_verdict(Mode::Duo, &losing_bounds),
            Some(Verdict::SureLoss)
        );
    }

    #[test]
    fn low_pip_total_wins_when_board_is_blocked() {
        let g = crate::state::blocked_game();
        assert!(g.is_over());
        let a = analyze(&g, Mode::Solo, 50, 1);
        assert_eq!(a.my_pips, 15);
        assert_eq!(a.remaining[1], 4);
        assert_eq!(a.verdict, Verdict::SureWin);
    }
}
