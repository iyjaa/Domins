use crate::board::{Board, Side};
use crate::bot::{self, Policy, View};
use crate::knowledge::Knowledge;
use crate::mode::{Finish, Mode};
use crate::player::Player;
use crate::rng::Rng;
use crate::state::GameState;
use crate::tile::Tile;
use std::time::{Duration, Instant};

const MAX_SAMPLE_TRIES: usize = 30;
const MAX_STEPS: usize = 200;

type Hands = [Vec<Tile>; 4];

/// Batas kerja engine: berhenti saat waktu habis atau dunia cukup.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    pub time: Duration,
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

#[derive(Clone, Copy, Debug)]
pub struct Scored {
    pub tile: Tile,
    pub side: Side,
    /// Perkiraan peluang menang, 0.0 sampai 1.0.
    pub score: f64,
}

#[derive(Clone, Debug)]
pub enum Advice {
    /// Tidak ada langkah legal.
    MustPass,
    /// Hanya satu langkah, perhitungan dilewati.
    OnlyMove(Tile, Side),
    /// Dua langkah atau lebih, diurutkan dari skor tertinggi.
    Ranked { options: Vec<Scored>, worlds: usize },
}

pub struct Engine {
    mode: Mode,
    budget: Budget,
    policy: Policy,
    rng: Rng,
}

impl Engine {
    pub fn new(mode: Mode, budget: Budget, seed: u64) -> Engine {
        Engine {
            mode,
            budget,
            policy: Policy::Greedy,
            rng: Rng::new(seed),
        }
    }

    /// Cara engine membayangkan permainan pemain lain di simulasi.
    pub fn with_policy(mut self, policy: Policy) -> Engine {
        self.policy = policy;
        self
    }

