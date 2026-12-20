use crate::board::Board;
use crate::moves::Action;
use crate::player::{PLAYER_COUNT, Player};
use crate::state::{GameState, HAND_SIZE};
use crate::tile::{MAX_PIP, Tile};

const N: usize = PLAYER_COUNT as usize;

/// Penanda satu angka sebagai bit (angka 3 -> bit ke-3).
fn bit(n: u8) -> u8 {
    if n <= MAX_PIP { 1 << n } else { 0 }
}

/// Apa yang diketahui engine tentang batu pemain lain.
#[derive(Clone, Debug)]
pub struct Knowledge {
    /// Per pemain: batu yang pasti tidak dipegangnya (dari pass di meja kosong).
    banned: [Vec<Tile>; N],
    /// Per pemain: angka-angka yang pasti tidak dimilikinya (dari pass).
    lacks: [u8; N],
    /// Per pemain: berapa batu masih di tangannya.
    remaining: [usize; N],
    /// Batu yang tidak ada di tanganmu dan belum keluar.
    unseen: Vec<Tile>,
}

impl Knowledge {
    pub fn from_state(state: &GameState) -> Knowledge {
        let mut lacks = [0u8; N];
        let mut banned: [Vec<Tile>; N] = Default::default();
        let mut board = Board::new();

        for m in state.history() {
            match m.action {
                Action::Play(tile, side) => {
                    // Riwayat hanya berisi langkah yang sudah divalidasi.
                    let _ = board.place(tile, side);
                }
                Action::Pass => match board.ends() {
                    Some((l, r)) => lacks[m.player.index()] |= bit(l) | bit(r),
                    // Pass di meja kosong: pemain itu tidak punya batu yang
                    // diwajibkan aturan pembuka (balak, atau 0-0).
                    None => banned[m.player.index()].extend(state.rule().excluded_by_pass()),
                },
            }
        }

        let mut remaining = [HAND_SIZE; N];
        for p in Player::all() {
            remaining[p.index()] = HAND_SIZE.saturating_sub(state.tiles_played_by(p));
        }

        let mine = state.my_hand();
        let unseen: Vec<Tile> = Tile::all()
            .into_iter()
            .filter(|t| !mine.contains(t) && !state.is_played(*t))
            .collect();

        Knowledge {
            lacks,
            remaining,
            unseen,
            banned,
        }
    }

    /// Batu yang belum terlihat dan memuat angka n.
    pub fn unseen_with(&self, n: u8) -> Vec<Tile> {
        self.unseen.iter().copied().filter(|t| t.fits(n)).collect()
    }

    pub fn remaining(&self, player: Player) -> usize {
        self.remaining[player.index()]
    }

    pub fn unseen(&self) -> &[Tile] {
        &self.unseen
    }

    /// Apakah pemain ini pasti tidak punya angka n.
    pub fn lacks_number(&self, player: Player, n: u8) -> bool {
        self.lacks[player.index()] & bit(n) != 0
    }

    /// Daftar angka yang pasti tidak dimiliki pemain ini, untuk ditampilkan.
    pub fn lacking_numbers(&self, player: Player) -> Vec<u8> {
        (0..=MAX_PIP)
            .filter(|&n| self.lacks_number(player, n))
            .collect()
    }

    /// Mungkinkah pemain lain ini memegang batu itu?
    /// Untuk dirimu sendiri selalu false (pakai state.my_hand()).
    pub fn can_hold(&self, player: Player, tile: Tile) -> bool {
        player != Player::ME
            && self.unseen.contains(&tile)
            && !self.lacks_number(player, tile.low())
            && !self.lacks_number(player, tile.high())
            && !self.banned[player.index()].contains(&tile)
    }

    /// Semua batu tak terlihat yang masih mungkin dipegang pemain ini.
    pub fn possible_tiles(&self, player: Player) -> Vec<Tile> {
        self.unseen
            .iter()
            .copied()
            .filter(|&t| self.can_hold(player, t))
            .collect()
    }

