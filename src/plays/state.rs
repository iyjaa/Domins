use crate::board::{Board, Side};
use crate::moves::{Action, Move};
use crate::player::Player;
use crate::rules::OpeningRule;
use crate::tile::Tile;

pub const HAND_SIZE: usize = 7;

/// Catatan utama satu ronde. Yang disimpan hanya data asli
/// (tangan awal, pemain pertama, riwayat); sisanya dihitung dari situ.
#[derive(Clone, Debug)]
pub struct GameState {
    rule: OpeningRule,
    initial_hand: Vec<Tile>,
    first: Player,
    history: Vec<Move>,
    board: Board,
}

impl GameState {
    pub fn new(hand: &[Tile], first: Player) -> Result<GameState, String> {
        if hand.len() != HAND_SIZE {
            return Err(format!("harus tepat {} batu", HAND_SIZE));
        }
        for (i, tile) in hand.iter().enumerate() {
            if hand[..i].contains(tile) {
                return Err(format!("batu {} dobel", tile));
            }
        }
        Ok(GameState {
            rule: OpeningRule::Free,
            initial_hand: hand.to_vec(),
            first,
            history: Vec::new(),
            board: Board::new(),
        })
    }

    /// Memasang aturan pembuka (ronde pertama wajib 0-0, dst).
    pub fn with_rule(mut self, rule: OpeningRule) -> GameState {
        self.rule = rule;
        self
    }

    pub fn rule(&self) -> OpeningRule {
        self.rule
    }

    /// Langkah legal dari `hand`, sudah memperhitungkan aturan pembuka.
    pub fn legal_moves(&self, hand: &[Tile]) -> Vec<(Tile, Side)> {
        let mut moves = self.board.legal_moves(hand);
        if self.board.is_empty() {
            moves.retain(|(tile, _)| self.rule.allows(*tile));
        }
        moves
    }

    /// Pemain yang sudah menghabiskan semua batunya, kalau ada.
    pub fn emptied_by(&self) -> Option<Player> {
        Player::all()
            .into_iter()
            .find(|&p| self.tiles_played_by(p) == HAND_SIZE)
    }

    pub fn board(&self) -> Board {
        self.board
    }

    pub fn history(&self) -> &[Move] {
        &self.history
    }

    /// Giliran selalu berputar, pass juga dihitung satu giliran.
    pub fn current_player(&self) -> Player {
        let mut p = self.first;
        for _ in 0..self.history.len() {
            p = p.next();
        }
        p
    }

    pub fn is_played(&self, tile: Tile) -> bool {
        self.history.iter().any(|m| m.tile() == Some(tile))
    }

    /// Batu di tanganmu yang belum keluar.
    pub fn my_hand(&self) -> Vec<Tile> {
        self.initial_hand
            .iter()
            .copied()
            .filter(|t| !self.is_played(*t))
            .collect()
    }

    pub fn tiles_played_by(&self, player: Player) -> usize {
        self.history
            .iter()
            .filter(|m| m.player == player && !m.is_pass())
            .count()
    }

    /// Selesai kalau ada yang habis 7 batu, atau 4 pass berturut-turut (buntu).
    pub fn is_over(&self) -> bool {
        let someone_out = Player::all()
            .iter()
            .any(|&p| self.tiles_played_by(p) == HAND_SIZE);
        let blocked =
            self.history.len() >= 4 && self.history.iter().rev().take(4).all(|m| m.is_pass());
        someone_out || blocked
    }

    /// Mencatat langkah pemain yang sedang giliran.
    /// Kalau tidak valid, kembalikan pesan singkat dan state tidak berubah.
    pub fn apply(&mut self, action: Action) -> Result<Move, String> {
        if self.is_over() {
            return Err("ronde sudah selesai".to_string());
        }
        let player = self.current_player();

        match action {
            Action::Pass => {
                if player == Player::ME && !self.legal_moves(&self.my_hand()).is_empty() {
                    return Err("kamu masih punya batu yang bisa dikeluarkan".to_string());
                }
            }
            Action::Play(tile, side) => {
                if self.is_played(tile) {
                    return Err(format!("{} sudah keluar", tile));
                }
                let in_my_hand = self.initial_hand.contains(&tile);
                if player == Player::ME && !in_my_hand {
                    return Err(format!("kamu tidak punya {}", tile));
                }
                if player != Player::ME && in_my_hand {
                    return Err(format!("{} ada di tanganmu", tile));
                }
                if self.board.is_empty() && !self.rule.allows(tile) {
                    return Err(self.rule.describe());
                }
                // Kalau tidak cocok, meja tidak berubah.
                self.board.place(tile, side).map_err(|e| e.to_string())?;
            }
        }

        let mv = Move { player, action };
        self.history.push(mv);
        Ok(mv)
    }

