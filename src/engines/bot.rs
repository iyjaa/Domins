use crate::board::{Board, Side};
use crate::player::Player;
use crate::rng::Rng;
use crate::state::GameState;
use crate::tile::Tile;
use std::fmt;
use std::str::FromStr;

/// Jumlah titik seluruh 28 batu.
const TOTAL_PIPS: i32 = 168;
/// Tiap angka ada di 7 batu (balak dihitung sekali).
const TILES_PER_NUMBER: u8 = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Policy {
    /// Selalu membuang batu bertitik terbanyak.
    Greedy,
    /// Seperti Greedy, tapi menimbang untung rugi menutup meja.
    LockAware,
}

impl fmt::Display for Policy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Policy::Greedy => write!(f, "greedy"),
            Policy::LockAware => write!(f, "kunci"),
        }
    }
}

impl FromStr for Policy {
    type Err = String;

    fn from_str(s: &str) -> Result<Policy, String> {
        match s.trim().to_lowercase().as_str() {
            "greedy" | "biasa" => Ok(Policy::Greedy),
            "kunci" | "lock" => Ok(Policy::LockAware),
            _ => Err("kebijakan harus greedy atau kunci".to_string()),
        }
    }
}

/// Yang boleh dilihat pemain saat memilih langkah.
/// Isi tangan pemain lain tidak boleh dibaca, hanya jumlah batunya.
pub struct View<'a> {
    pub board: Board,
    pub me: Player,
    pub hands: &'a [Vec<Tile>; 4],
    /// Per angka: berapa batu bermuatan angka itu yang sudah keluar.
    pub played_count: [u8; 7],
    pub played_pips: u32,
}

/// Mencatat satu batu yang keluar.
pub fn note_played(count: &mut [u8; 7], pips: &mut u32, tile: Tile) {
    count[tile.low() as usize] += 1;
    if !tile.is_double() {
        count[tile.high() as usize] += 1;
    }
    *pips += tile.pips() as u32;
}

/// Ringkasan batu yang sudah keluar di sebuah permainan.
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

/// Keluarkan batu dengan titik terbanyak, seri dipilih acak.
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

    // Perkiraan titik sisa tiap lawan, hanya dari informasi publik:
    // titik yang belum terlihat dibagi rata menurut jumlah batu mereka.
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
    let mut min_other = f64::MAX;
    for p in Player::all() {
        if p == view.me {
            continue;
        }
        let n = view.hands[p.index()].len();
        if n > 0 {
            min_other = min_other.min(avg * n as f64);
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

        if own.len() == 1 {
            score += 1000.0; // batu terakhir: langsung menang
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
                if (my_after as f64) < min_other {
                    score += 100.0; // menutup meja menguntungkanku
                } else {
                    score -= 100.0; // menutup meja merugikanku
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

    /// Angka 4 sudah keluar 6 batu, jadi satu lagi akan mematikannya.
    fn view(board: Board, hands: &[Vec<Tile>; 4], pips: u32) -> View<'_> {
        View {
            board,
            me: Player::ME,
            hands,
            played_count: [0, 0, 0, 0, 6, 0, 0],
            played_pips: pips,
        }
    }

    fn papan() -> Board {
        let mut b = Board::new();
        b.place(t(0, 4), Side::Left).unwrap(); // ujung 0 | 4
        b
    }

    #[test]
    fn greedy_memilih_titik_terbanyak() {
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
    fn sadar_kunci_menghindari_kunci_saat_titik_besar() {
        let h = hands(vec![t(0, 4), t(6, 6)]);
        let b = papan();
        let v = view(b, &h, 148);
        let moves = b.legal_moves(&h[0]);
        let mut rng = Rng::new(1);
        // Kiri membuat 4 | 4 (terkunci) dengan sisa 6-6 yang berat. Kanan aman.
        assert_eq!(
            choose(Policy::LockAware, &v, &moves, &mut rng),
            Some((t(0, 4), Side::Right))
        );
    }

    #[test]
    fn sadar_kunci_mengunci_saat_titik_kecil() {
        let h = hands(vec![t(0, 4), t(0, 0)]);
        let b = papan();
        let v = view(b, &h, 100);
        let moves = b.legal_moves(&h[0]);
        let mut rng = Rng::new(1);
        // Sisa hanya 0-0 (titik 0), jadi menutup meja menguntungkan.
        assert_eq!(
            choose(Policy::LockAware, &v, &moves, &mut rng),
            Some((t(0, 4), Side::Left))
        );
    }

    #[test]
    fn catatan_batu_keluar() {
        let mut count = [0u8; 7];
        let mut pips = 0u32;
        note_played(&mut count, &mut pips, t(4, 4));
        note_played(&mut count, &mut pips, t(0, 4));
        assert_eq!(count, [1, 0, 0, 0, 2, 0, 0]);
        assert_eq!(pips, 12);
    }

    #[test]
    fn baca_kebijakan() {
        assert_eq!("greedy".parse::<Policy>(), Ok(Policy::Greedy));
        assert_eq!("Kunci".parse::<Policy>(), Ok(Policy::LockAware));
        assert!("acak".parse::<Policy>().is_err());
    }
}
