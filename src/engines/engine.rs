//! Move recommendations.
//!
//! For your turn, [`Engine::advise`] works like this:
//!
//! 1. Guess the hidden hands so that they agree with every pass (one "world").
//! 2. Play each of your legal moves in that same world to the end of the round.
//! 3. Repeat until the [`Budget`] runs out, then rank the moves by win share.
//!
//! The answer is an [`Advice`]: nothing to play, one forced move, or a ranked
//! list of [`Scored`] moves. The estimate depends on how well the chosen
//! [`Policy`](crate::policy::Policy) matches the real players. The worlds are
//! also not sampled perfectly uniformly, so use the numbers to compare moves
//! rather than as exact odds.
//!
//! The same seed gives the same result only if `max_worlds`, not the time limit,
//! ends the search.
//!
//! See the [user guide](crate::guide::user) for a complete example.

use crate::board::{Board, Side};
use crate::bot::{self, Memory, View};
use crate::knowledge::Knowledge;
use crate::mode::{Finish, Mode};
use crate::player::Player;
use crate::policy::{self, PolicyRef};
use crate::rng::Rng;
use crate::state::GameState;
use crate::tile::Tile;
use std::time::{Duration, Instant};

const MAX_SAMPLE_TRIES: usize = 30;
const MAX_STEPS: usize = 200;

type Hands = [Vec<Tile>; 4];

/// Engine work limits: stop when time expires or enough worlds are sampled.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// Stop sampling once this much time has passed.
    pub time: Duration,
    /// Stop sampling after this many worlds.
    pub max_worlds: usize,
}

impl Default for Budget {
    fn default() -> Budget {
        Budget {
            time: Duration::from_millis(1000),
            max_worlds: 20_000,
        }
    }
}

/// One candidate move and what the simulations measured for it.
#[derive(Clone, Copy, Debug)]
pub struct Scored {
    /// Tile to play.
    pub tile: Tile,
    /// End of the board to play it on.
    pub side: Side,
    /// Estimated win chance, from 0.0 to 1.0.
    pub score: f64,
    /// Standard error of `score`. Gaps smaller than this may be noise.
    pub std_error: f64,
    /// Share of worlds where the next player passes right after this move.
    pub next_pass_rate: f64,
    /// Share of worlds where this move leads to a blocked board.
    pub locked_rate: f64,
}

/// What happened in one simulated round.
#[derive(Clone, Copy, Default)]
struct Outcome {
    value: f64,
    next_passed: bool,
    locked: bool,
}

/// Result of [`Engine::advise`].
#[derive(Clone, Debug)]
pub enum Advice {
    /// No legal moves are available.
    MustPass,
    /// Only one move is available, so evaluation is skipped.
    OnlyMove(Tile, Side),
    /// Two or more moves, ordered from highest to lowest score.
    Ranked {
        /// Candidate moves, best first.
        options: Vec<Scored>,
        /// Number of worlds that were sampled.
        worlds: usize,
    },
}

/// Recommends moves by Monte Carlo sampling.
///
/// Each sampled "world" is one possible split of the unseen tiles that agrees
/// with the recorded passes. Every candidate move is played out in the same
/// worlds, so the comparison is fair.
pub struct Engine {
    mode: Mode,
    budget: Budget,
    policy: PolicyRef,
    rng: Rng,
}

impl Engine {
    /// Creates an engine. It models players with [`Greedy`](crate::policy::Greedy)
    /// until [`Engine::with_policy`] is called.
    pub fn new(mode: Mode, budget: Budget, seed: u64) -> Engine {
        Engine {
            mode,
            budget,
            policy: &policy::Greedy,
            rng: Rng::new(seed),
        }
    }

    /// How the engine models other players during simulations.
    pub fn with_policy(mut self, policy: PolicyRef) -> Engine {
        self.policy = policy;
        self
    }