    /// Membatalkan langkah terakhir dengan menyusun ulang meja dari riwayat.
    pub fn undo(&mut self) -> Option<Move> {
        let removed = self.history.pop()?;
        self.board = Self::rebuild_board(&self.history);
        Some(removed)
    }

    fn rebuild_board(history: &[Move]) -> Board {
        let mut board = Board::new();
        for m in history {
            if let Action::Play(tile, side) = m.action {
                // Riwayat hanya berisi langkah yang sudah divalidasi.
                let _ = board.place(tile, side);
            }
        }
        board
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Side;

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
    fn tangan_harus_tujuh_dan_unik() {
        assert!(GameState::new(&tangan()[..6], Player::ME).is_err());
        let mut dobel = tangan();
        dobel[1] = dobel[0];
        assert!(GameState::new(&dobel, Player::ME).is_err());
    }

    #[test]
    fn giliran_berputar() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        assert_eq!(g.current_player(), Player::ME);
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        assert_eq!(g.current_player(), Player::all()[1]);
        g.apply(Action::Pass).unwrap();
        assert_eq!(g.current_player(), Player::all()[2]);
    }

    #[test]
    fn input_salah_tidak_mengubah_state() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        let sebelum = g.history().len();
        assert!(g.apply(Action::Play(t(6, 6), Side::Left)).is_err()); // sudah keluar
        assert!(g.apply(Action::Play(t(5, 6), Side::Left)).is_err()); // ada di tanganmu
        assert!(g.apply(Action::Play(t(2, 2), Side::Left)).is_err()); // tidak cocok
        assert_eq!(g.history().len(), sebelum);
        assert_eq!(g.board().ends(), Some((6, 6)));
    }

    #[test]
    fn pass_ditolak_kalau_punya_batu_legal() {
        let mut g = GameState::new(&tangan(), Player::all()[1]).unwrap();
        g.apply(Action::Play(t(2, 2), Side::Left)).unwrap();
        g.apply(Action::Pass).unwrap();
        g.apply(Action::Pass).unwrap();
        assert_eq!(g.current_player(), Player::ME);
        assert!(g.apply(Action::Pass).is_err()); // kamu punya 2-3
    }

    #[test]
    fn undo_mengembalikan_keadaan() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        assert!(g.undo().is_none());
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        g.apply(Action::Play(t(0, 6), Side::Left)).unwrap();
        assert_eq!(g.board().ends(), Some((0, 6)));
        let undone = g.undo().unwrap();
        assert_eq!(undone.player, Player::all()[1]);
        assert_eq!(g.board().ends(), Some((6, 6)));
        assert_eq!(g.current_player(), Player::all()[1]);
        assert!(!g.is_played(t(0, 6)));
    }

    #[test]
    fn tangan_berkurang_saat_main() {
        let mut g = GameState::new(&tangan(), Player::ME).unwrap();
        assert_eq!(g.my_hand().len(), 7);
        g.apply(Action::Play(t(6, 6), Side::Left)).unwrap();
        assert_eq!(g.my_hand().len(), 6);
        assert!(!g.my_hand().contains(&t(6, 6)));
    }

    #[test]
    fn aturan_pembuka_ronde_pertama() {
        let nol = t(0, 0);
        let hand = vec![
            t(0, 0),
            t(0, 1),
            t(1, 1),
            t(2, 3),
            t(3, 3),
            t(4, 5),
            t(5, 6),
        ];
        let mut g = GameState::new(&hand, Player::ME)
            .unwrap()
            .with_rule(OpeningRule::MustPlay(nol));
        assert_eq!(g.legal_moves(&g.my_hand()), vec![(nol, Side::Left)]);
        assert!(g.apply(Action::Play(t(1, 1), Side::Left)).is_err());
        assert!(g.apply(Action::Pass).is_err()); // punya 0-0, tidak boleh pass
        assert!(g.apply(Action::Play(nol, Side::Left)).is_ok());
    }

    #[test]
    fn pembuka_tanpa_balak_harus_pass() {
        let hand = vec![
            t(0, 1),
            t(2, 3),
            t(4, 5),
            t(0, 2),
            t(1, 3),
            t(2, 4),
            t(3, 5),
        ];
        let mut g = GameState::new(&hand, Player::ME)
            .unwrap()
            .with_rule(OpeningRule::MustPlayDouble);
        assert!(g.legal_moves(&g.my_hand()).is_empty());
        assert!(g.apply(Action::Play(t(0, 1), Side::Left)).is_err()); // bukan balak
        assert!(g.apply(Action::Pass).is_ok());
        // Pemain berikutnya juga wajib balak selama meja kosong.
        assert!(g.apply(Action::Play(t(2, 5), Side::Left)).is_err());
        assert!(g.apply(Action::Play(t(4, 4), Side::Left)).is_ok());
    }

    #[test]
    fn ronde_selesai_kalau_buntu() {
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
        assert!(g.apply(Action::Pass).is_err());
    }
}