    pub fn advise(&mut self, state: &GameState) -> Result<Advice, String> {
        if state.is_over() {
            return Err("ronde sudah selesai".to_string());
        }
        if state.current_player() != Player::ME {
            return Err("bukan giliranmu".to_string());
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
        let mut totals = vec![0.0f64; moves.len()];
        let mut worlds = 0usize;

        loop {
            let hands = match sample_world(state, &knowledge, &mut self.rng) {
                Some(h) => h,
                None => break,
            };
            // Semua langkah diuji di dunia yang sama supaya perbandingannya adil.
            for (i, &mv) in moves.iter().enumerate() {
                totals[i] += rollout(
                    self.mode,
                    self.policy,
                    state.board(),
                    &hands,
                    count0,
                    pips0,
                    mv,
                    &mut self.rng,
                );
            }
            worlds += 1;
            if worlds >= self.budget.max_worlds || started.elapsed() >= self.budget.time {
                break;
            }
        }

        if worlds == 0 {
            return Err("data tidak konsisten, cek input pass atau ketik 'u'".to_string());
        }

        let mut options: Vec<Scored> = moves
            .iter()
            .enumerate()
            .map(|(i, &(tile, side))| Scored {
                tile,
                side,
                score: totals[i] / worlds as f64,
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

/// Mengacak satu "dunia": membagikan batu yang belum terlihat ke tiga pemain lain
/// sesuai sisa batu dan petunjuk dari pass. Ini pendekatan, bukan acak yang
/// sempurna merata, tapi cukup untuk membandingkan langkah.
pub(crate) fn sample_world(state: &GameState, k: &Knowledge, rng: &mut Rng) -> Option<Hands> {
    for _ in 0..MAX_SAMPLE_TRIES {
        let mut tiles: Vec<Tile> = k.unseen().to_vec();
        rng.shuffle(&mut tiles);
        // Batu yang pemiliknya paling terbatas dibagikan lebih dulu.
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
            // Pilih pemain dengan peluang sebanding sisa tempatnya.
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

fn blocked(hands: &Hands) -> Finish {
    let mut pips = [0u32; 4];
    for (i, h) in hands.iter().enumerate() {
        pips[i] = h.iter().map(|t| t.pips() as u32).sum();
    }
    Finish::Blocked { pips }
}

/// Memainkan satu ronde sampai selesai, diawali langkah `first` olehmu.
/// Semua pemain (termasuk kamu setelahnya) bermain dengan `policy`.
fn rollout(
    mode: Mode,
    policy: Policy,
    start_board: Board,
    start_hands: &Hands,
    start_count: [u8; 7],
    start_pips: u32,
    first: (Tile, Side),
    rng: &mut Rng,
) -> f64 {
    let me = Player::ME;
    let mut board = start_board;
    let mut hands = start_hands.clone();
    let mut count = start_count;
    let mut pips = start_pips;

    if board.place(first.0, first.1).is_err() || !remove_tile(&mut hands[me.index()], first.0) {
        return 0.0; // seharusnya tidak terjadi
    }
    bot::note_played(&mut count, &mut pips, first.0);
    if hands[me.index()].is_empty() {
        return mode.value(me, Finish::Emptied(me));
    }

    let mut turn = me.next();
    let mut passes = 0;
    for _ in 0..MAX_STEPS {
        let moves = board.legal_moves(&hands[turn.index()]);
        let choice = {
            let view = View {
                board,
                me: turn,
                hands: &hands,
                played_count: count,
                played_pips: pips,
            };
            bot::choose(policy, &view, &moves, rng)
        };
        match choice {
            None => {
                passes += 1;
                if passes >= 4 {
                    return mode.value(me, blocked(&hands));
                }
            }
            Some((tile, side)) => {
                passes = 0;
                if board.place(tile, side).is_err() || !remove_tile(&mut hands[turn.index()], tile)
                {
                    return 0.0; // seharusnya tidak terjadi
                }
                bot::note_played(&mut count, &mut pips, tile);
                if hands[turn.index()].is_empty() {
                    return mode.value(me, Finish::Emptied(turn));
                }
            }
        }
        turn = turn.next();
    }
    mode.value(me, blocked(&hands))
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

    fn kecil() -> Budget {
        Budget {
            time: Duration::from_secs(10),
            max_worlds: 50,
        }
    }

    /// Rollout dengan bot biasa dan catatan batu keluar kosong.
    fn main_rollout(
        mode: Mode,
        b: Board,
        hands: &Hands,
        first: (Tile, Side),
        rng: &mut Rng,
    ) -> f64 {
        rollout(mode, Policy::Greedy, b, hands, [0; 7], 0, first, rng)
    }

    #[test]
    fn giliran_pertama_semua_batu_diperingkat() {
        let g = GameState::new(&tangan(), Player::ME).unwrap();
        let mut e = Engine::new(Mode::Duo, kecil(), 7);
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
    fn bot_sadar_kunci_juga_menghasilkan_saran() {
        let g = GameState::new(&tangan(), Player::ME).unwrap();
        let mut e = Engine::new(Mode::Solo, kecil(), 5).with_policy(Policy::LockAware);
        assert!(matches!(e.advise(&g).unwrap(), Advice::Ranked { .. }));
    }

    #[test]
    fn satu_langkah_dilewati() {
        let mut g = GameState::new(&tangan(), p(1)).unwrap();
        g.apply(Action::Play(t(0, 0), Side::Left)).unwrap(); // P1, ujung 0 | 0
        g.apply(Action::Pass).unwrap(); // P2
        g.apply(Action::Pass).unwrap(); // P3
        let mut e = Engine::new(Mode::Solo, kecil(), 1);
        match e.advise(&g).unwrap() {
            Advice::OnlyMove(tile, side) => {
                assert_eq!(tile, t(0, 1));
                assert_eq!(side, Side::Left);
            }
            other => panic!("harus OnlyMove, dapat {:?}", other),
        }
    }

    #[test]
    fn tidak_ada_langkah_harus_pass() {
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
        g.apply(Action::Play(t(5, 5), Side::Left)).unwrap(); // ujung 5 | 5
        g.apply(Action::Pass).unwrap();
        g.apply(Action::Pass).unwrap();
        let mut e = Engine::new(Mode::Duo, kecil(), 1);
        assert!(matches!(e.advise(&g).unwrap(), Advice::MustPass));
    }

    #[test]
    fn bukan_giliranmu_ditolak() {
        let g = GameState::new(&tangan(), p(1)).unwrap();
        let mut e = Engine::new(Mode::Duo, kecil(), 1);
        assert!(e.advise(&g).is_err());
    }

    #[test]
    fn dunia_acak_menghormati_pass() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        g.apply(Action::Pass).unwrap(); // P1 pass, tidak punya angka 6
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
    fn menghabiskan_batu_langsung_menang() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap(); // ujung 3 | 6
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
    fn mode_mengubah_penilaian() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap(); // ujung 3 | 6
        // Setelah kamu pasang 3-5, ujung jadi 5 | 6.
        // P1 pass, lalu temanmu (P2) menghabiskan 5-5.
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
}
