use crate::tile::Tile;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaceError {
    DoesNotFit,
}

impl fmt::Display for PlaceError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PlaceError::DoesNotFit => write!(f, "batu tidak cocok dengan ujung meja"),
        }
    }
}

/// Meja: hanya mengingat dua angka di ujung kiri dan kanan.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Board {
    ends: Option<(u8, u8)>,
}

impl Board {
    pub fn new() -> Board {
        Board { ends: None }
    }

    pub fn ends(&self) -> Option<(u8, u8)> {
        self.ends
    }

    pub fn is_empty(&self) -> bool {
        self.ends.is_none()
    }

    /// Sisi mana saja yang boleh dipakai untuk batu ini.
    /// Kalau kedua ujung sama, hanya Left (hasilnya sama saja).
    pub fn legal_sides(&self, tile: Tile) -> Vec<Side> {
        match self.ends {
            None => vec![Side::Left],
            Some((l, r)) => {
                let mut sides = Vec::new();
                if tile.fits(l) {
                    sides.push(Side::Left);
                }
                if l != r && tile.fits(r) {
                    sides.push(Side::Right);
                }
                sides
            }
        }
    }

    /// Semua langkah legal dari batu di tangan.
    pub fn legal_moves(&self, hand: &[Tile]) -> Vec<(Tile, Side)> {
        let mut moves = Vec::new();
        for &tile in hand {
            for side in self.legal_sides(tile) {
                moves.push((tile, side));
            }
        }
        moves
    }

    /// Memasang batu. Kalau tidak cocok, meja tidak berubah.
    pub fn place(&mut self, tile: Tile, side: Side) -> Result<(), PlaceError> {
        match self.ends {
            None => {
                self.ends = Some((tile.low(), tile.high()));
                Ok(())
            }
            Some((l, r)) => match side {
                Side::Left => {
                    let new_end = tile.other_side(l).ok_or(PlaceError::DoesNotFit)?;
                    self.ends = Some((new_end, r));
                    Ok(())
                }
                Side::Right => {
                    let new_end = tile.other_side(r).ok_or(PlaceError::DoesNotFit)?;
                    self.ends = Some((l, new_end));
                    Ok(())
                }
            },
        }
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.ends {
            None => write!(f, "[meja kosong]"),
            Some((l, r)) => write!(f, "[{} | {}]", l, r),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(x: u8, y: u8) -> Tile {
        Tile::new(x, y).unwrap()
    }

    #[test]
    fn batu_pertama_menentukan_ujung() {
        let mut b = Board::new();
        assert!(b.is_empty());
        b.place(t(3, 5), Side::Left).unwrap();
        assert_eq!(b.ends(), Some((3, 5)));
    }

    #[test]
    fn pasang_di_kiri_dan_kanan() {
        let mut b = Board::new();
        b.place(t(3, 5), Side::Left).unwrap();
        b.place(t(5, 6), Side::Right).unwrap();
        assert_eq!(b.ends(), Some((3, 6)));
        b.place(t(3, 3), Side::Left).unwrap();
        assert_eq!(b.ends(), Some((3, 6)));
    }

    #[test]
    fn batu_tidak_cocok_ditolak_dan_meja_tetap() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap();
        let sebelum = b;
        assert_eq!(b.place(t(2, 4), Side::Left), Err(PlaceError::DoesNotFit));
        assert_eq!(b, sebelum);
    }

    #[test]
    fn sisi_legal() {
        let mut b = Board::new();
        assert_eq!(b.legal_sides(t(1, 2)), vec![Side::Left]);
        b.place(t(3, 6), Side::Left).unwrap();
        assert_eq!(b.legal_sides(t(3, 6)), vec![Side::Left, Side::Right]);
        assert_eq!(b.legal_sides(t(3, 1)), vec![Side::Left]);
        assert!(b.legal_sides(t(1, 2)).is_empty());
    }

    #[test]
    fn ujung_kembar_hanya_satu_sisi() {
        let mut b = Board::new();
        b.place(t(3, 3), Side::Left).unwrap();
        assert_eq!(b.legal_sides(t(3, 5)), vec![Side::Left]);
    }

    #[test]
    fn langkah_legal_dari_tangan() {
        let mut b = Board::new();
        b.place(t(3, 6), Side::Left).unwrap();
        let tangan = [t(3, 5), t(6, 6), t(1, 2)];
        let moves = b.legal_moves(&tangan);
        assert_eq!(moves, vec![(t(3, 5), Side::Left), (t(6, 6), Side::Right)]);
    }
}
