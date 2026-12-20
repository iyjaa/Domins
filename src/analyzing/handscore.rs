use crate::bot::Policy;
use crate::mode::Mode;
use crate::player::Player;
use crate::rng::Rng;
use crate::rules::OpeningRule;
use crate::sim::{SimConfig, play_game};
use crate::tile::Tile;

/// Perkiraan kekuatan satu set batu di awal ronde.
#[derive(Clone, Copy, Debug)]
pub struct HandScore {
    /// Perkiraan peluang menang, 0.0 sampai 1.0.
    pub chance: f64,
    /// Peluang menang rata-rata tanpa melihat batu (25% solo, 50% duo).
    pub baseline: f64,
    /// Galat baku perkiraan.
    pub error: f64,
    pub samples: usize,
}

/// Memperkirakan peluang menang dari batu di tanganmu. Batu lawan diacak,
/// lalu satu ronde penuh dimainkan bot sadar kunci untuk semua pemain.
/// Mengembalikan None kalau batu atau pembukanya tidak masuk akal.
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

    // Kalau pembuka wajib memegang batu tertentu (0-0) dan pembukanya bukan kamu,
    // batu itu pasti ada di tangan pembuka, dan tidak mungkin ada di tanganmu.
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
        engine_policy: Policy::LockAware,
        opponent_policy: Policy::LockAware,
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

    fn tangan() -> Vec<Tile> {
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
    fn peluang_dalam_rentang() {
        for mode in [Mode::Duo, Mode::Solo] {
            let s = hand_chance(&tangan(), Player::ME, mode, OpeningRule::Free, 200, 5).unwrap();
            assert!((0.0..=1.0).contains(&s.chance));
            assert_eq!(s.samples, 200);
        }
    }

    #[test]
    fn seed_sama_hasil_sama() {
        let a = hand_chance(&tangan(), Player::ME, Mode::Solo, OpeningRule::Free, 100, 9).unwrap();
        let b = hand_chance(&tangan(), Player::ME, Mode::Solo, OpeningRule::Free, 100, 9).unwrap();
        assert_eq!(a.chance, b.chance);
    }

    #[test]
    fn tangan_tidak_valid_ditolak() {
        let enam = tangan()[..6].to_vec();
        assert!(hand_chance(&enam, Player::ME, Mode::Solo, OpeningRule::Free, 10, 1).is_none());
        let mut dobel = tangan();
        dobel[1] = dobel[0];
        assert!(hand_chance(&dobel, Player::ME, Mode::Solo, OpeningRule::Free, 10, 1).is_none());
    }

    #[test]
    fn pembuka_wajib_batu_tertentu() {
        let nol = t(0, 0);
        let aturan = OpeningRule::MustPlay(nol);
        let mut punya = tangan();
        punya[0] = nol; // ganti 0-1 dengan 0-0
        let p1 = Player::all()[1];
        // Kamu memegang 0-0 tapi pembukanya orang lain: mustahil.
        assert!(hand_chance(&punya, p1, Mode::Solo, aturan, 10, 1).is_none());
        // Kamu tidak memegang 0-0 dan pembukanya orang lain: wajar.
        assert!(hand_chance(&tangan(), p1, Mode::Solo, aturan, 20, 1).is_some());
        // Kamu memegang 0-0 dan kamu pembukanya: wajar.
        assert!(hand_chance(&punya, Player::ME, Mode::Solo, aturan, 20, 1).is_some());
    }
}