    /// Ranks the legal moves for your turn.
    ///
    /// # Errors
    ///
    /// Fails if the round is over or it is not your turn.
    pub fn advise(&mut self, state: &GameState) -> Result<Advice, String> {
        if state.is_over() {
            return Err(crate::i18n::msg().err_game_over.to_string());
        }
        if state.current_player() != Player::ME {
            return Err(crate::i18n::msg().err_not_your_turn.to_string());
        }

        let moves = state.legal_moves(&state.my_hand());
        match moves.as_slice() {
            [] => return Ok(Advice::MustPass),
            [(tile, side)] => return Ok(Advice::OnlyMove(*tile, *side)),
            _ => {}
        }

        let knowledge = Knowledge::from_state(state);
        let (count0, pips0) = bot::played_summary(state);
        let started = Instant::now();
        // Sum of values, sum of squares, next passes, and locked rounds.
        let mut totals = vec![[0.0f64; 4]; moves.len()];
        let mut worlds = 0usize;

        while let Some(hands) = sample_world(state, &knowledge, &mut self.rng) {
            // Evaluate all moves in the same worlds for a fair comparison.
            for (i, &mv) in moves.iter().enumerate() {
                let o = rollout(
                    self.mode,
                    self.policy,
                    state.board(),
                    &hands,
                    count0,
                    pips0,
                    Memory::from_state(state),
                    mv,
                    &mut self.rng,
                );
                let t = &mut totals[i];
                t[0] += o.value;
                t[1] += o.value * o.value;
                t[2] += f64::from(u8::from(o.next_passed));
                t[3] += f64::from(u8::from(o.locked));
            }
            worlds += 1;
            if worlds >= self.budget.max_worlds || started.elapsed() >= self.budget.time {
                break;
            }
        }

        if worlds == 0 {
            return Err(crate::i18n::msg().err_inconsistent_state.to_string());
        }

        let mut options: Vec<Scored> = moves
            .iter()
            .enumerate()
            .map(|(i, &(tile, side))| {
                let n = worlds as f64;
                let [sum, squares, passes, locked] = totals[i];
                let score = sum / n;
                Scored {
                    tile,
                    side,
                    score,
                    std_error: ((squares / n - score * score).max(0.0) / n).sqrt(),
                    next_pass_rate: passes / n,
                    locked_rate: locked / n,
                }
            })
            .collect();
        options.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(Advice::Ranked { options, worlds })
    }
}

/// Samples one "world": distributes unseen tiles to the other three players
/// based on their remaining tile counts and pass information. This is an
/// approximation rather than a perfectly uniform sample, but is sufficient
/// for comparing moves.
pub(crate) fn sample_world(state: &GameState, k: &Knowledge, rng: &mut Rng) -> Option<Hands> {
    for _ in 0..MAX_SAMPLE_TRIES {
        let mut tiles: Vec<Tile> = k.unseen().to_vec();
        rng.shuffle(&mut tiles);
        // Assign tiles with the fewest possible owners first.
        tiles.sort_by_key(|&t| Player::all().iter().filter(|&&p| k.can_hold(p, t)).count());

        let mut hands: Hands = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        let mut ok = true;

        for t in tiles {
            let mut free = [0usize; 4];
            let mut total = 0usize;
            for p in Player::all() {
                if k.can_hold(p, t) {
                    let room = k.remaining(p).saturating_sub(hands[p.index()].len());
                    free[p.index()] = room;
                    total += room;
                }
            }
            if total == 0 {
                ok = false;
                break;
            }
            // Choose a player with probability proportional to their remaining capacity.
            let mut r = rng.below(total);
            for p in Player::all() {
                let room = free[p.index()];
                if r < room {
                    hands[p.index()].push(t);
                    break;
                }
                r -= room;
            }
        }

        if ok {
            hands[Player::ME.index()] = state.my_hand();
            return Some(hands);
        }
    }
    None
}

fn remove_tile(hand: &mut Vec<Tile>, tile: Tile) -> bool {
    match hand.iter().position(|&t| t == tile) {
        Some(i) => {
            hand.swap_remove(i);
            true
        }
        None => false,
    }
}

