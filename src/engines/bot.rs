use crate::board::{Board, Side};
use crate::mode::Mode;
use crate::moves::Action;
use crate::player::Player;
use crate::rng::Rng;
use crate::state::GameState;
use crate::tile::Tile;
use std::fmt;
use std::str::FromStr;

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

/// Public information remembered from earlier turns, one bit per number.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Memory {
    /// Numbers each player has put on an end of the board.
    led: [u8; 4],
    /// Numbers each player passed on.
    lack: [u8; 4],
}

impl Memory {
    pub fn note_play(&mut self, player: Player, before: Board, after: Board) {
        if let Some((l, r)) = after.ends() {
            for end in [l, r] {
                if before.ends().is_none_or(|(a, b)| end != a && end != b) {
                    self.led[player.index()] |= 1 << end;
                }
            }
        }
    }

    pub fn note_pass(&mut self, player: Player, board: Board) {
        if let Some((l, r)) = board.ends() {
            self.lack[player.index()] |= (1 << l) | (1 << r);
        }
    }

    pub fn from_state(state: &GameState) -> Memory {
        let mut memory = Memory::default();
        let mut board = Board::new();
        for m in state.history() {
            match m.action {
                Action::Play(tile, side) => {
                    let before = board;
                    // History contains only validated moves.
                    let _ = board.place(tile, side);
                    memory.note_play(m.player, before, board);
                }
                Action::Pass => memory.note_pass(m.player, board),
            }
        }
        memory
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Policy {
    /// Always plays the tile with the highest pip count.
    Greedy,
    /// Like Greedy, but considers the costs and benefits of blocking the board.
    LockAware,
}

impl fmt::Display for Policy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Policy::Greedy => write!(f, "greedy"),
            Policy::LockAware => write!(f, "{}", crate::i18n::msg().policy_lock),
        }
    }
}

impl FromStr for Policy {
    type Err = String;

    fn from_str(s: &str) -> Result<Policy, String> {
        let value = s.trim();
        if value.eq_ignore_ascii_case("greedy") || value.eq_ignore_ascii_case("biasa") {
            Ok(Policy::Greedy)
        } else if value.eq_ignore_ascii_case(crate::i18n::msg().policy_lock)
            || ["kunci", "lock", "lock-aware"]
                .iter()
                .any(|alias| value.eq_ignore_ascii_case(alias))
        {
            Ok(Policy::LockAware)
        } else {
            Err(crate::i18n::msg().err_policy.to_string())
        }
    }
}

/// Information available to a player when choosing a move.
/// Other players' hands are hidden; only their tile counts are visible.
pub struct View<'a> {
    pub mode: Mode,
    pub board: Board,
    pub me: Player,
    pub hands: &'a [Vec<Tile>; 4],
    /// Number of played tiles containing each number.
    pub played_count: [u8; 7],
    pub played_pips: u32,
    pub memory: Memory,
}

/// Records a played tile.
pub fn note_played(count: &mut [u8; 7], pips: &mut u32, tile: Tile) {
    count[tile.low() as usize] += 1;
    if !tile.is_double() {
        count[tile.high() as usize] += 1;
    }
    *pips += tile.pips() as u32;
}

/// Summary of tiles played in a game.
pub fn played_summary(state: &GameState) -> ([u8; 7], u32) {
    let mut count = [0u8; 7];
    let mut pips = 0u32;
    for m in state.history() {
        if let Some(tile) = m.tile() {
            note_played(&mut count, &mut pips, tile);
        }
    }
    (count, pips)
}

pub fn choose(
    policy: Policy,
    view: &View,
    moves: &[(Tile, Side)],
    rng: &mut Rng,
) -> Option<(Tile, Side)> {
    match policy {
        Policy::Greedy => pick_greedy(moves, rng),
        Policy::LockAware => pick_lock_aware(view, moves, rng),
    }
}

/// Plays the tile with the highest pip count, breaking ties randomly.
fn pick_greedy(moves: &[(Tile, Side)], rng: &mut Rng) -> Option<(Tile, Side)> {
    let (&first, rest) = moves.split_first()?;
    let mut best = first;
    let mut best_pips = first.0.pips();
    let mut ties = 1usize;
    for &m in rest {
        let pips = m.0.pips();
        if pips > best_pips {
            best = m;
            best_pips = pips;
            ties = 1;
        } else if pips == best_pips {
            ties += 1;
            if rng.below(ties) == 0 {
                best = m;
            }
        }
    }
    Some(best)
}

fn pick_lock_aware(view: &View, moves: &[(Tile, Side)], rng: &mut Rng) -> Option<(Tile, Side)> {
    let own = &view.hands[view.me.index()];
    let own_pips: i32 = own.iter().map(|t| t.pips() as i32).sum();

    // Estimate each opponent's remaining pips using only public information:
    // unseen pips are distributed evenly according to their tile counts.
    let mut other_tiles = 0usize;
    for p in Player::all() {
        if p != view.me {
            other_tiles += view.hands[p.index()].len();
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
        let n = view.hands[p.index()].len();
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
                    (view.memory.led[p.index()], PARTNER_WEIGHT)
                } else {
                    (view.memory.lack[p.index()], BLOCK_WEIGHT)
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
                    count[l as usize] >= TILES_PER_NUMBER && count[r as usize] >= TILES_PER_NUMBER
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

#[cfg(test)]
mod tests {
    use super::*;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    fn hands(mine: Vec<Tile>) -> [Vec<Tile>; 4] {
        [mine, vec![t(1, 1)], vec![t(2, 2)], vec![t(3, 3)]]
    }

    /// Six tiles containing 4 have been played, so one more will block it.
    fn view(board: Board, hands: &[Vec<Tile>; 4], pips: u32) -> View<'_> {
        View {
            mode: Mode::Solo,
            board,
            me: Player::ME,
            hands,
            played_count: [0, 0, 0, 0, 6, 0, 0],
            played_pips: pips,
            memory: Memory::default(),
        }
    }

    fn empty_board() -> Board {
        let mut b = Board::new();
        b.place(t(0, 4), Side::Left).unwrap(); // Ends: 0 | 4.
        b
    }

    #[test]
    fn greedy_picks_highest_pip_tile() {
        let mut rng = Rng::new(1);
        let h = hands(vec![t(0, 1), t(5, 5)]);
        let v = view(Board::new(), &h, 0);
        let moves = [(t(0, 1), Side::Left), (t(5, 5), Side::Left)];
        assert_eq!(
            choose(Policy::Greedy, &v, &moves, &mut rng),
            Some((t(5, 5), Side::Left))
        );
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
            choose(Policy::LockAware, &v, &moves, &mut rng),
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
            choose(Policy::LockAware, &v, &moves, &mut rng),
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
            choose(Policy::LockAware, &v, &moves, &mut rng),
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
            choose(Policy::LockAware, &v, &moves, &mut rng),
            Some((t(4, 5), Side::Right))
        );
    }

    #[test]
    fn tracks_played_tiles() {
        let mut count = [0u8; 7];
        let mut pips = 0u32;
        note_played(&mut count, &mut pips, t(4, 4));
        note_played(&mut count, &mut pips, t(0, 4));
        assert_eq!(count, [1, 0, 0, 0, 2, 0, 0]);
        assert_eq!(pips, 12);
    }

    #[test]
    fn parses_policy() {
        assert_eq!("greedy".parse::<Policy>(), Ok(Policy::Greedy));
        assert_eq!("Kunci".parse::<Policy>(), Ok(Policy::LockAware));
        assert!("acak".parse::<Policy>().is_err());
    }
}
