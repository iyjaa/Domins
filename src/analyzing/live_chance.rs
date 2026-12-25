use crate::board::Board;
use crate::bot::{self, Memory, Policy, View};
use crate::engine::sample_world;
use crate::knowledge::Knowledge;
use crate::mode::{Finish, Mode};
use crate::player::Player;
use crate::rng::Rng;
use crate::state::GameState;
use crate::tile::Tile;

const MAX_STEPS: usize = 200;

/// Estimated win chance from the current game state.
#[derive(Clone, Copy, Debug)]
pub struct Chance {
    /// Win chance, from 0.0 to 1.0.
    pub value: f64,
    /// Standard error of the estimate.
    pub error: f64,
    pub samples: usize,
}

/// Number of consecutive passes at the end of the history.
fn trailing_passes(state: &GameState) -> usize {
    state
        .history()
        .iter()
        .rev()
        .take_while(|m| m.is_pass())
        .count()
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

fn blocked_finish(hands: &[Vec<Tile>; 4]) -> Finish {
    let mut pips = [0u32; 4];
    for (i, h) in hands.iter().enumerate() {
        pips[i] = h.iter().map(|t| t.pips() as u32).sum();
    }
    Finish::Blocked { pips }
}

/// Plays the rest of the round from the current state to completion.
/// All players, including you, use the `policy` bot.
fn play_out(
    state: &GameState,
    mode: Mode,
    policy: Policy,
    start_hands: &[Vec<Tile>; 4],
    rng: &mut Rng,
) -> f64 {
    let me = Player::ME;
    let rule = state.rule();
    let mut board: Board = state.board();
    let mut hands = start_hands.clone();
    let (mut count, mut pips) = bot::played_summary(state);
    let mut passes = trailing_passes(state);
    let mut memory = Memory::from_state(state);
    let mut turn = state.current_player();

    for _ in 0..MAX_STEPS {
        let mut moves = board.legal_moves(&hands[turn.index()]);
        if board.is_empty() {
            // The opening rule applies only while the board is empty.
            moves.retain(|(t, _)| rule.allows(*t));
        }
        let choice = {
            let view = View {
                mode,
                board,
                me: turn,
                hands: &hands,
                played_count: count,
                played_pips: pips,
                memory,
            };
            bot::choose(policy, &view, &moves, rng)
        };
        match choice {
            None => {
                memory.note_pass(turn, board);
                passes += 1;
                if passes >= 4 {
                    return mode.value(me, blocked_finish(&hands));
                }
            }
            Some((tile, side)) => {
                passes = 0;
                let before = board;
                if board.place(tile, side).is_err() || !remove_tile(&mut hands[turn.index()], tile)
                {
                    return 0.0; // Should not happen.
                }
                memory.note_play(turn, before, board);
                bot::note_played(&mut count, &mut pips, tile);
                if hands[turn.index()].is_empty() {
                    return mode.value(me, Finish::Emptied(turn));
                }
            }
        }
        turn = turn.next();
    }
    mode.value(me, blocked_finish(&hands))
}

/// Calculates your win chance from the current state.
/// Returns None if the round is over or the data is inconsistent.
pub fn current_chance(
    state: &GameState,
    mode: Mode,
    policy: Policy,
    samples: usize,
    seed: u64,
) -> Option<Chance> {
    if state.is_over() || samples == 0 {
        return None;
    }
    let k = Knowledge::from_state(state);
    let mut rng = Rng::new(seed);
    let mut total = 0.0;
    let mut done = 0usize;
    for _ in 0..samples {
        if let Some(hands) = sample_world(state, &k, &mut rng) {
            total += play_out(state, mode, policy, &hands, &mut rng);
            done += 1;
        }
    }
    if done == 0 {
        return None;
    }
    let value = total / done as f64;
    let error = (value * (1.0 - value) / done as f64).sqrt();
    Some(Chance {
        value,
        error,
        samples: done,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Side;
    use crate::moves::Action;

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
    fn chance_at_round_start() {
        let g = GameState::new(&sample_hand(), Player::ME).unwrap();
        for mode in [Mode::Duo, Mode::Solo] {
            let c = current_chance(&g, mode, Policy::LockAware, 100, 3).unwrap();
            assert!((0.0..=1.0).contains(&c.value));
            assert_eq!(c.samples, 100);
        }
    }

    #[test]
    fn chance_after_a_tile_is_played() {
        let mut g = GameState::new(&sample_hand(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        g.apply(Action::Play(t(4, 6), Side::Left)).unwrap(); // P1.
        let c = current_chance(&g, Mode::Solo, Policy::Greedy, 100, 3).unwrap();
        assert!((0.0..=1.0).contains(&c.value));
    }

    #[test]
    fn same_seed_produces_same_results() {
        let g = GameState::new(&sample_hand(), Player::ME).unwrap();
        let a = current_chance(&g, Mode::Solo, Policy::LockAware, 50, 7).unwrap();
        let b = current_chance(&g, Mode::Solo, Policy::LockAware, 50, 7).unwrap();
        assert_eq!(a.value, b.value);
    }

    #[test]
    fn completed_round_is_not_analyzed() {
        let hand = vec![
            t(0, 0),
            t(0, 1),
            t(0, 2),
            t(0, 3),
            t(0, 4),
            t(1, 1),
            t(1, 2),
        ];
        let mut g = GameState::new(&hand, Player::all()[1]).unwrap();
        g.apply(Action::Play(t(5, 5), Side::Left)).unwrap();
        for _ in 0..4 {
            g.apply(Action::Pass).unwrap();
        }
        assert!(g.is_over());
        assert!(current_chance(&g, Mode::Solo, Policy::Greedy, 10, 1).is_none());
    }
}
