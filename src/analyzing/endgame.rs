use crate::engine::sample_world;
use crate::knowledge::Knowledge;
use crate::mode::{Finish, Mode};
use crate::player::Player;
use crate::rng::Rng;
use crate::state::GameState;

/// Kesimpulan saat meja terkunci dan kartu diadu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    /// Titik terkecil lawan pun masih di atas titikmu.
    SureWin,
    /// Ada lawan yang titiknya pasti lebih kecil.
    SureLoss,
    /// Belum pasti. Isinya perkiraan peluang menang (0.0 sampai 1.0).
    Chance(f64),
    /// Data tidak konsisten, tidak bisa diperkirakan.
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Analysis {
    pub my_pips: u32,
    /// Per pemain: titik terkecil dan terbesar yang mungkin.
    pub bounds: [(u32, u32); 4],
    pub remaining: [usize; 4],
    pub verdict: Verdict,
}

/// Titik terkecil dan terbesar yang mungkin untuk pemain ini:
/// jumlah n batu terkecil dan n batu terbesar yang boleh ia pegang.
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

/// Kesimpulan pasti dari batas saja, tanpa mengacak.
fn bounds_verdict(mode: Mode, bounds: &[(u32, u32); 4]) -> Option<Verdict> {
    let me = Player::ME;
    let mine = bounds[me.index()].0;

    let mut opponents_all_above = true;
    let mut team_low = u32::MAX; // titik terkecil yang mungkin di pihakmu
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

/// Memperkirakan peluang menang dengan mengacak pembagian batu lawan.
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
    use crate::board::Side;
    use crate::moves::Action;
    use crate::tile::Tile;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    fn p(n: u8) -> Player {
        Player::all()[n as usize]
    }

    #[test]
    fn batas_pasti_menang() {
        let bounds = [(15, 15), (30, 50), (36, 60), (30, 55)];
        assert_eq!(bounds_verdict(Mode::Solo, &bounds), Some(Verdict::SureWin));
        assert_eq!(bounds_verdict(Mode::Duo, &bounds), Some(Verdict::SureWin));
    }

    #[test]
    fn batas_pasti_kalah_solo() {
        let bounds = [(15, 15), (3, 10), (20, 40), (30, 55)];
        assert_eq!(bounds_verdict(Mode::Solo, &bounds), Some(Verdict::SureLoss));
    }

    #[test]
    fn batas_duo_memperhitungkan_teman() {
        // Teman bisa saja bertitik 3, jadi lawan dengan titik maksimum 10 belum pasti menang.
        let belum_pasti = [(15, 15), (3, 10), (3, 30), (30, 55)];
        assert_eq!(bounds_verdict(Mode::Duo, &belum_pasti), None);
        // Teman paling kecil 12, sedangkan lawan P1 pasti di bawah 12.
        let pasti_kalah = [(15, 15), (3, 10), (12, 30), (30, 55)];
        assert_eq!(
            bounds_verdict(Mode::Duo, &pasti_kalah),
            Some(Verdict::SureLoss)
        );
    }

    #[test]
    fn meja_terkunci_titik_kecil_pasti_menang() {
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
        g.apply(Action::Play(t(5, 5), Side::Left)).unwrap();
        for _ in 0..4 {
            g.apply(Action::Pass).unwrap();
        }
        assert!(g.is_over());
        let a = analyze(&g, Mode::Solo, 50, 1);
        assert_eq!(a.my_pips, 15);
        assert_eq!(a.remaining[1], 6);
        assert_eq!(a.verdict, Verdict::SureWin);
    }
}