/// Plays one round to completion, starting with your `first` move.
/// All players (including you afterward) use `policy`.
#[allow(clippy::too_many_arguments)]
fn rollout(
    mode: Mode,
    policy: PolicyRef,
    start_board: Board,
    start_hands: &Hands,
    start_count: [u8; 7],
    start_pips: u32,
    start_memory: Memory,
    first: (Tile, Side),
    rng: &mut Rng,
) -> Outcome {
    let me = Player::ME;
    let mut board = start_board;
    let mut hands = start_hands.clone();
    let mut count = start_count;
    let mut pips = start_pips;
    let mut memory = start_memory;

    if board.place(first.0, first.1).is_err() || !remove_tile(&mut hands[me.index()], first.0) {
        return Outcome::default(); // Should not happen.
    }
    bot::note_played(&mut count, &mut pips, first.0);
    memory.note_play(me, start_board, board);
    if hands[me.index()].is_empty() {
        return Outcome {
            value: mode.value(me, Finish::Emptied(me)),
            ..Outcome::default()
        };
    }

    let mut turn = me.next();
    let mut passes = 0;
    let next_passed = board.legal_moves(&hands[turn.index()]).is_empty();
    let done = |value, locked| Outcome {
        value,
        next_passed,
        locked,
    };
    for _ in 0..MAX_STEPS {
        let moves = board.legal_moves(&hands[turn.index()]);
        let choice = {
            let view = View::new(mode, board, turn, &hands, count, pips, memory);
            policy.choose(&view, &moves, rng)
        };
        match choice {
            None => {
                memory.note_pass(turn, board);
                passes += 1;
                if passes >= 4 {
                    return done(mode.value(me, Finish::from_hands(&hands)), true);
                }
            }
            Some((tile, side)) => {
                passes = 0;
                let before = board;
                if board.place(tile, side).is_err() || !remove_tile(&mut hands[turn.index()], tile)
                {
                    return Outcome::default(); // Should not happen.
                }
                memory.note_play(turn, before, board);
                bot::note_played(&mut count, &mut pips, tile);
                if hands[turn.index()].is_empty() {
                    return done(mode.value(me, Finish::Emptied(turn)), false);
                }
            }
        }
        turn = turn.next();
    }
    done(mode.value(me, Finish::from_hands(&hands)), true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::Action;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    fn p(n: u8) -> Player {
        Player::all()[n as usize]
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

    fn small_budget() -> Budget {
        Budget {
            time: Duration::from_secs(10),
            max_worlds: 50,
        }
    }

    /// Rollout with a regular bot and an empty played-tile summary.
    fn main_rollout(
        mode: Mode,
        b: Board,
        hands: &Hands,
        first: (Tile, Side),
        rng: &mut Rng,
    ) -> f64 {
        rollout(
            mode,
            &policy::Greedy,
            b,
            hands,
            [0; 7],
            0,
            Memory::default(),
            first,
            rng,
        )
        .value
    }

    #[test]
    fn ranks_all_tiles_on_first_turn() {
        let g = GameState::new(&sample_hand(), Player::ME).unwrap();
        let mut e = Engine::new(Mode::Duo, small_budget(), 7);
        match e.advise(&g).unwrap() {
            Advice::Ranked { options, worlds } => {
                assert_eq!(options.len(), 7);
                assert_eq!(worlds, 50);
                for w in options.windows(2) {
                    assert!(w[0].score >= w[1].score);
                }
                for o in &options {
                    assert!((0.0..=1.0).contains(&o.score));
                }
            }
            other => panic!("harus Ranked, dapat {:?}", other),
        }
    }

    #[test]
    fn lock_aware_bot_also_provides_advice() {
        let g = GameState::new(&sample_hand(), Player::ME).unwrap();
        let mut e = Engine::new(Mode::Solo, small_budget(), 5).with_policy(&policy::LockAware);
        assert!(matches!(e.advise(&g).unwrap(), Advice::Ranked { .. }));
    }

    #[test]
    fn skips_evaluation_for_single_move() {
        let mut g = GameState::new(&sample_hand(), p(1)).unwrap();
        g.apply(Action::Play(t(0, 0), Side::Left)).unwrap(); // P1, ends: 0 | 0.
        g.apply(Action::Pass).unwrap(); // P2.
        g.apply(Action::Pass).unwrap(); // P3.
        let mut e = Engine::new(Mode::Solo, small_budget(), 1);
        match e.advise(&g).unwrap() {
            Advice::OnlyMove(tile, side) => {
                assert_eq!(tile, t(0, 1));
                assert_eq!(side, Side::Left);
            }
            other => panic!("harus OnlyMove, dapat {:?}", other),
        }
    }

    #[test]
    fn must_pass_when_no_moves_are_available() {
        let hand = vec![
            t(0, 0),
            t(0, 1),
            t(0, 2),
            t(0, 3),
            t(0, 4),
            t(1, 1),
            t(1, 2),
        ];
        let mut g = GameState::new(&hand, p(1)).unwrap();
        g.apply(Action::Play(t(5, 5), Side::Left)).unwrap(); // Ends: 5 | 5.
        g.apply(Action::Pass).unwrap();
        g.apply(Action::Pass).unwrap();
        let mut e = Engine::new(Mode::Duo, small_budget(), 1);
        assert!(matches!(e.advise(&g).unwrap(), Advice::MustPass));
    }

    #[test]
    fn rejects_advice_out_of_turn() {
        let g = GameState::new(&sample_hand(), p(1)).unwrap();
        let mut e = Engine::new(Mode::Duo, small_budget(), 1);
        assert!(e.advise(&g).is_err());
    }

    #[test]
    fn sampled_world_respects_passes() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        g.apply(Action::Pass).unwrap(); // P1 passes; has no 6.
        let k = Knowledge::from_state(&g);
        let mut rng = Rng::new(3);
        for _ in 0..20 {
            let h = sample_world(&g, &k, &mut rng).unwrap();
            assert!(h[1].iter().all(|x| !x.fits(6)));
            assert_eq!(h[0].len(), 6);
            assert_eq!(h[1].len(), 7);
            assert_eq!(h[2].len(), 7);
            assert_eq!(h[3].len(), 7);
        }
    }

    #[test]
    fn playing_last_tile_wins_immediately() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap(); // Ends: 3 | 6.
        let hands: Hands = [vec![t(3, 5)], vec![], vec![], vec![]];
        let mut rng = Rng::new(1);
        assert_eq!(
            main_rollout(Mode::Duo, b, &hands, (t(3, 5), Side::Left), &mut rng),
            1.0
        );
        assert_eq!(
            main_rollout(Mode::Solo, b, &hands, (t(3, 5), Side::Left), &mut rng),
            1.0
        );
    }

    #[test]
    fn mode_changes_scoring() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap(); // Ends: 3 | 6.
        // After you play 3-5, the ends become 5 | 6.
        // P1 passes, then your partner (P2) plays their last tile, 5-5.
        let hands: Hands = [
            vec![t(3, 5), t(0, 0)],
            vec![t(1, 1)],
            vec![t(5, 5)],
            vec![t(2, 2)],
        ];
        let mut rng = Rng::new(1);
        let duo = main_rollout(Mode::Duo, b, &hands, (t(3, 5), Side::Left), &mut rng);
        let solo = main_rollout(Mode::Solo, b, &hands, (t(3, 5), Side::Left), &mut rng);
        assert_eq!(duo, 1.0);
        assert_eq!(solo, 0.0);
    }

    #[test]
    fn statistics_are_consistent() {
        let g = GameState::new(&sample_hand(), Player::ME).unwrap();
        let mut e = Engine::new(Mode::Duo, small_budget(), 7);
        let Ok(Advice::Ranked { options, worlds }) = e.advise(&g) else {
            panic!("expected a ranked list");
        };
        assert!(worlds > 0);
        assert!(options.windows(2).all(|w| w[0].score >= w[1].score));
        for o in options {
            for share in [o.score, o.next_pass_rate, o.locked_rate] {
                assert!((0.0..=1.0).contains(&share));
            }
        }
    }
}