    /// Kalau hanya satu pemain yang mungkin memegang batu ini, dialah pemiliknya.
    pub fn certain_holder(&self, tile: Tile) -> Option<Player> {
        let mut found = None;
        for p in Player::all() {
            if self.can_hold(p, tile) {
                if found.is_some() {
                    return None;
                }
                found = Some(p);
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Side;
    use crate::rules::OpeningRule;
    #[test]
    fn pass_di_meja_kosong_mengecualikan_balak() {
        let mut g = GameState::new(&tangan(), p(1))
            .unwrap()
            .with_rule(OpeningRule::MustPlayDouble);
        g.apply(Action::Pass).unwrap(); // P1 tidak punya balak
        let k = Knowledge::from_state(&g);
        assert!(!k.can_hold(p(1), t(5, 5)));
        assert!(k.can_hold(p(1), t(0, 5)));
        assert!(k.can_hold(p(2), t(5, 5)));
    }

    #[test]
    fn batu_belum_terlihat_per_angka() {
        let g = GameState::new(&tangan(), Player::ME).unwrap();
        let k = Knowledge::from_state(&g);
        // Angka 6 ada di 7 batu. 5-6 dan 6-6 di tanganmu, jadi 5 belum terlihat.
        assert_eq!(k.unseen_with(6).len(), 5);
        assert!(k.unseen_with(6).iter().all(|t| t.fits(6)));
        assert!(k.unseen_with(7).is_empty());
    }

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

    #[test]
    fn keadaan_awal() {
        let g = GameState::new(&tangan(), Player::ME).unwrap();
        let k = Knowledge::from_state(&g);
        assert_eq!(k.unseen().len(), 21);
        for n in 0..4 {
            assert_eq!(k.remaining(p(n)), 7);
        }
        assert_eq!(k.possible_tiles(p(1)).len(), 21);
        assert!(k.possible_tiles(Player::ME).is_empty());
        assert!(k.lacking_numbers(p(1)).is_empty());
    }

    #[test]
    fn pass_memberi_petunjuk() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap(); // ujung 6 | 6
        g.apply(Action::Pass).unwrap(); // P1 pass
        let k = Knowledge::from_state(&g);

        assert_eq!(k.lacking_numbers(p(1)), vec![6]);
        assert!(!k.can_hold(p(1), t(0, 6)));
        assert!(k.can_hold(p(1), t(0, 2)));
        assert!(!k.can_hold(p(1), t(6, 6))); // sudah keluar
        assert_eq!(k.possible_tiles(p(1)).len(), 16);
        // P2 dan P3 belum pass, jadi masih mungkin punya angka 6.
        assert!(k.can_hold(p(2), t(0, 6)));
    }

    #[test]
    fn jumlah_batu_selalu_konsisten() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        g.apply(Action::Play(t(4, 6), Side::Left)).unwrap(); // P1
        let k = Knowledge::from_state(&g);

        assert_eq!(k.remaining(p(1)), 6);
        let total_lain = k.remaining(p(1)) + k.remaining(p(2)) + k.remaining(p(3));
        assert_eq!(total_lain, k.unseen().len());
    }

    #[test]
    fn pemegang_pasti() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap(); // ujung 6 | 6
        g.apply(Action::Pass).unwrap(); // P1 tidak punya 6
        g.apply(Action::Play(t(4, 6), Side::Left)).unwrap(); // P2, ujung 4 | 6
        g.apply(Action::Pass).unwrap(); // P3 tidak punya 4 dan 6
        let k = Knowledge::from_state(&g);

        // Angka 6: P1 dan P3 tidak punya, jadi 0-6 pasti milik P2.
        assert_eq!(k.certain_holder(t(0, 6)), Some(p(2)));
        // 0-2 masih mungkin dipegang beberapa orang.
        assert_eq!(k.certain_holder(t(0, 2)), None);
        // Batu yang sudah keluar tidak punya pemilik.
        assert_eq!(k.certain_holder(t(6, 6)), None);
    }
}
