//! Win chance of a dealt hand.
//!
//! [`hand_chance`] answers "how good are these seven tiles?" before the round
//! starts. It deals the other tiles at random many times and lets
//! [`LockAware`](crate::policy::LockAware) play all four seats.
//!
//! Compare `chance` with `baseline`, the average without looking at the tiles.
//!
//! ```
//! use domins::hand_score::hand_chance;
//! use domins::mode::Mode;
//! use domins::player::Player;
//! use domins::rules::OpeningRule;
//! use domins::tile::Tile;
//!
//! fn main() -> Result<(), String> {
//!     let hand: Vec<Tile> = ["00", "12", "34", "56", "11", "22", "33"]
//!         .iter()
//!         .map(|text| text.parse())
//!         .collect::<Result<_, _>>()?;
//!     let score = hand_chance(&hand, Player::ME, Mode::Duo, OpeningRule::Free, 200, 1)
//!         .expect("a valid hand");
//!     assert_eq!(score.baseline, 0.5);
//!     assert!(score.chance >= 0.0 && score.chance <= 1.0);
//!     Ok(())
//! }
//! ```
//!
//! It returns `None` for a hand that is not seven different tiles, for zero
//! samples, or when the opening rule makes the hand impossible.

use crate::mode::Mode;
use crate::player::Player;
use crate::policy;
use crate::rng::Rng;
use crate::rules::OpeningRule;
use crate::sim::{SimConfig, play_game};
use crate::tile::Tile;

/// Estimated strength of a hand at the start of a round.
#[derive(Clone, Copy, Debug)]
pub struct HandScore {
    /// Estimated win chance, from 0.0 to 1.0.
    pub chance: f64,
    /// Average win chance without seeing the tiles (25% solo, 50% duo).
    pub baseline: f64,
    /// Standard error of the estimate.
    pub error: f64,
    /// Number of sampled deals.
    pub samples: usize,
}

/// Estimates the win chance from your hand. Opponents' tiles are sampled,
/// then a full round is played with lock-aware bots for all players.
/// Returns None if the hand or opening move is invalid.
pub fn hand_chance(
    hand: &[Tile],
    first: Player,
    mode: Mode,
    rule: OpeningRule,
    samples: usize,
    seed: u64,
) -> Option<HandScore> {
    if hand.len() != 7 || samples == 0 {
        return None;
    }
    for (i, t) in hand.iter().enumerate() {
        if hand[..i].contains(t) {
            return None;
        }
    }

    // If the opening requires a specific tile (0-0) and another player starts,
    // that tile must be in their hand and cannot be in yours.
    let forced: Option<Tile> = match rule {
        OpeningRule::MustPlay(t) if first != Player::ME => Some(t),
        _ => None,
    };
    if let Some(t) = forced {
        if hand.contains(&t) {
            return None;
        }
    }

    let rest: Vec<Tile> = Tile::all()
        .into_iter()
        .filter(|t| !hand.contains(t) && Some(*t) != forced)
        .collect();

    let cfg = SimConfig {
        games: samples,
        mode,
        worlds: 0,
        engine_policy: &policy::LockAware,
        opponent_policy: &policy::LockAware,
        seed,
        rule,
    };

    let mut rng = Rng::new(seed);
    let mut total = 0.0;
    for g in 0..samples {
        let mut pool = rest.clone();
        rng.shuffle(&mut pool);

        let mut hands: [Vec<Tile>; 4] = [hand.to_vec(), Vec::new(), Vec::new(), Vec::new()];
        if let Some(t) = forced {
            hands[first.index()].push(t);
        }
        for p in Player::all() {
            if p == Player::ME {
                continue;
            }
            while hands[p.index()].len() < 7 {
                match pool.pop() {
                    Some(t) => hands[p.index()].push(t),
                    None => break,
                }
            }
        }

        let game_seed = seed
            .wrapping_add((g as u64).wrapping_mul(7919))
            .wrapping_add(1);
        total += play_game(&cfg, &hands, first, false, game_seed);
    }

    let chance = total / samples as f64;
    let error = (chance * (1.0 - chance) / samples as f64).sqrt();
    let baseline = match mode {
        Mode::Duo => 0.5,
        Mode::Solo => 0.25,
    };
    Some(HandScore {
        chance,
        baseline,
        error,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    fn sample_hand() -> Vec<Tile> {
        vec![
            t(0, 1),
            t(1, 1),
            t(2, 3),
            t(3, 3),
            t(4, 5),
            t(5, 6),
            t(6, 6),
        ]
    }

    #[test]
    fn chance_is_within_range() {
        for mode in [Mode::Duo, Mode::Solo] {
            let s =
                hand_chance(&sample_hand(), Player::ME, mode, OpeningRule::Free, 200, 5).unwrap();
            assert!((0.0..=1.0).contains(&s.chance));
            assert_eq!(s.samples, 200);
        }
    }

    #[test]
    fn same_seed_produces_same_results() {
        let a = hand_chance(
            &sample_hand(),
            Player::ME,
            Mode::Solo,
            OpeningRule::Free,
            100,
            9,
        )
        .unwrap();
        let b = hand_chance(
            &sample_hand(),
            Player::ME,
            Mode::Solo,
            OpeningRule::Free,
            100,
            9,
        )
        .unwrap();
        assert_eq!(a.chance, b.chance);
    }

    #[test]
    fn rejects_invalid_hands() {
        let six_tiles = sample_hand()[..6].to_vec();
        assert!(
            hand_chance(&six_tiles, Player::ME, Mode::Solo, OpeningRule::Free, 10, 1).is_none()
        );
        let mut duplicate_tiles = sample_hand();
        duplicate_tiles[1] = duplicate_tiles[0];
        assert!(
            hand_chance(
                &duplicate_tiles,
                Player::ME,
                Mode::Solo,
                OpeningRule::Free,
                10,
                1
            )
            .is_none()
        );
    }

    #[test]
    fn required_opening_tile_is_assigned_correctly() {
        let zero_zero = t(0, 0);
        let rule = OpeningRule::MustPlay(zero_zero);
        let mut hand_with_required_tile = sample_hand();
        hand_with_required_tile[0] = zero_zero; // replace 0-1 with 0-0
        let first_player = Player::all()[1];
        // You hold 0-0 but another player starts: impossible.
        assert!(
            hand_chance(
                &hand_with_required_tile,
                first_player,
                Mode::Solo,
                rule,
                10,
                1
            )
            .is_none()
        );
        // You do not hold 0-0 and another player starts: valid.
        assert!(hand_chance(&sample_hand(), first_player, Mode::Solo, rule, 20, 1).is_some());
        // You hold 0-0 and start: valid.
        assert!(
            hand_chance(
                &hand_with_required_tile,
                Player::ME,
                Mode::Solo,
                rule,
                20,
                1
            )
            .is_some()
        );
    }
}
