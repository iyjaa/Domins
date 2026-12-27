use super::Policy;
use crate::board::Side;
use crate::bot::{View, note_played};
use crate::player::Player;
use crate::rng::Rng;
use crate::tile::Tile;

/// Total pips across all 28 tiles.
const TOTAL_PIPS: i32 = 168;
/// Each number appears on 7 tiles (doubles are counted once).
const TILES_PER_NUMBER: u8 = 7;
/// How much LockAware values each tile that stays playable.
const OPTION_WEIGHT: f64 = 4.0;
/// Bonus per board end that an opponent is known not to have.
const BLOCK_WEIGHT: f64 = 4.0;
/// Bonus per board end showing a number my partner opened.
const PARTNER_WEIGHT: f64 = 6.0;

/// Like Greedy, but considers the costs and benefits of blocking the board.
#[derive(Debug)]
pub struct LockAware;

impl Policy for LockAware {
    fn name(&self) -> &'static str {
        "lock-aware"
    }

    fn aliases(&self) -> &'static [&'static str] {
        &["kunci", "lock"]
    }

    fn label(&self) -> &'static str {
        crate::i18n::msg().policy_lock
    }

    fn choose(&self, view: &View, moves: &[(Tile, Side)], rng: &mut Rng) -> Option<(Tile, Side)> {
        let own = view.own_hand();
        let own_pips: i32 = own.iter().map(|t| t.pips() as i32).sum();

        // Estimate each opponent's remaining pips using only public information:
        // unseen pips are distributed evenly according to their tile counts.
        let mut other_tiles = 0usize;
        for p in Player::all() {
            if p != view.me {
                other_tiles += view.hand_size(p);
            }
        }
        let unseen_pips = (TOTAL_PIPS - view.played_pips as i32 - own_pips).max(0) as f64;
        let avg = if other_tiles > 0 {
            unseen_pips / other_tiles as f64
        } else {
            0.0
        };
        // Lowest estimated pips among teammates and among opponents.
        let mut min_partner = f64::MAX;
        let mut min_opponent = f64::MAX;
        for p in Player::all() {
            let n = view.hand_size(p);
            if p == view.me || n == 0 {
                continue;
            }
            let estimate = avg * n as f64;
            if view.mode.allies(view.me, p) {
                min_partner = min_partner.min(estimate);
            } else {
                min_opponent = min_opponent.min(estimate);
            }
        }

        let mut best: Option<(Tile, Side)> = None;
        let mut best_score = f64::MIN;
        let mut ties = 0usize;

        for &(tile, side) in moves {
            let mut board = view.board;
            if board.place(tile, side).is_err() {
                continue;
            }
            let my_after = own_pips - tile.pips() as i32;
            let mut score = tile.pips() as f64;

            // Prefer moves that leave more of my own tiles playable next turn.
            let options = own
                .iter()
                .filter(|&&t| t != tile && !board.legal_moves(&[t]).is_empty())
                .count();
            score += OPTION_WEIGHT * options as f64;

            // Teamwork: keep my partner's numbers open and press opponents' passes.
            if let Some((l, r)) = board.ends() {
                for p in Player::all() {
                    if p == view.me {
                        continue;
                    }
                    let (bits, weight) = if view.mode.allies(view.me, p) {
                        (view.memory.opened(p), PARTNER_WEIGHT)
                    } else {
                        (view.memory.passed(p), BLOCK_WEIGHT)
                    };
                    for end in [l, r] {
                        if bits & (1 << end) != 0 {
                            score += weight;
                        }
                    }
                }
            }

            if own.len() == 1 {
                score += 1000.0; // Last tile: immediate win.
            } else {
                let mut count = view.played_count;
                let mut pips = view.played_pips;
                note_played(&mut count, &mut pips, tile);
                let locked = match board.ends() {
                    Some((l, r)) => {
                        count[l as usize] >= TILES_PER_NUMBER
                            && count[r as usize] >= TILES_PER_NUMBER
                    }
                    None => false,
                };
                if locked {
                    if (my_after as f64).min(min_partner) < min_opponent {
                        score += 100.0; // Blocking the board benefits my side.
                    } else {
                        score -= 100.0; // Blocking the board hurts my side.
                    }
                }
            }

            if score > best_score {
                best = Some((tile, side));
                best_score = score;
                ties = 1;
            } else if score == best_score {
                ties += 1;
                if rng.below(ties) == 0 {
                    best = Some((tile, side));
                }
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::bot::Memory;
    use crate::mode::Mode;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    fn hands(mine: Vec<Tile>) -> [Vec<Tile>; 4] {
        [mine, vec![t(1, 1)], vec![t(2, 2)], vec![t(3, 3)]]
    }

    /// Six tiles containing 4 have been played, so one more will block it.
    fn view(board: Board, hands: &[Vec<Tile>; 4], pips: u32) -> View<'_> {
        View::new(
            Mode::Solo,
            board,
            Player::ME,
            hands,
            [0, 0, 0, 0, 6, 0, 0],
            pips,
            Memory::default(),
        )
    }

    fn empty_board() -> Board {
        let mut b = Board::new();
        b.place(t(0, 4), Side::Left).unwrap(); // Ends: 0 | 4.
        b
    }

    #[test]
    fn lock_aware_avoids_blocking_with_high_pips() {
        let h = hands(vec![t(0, 4), t(6, 6)]);
        let b = empty_board();
        let v = view(b, &h, 148);
        let moves = b.legal_moves(&h[0]);
        let mut rng = Rng::new(1);
        // Left creates a blocked 4 | 4 with the high-pip 6-6 remaining. Right is safe.
        assert_eq!(
            LockAware.choose(&v, &moves, &mut rng),
            Some((t(0, 4), Side::Right))
        );
    }

    #[test]
    fn lock_aware_blocks_with_low_pips() {
        let h = hands(vec![t(0, 4), t(0, 0)]);
        let b = empty_board();
        let v = view(b, &h, 100);
        let moves = b.legal_moves(&h[0]);
        let mut rng = Rng::new(1);
        // Only 0-0 (0 pips) remains, so blocking the board is beneficial.
        assert_eq!(
            LockAware.choose(&v, &moves, &mut rng),
            Some((t(0, 4), Side::Left))
        );
    }

    #[test]
    fn lock_aware_counts_partner_in_duo() {
        // I keep 6-6, but my partner holds far fewer tiles than the opponents.
        let many = vec![t(1, 1); 6];
        let h = [vec![t(0, 4), t(6, 6)], many.clone(), vec![t(2, 2)], many];
        let b = empty_board();
        let mut v = view(b, &h, 100);
        v.mode = Mode::Duo;
        let moves = b.legal_moves(&h[0]);
        let mut rng = Rng::new(1);
        assert_eq!(
            LockAware.choose(&v, &moves, &mut rng),
            Some((t(0, 4), Side::Left))
        );
    }

    #[test]
    fn lock_aware_follows_partner() {
        let h = hands(vec![t(0, 1), t(4, 5)]);
        let b = empty_board();
        let mut v = view(b, &h, 100);
        v.mode = Mode::Duo;
        // My partner (P3) opened 5, so playing 4-5 keeps it on the board.
        v.memory.led[2] = 1 << 5;
        let moves = b.legal_moves(&h[0]);
        let mut rng = Rng::new(1);
        assert_eq!(
            LockAware.choose(&v, &moves, &mut rng),
            Some((t(4, 5), Side::Right))
        );
    }
}
