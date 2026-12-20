use std::fmt;
use std::str::FromStr;

pub const MAX_PIP: u8 = 6;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Tile {
    low: u8,
    high: u8,
}

impl Tile {
    /// Membuat batu. Mengembalikan None kalau ada angka di atas 6.
    pub fn new(x: u8, y: u8) -> Option<Tile> {
        if x > MAX_PIP || y > MAX_PIP {
            return None;
        }
        Some(Tile {
            low: x.min(y),
            high: x.max(y),
        })
    }

    pub fn low(&self) -> u8 {
        self.low
    }

    pub fn high(&self) -> u8 {
        self.high
    }

    pub fn is_double(&self) -> bool {
        self.low == self.high
    }

    /// Jumlah titik kedua sisi (dipakai untuk hitung skor).
    pub fn pips(&self) -> u8 {
        self.low + self.high
    }

    /// Apakah batu ini bisa dipasang di ujung meja `end`.
    pub fn fits(&self, end: u8) -> bool {
        self.low == end || self.high == end
    }

    /// Kalau dipasang di ujung `end`, angka apa yang jadi ujung baru.
    pub fn other_side(&self, end: u8) -> Option<u8> {
        if self.low == end {
            Some(self.high)
        } else if self.high == end {
            Some(self.low)
        } else {
            None
        }
    }

    /// Ke-28 batu gaple, dari 0-0 sampai 6-6.
    pub fn all() -> Vec<Tile> {
        let mut tiles = Vec::with_capacity(28);
        for x in 0..=MAX_PIP {
            for y in x..=MAX_PIP {
                tiles.push(Tile { low: x, high: y });
            }
        }
        tiles
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-{}", self.low, self.high)
    }
}

impl FromStr for Tile {
    type Err = String;

    /// Membaca batu dari teks: "3-5", "3.5", "3,5", "35", atau "3 5".
    fn from_str(s: &str) -> Result<Tile, String> {
        let s = s.trim();
        let (a, b) = if let Some(pair) = s.split_once(|c: char| c == '-' || c == '.' || c == ',') {
            pair
        } else if let Some(pair) = s.split_once(char::is_whitespace) {
            pair
        } else if s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit()) {
            // "35" = angka 3 dan 5. Aman dipecah per byte karena keduanya angka.
            s.split_at(1)
        } else {
            return Err("format batu: 3-5, 35, 3.5, atau 3 5".to_string());
        };
        let x: u8 = a
            .trim()
            .parse()
            .map_err(|_| "angka tidak valid".to_string())?;
        let y: u8 = b
            .trim()
            .parse()
            .map_err(|_| "angka tidak valid".to_string())?;
        Tile::new(x, y).ok_or_else(|| "angka harus 0 sampai 6".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn berbagai_format_penulisan() {
        let target = Tile::new(3, 4).unwrap();
        for s in ["3-4", "34", "3.4", "3,4", "3 4", " 4-3 ", "43"] {
            assert_eq!(s.parse::<Tile>(), Ok(target), "gagal untuk {:?}", s);
        }
        assert!("345".parse::<Tile>().is_err());
        assert!("3".parse::<Tile>().is_err());
        assert!("é1".parse::<Tile>().is_err());
        assert!("3-4-5".parse::<Tile>().is_err());
    }

    #[test]
    fn urutan_angka_tidak_penting() {
        assert_eq!(Tile::new(5, 2), Tile::new(2, 5));
    }

    #[test]
    fn angka_di_luar_batas_ditolak() {
        assert_eq!(Tile::new(7, 0), None);
    }

    #[test]
    fn other_side_batu_biasa() {
        let t = Tile::new(3, 5).unwrap();
        assert_eq!(t.other_side(3), Some(5));
        assert_eq!(t.other_side(5), Some(3));
        assert_eq!(t.other_side(4), None);
    }

    #[test]
    fn batu_kembar() {
        let t = Tile::new(4, 4).unwrap();
        assert!(t.is_double());
        assert_eq!(t.other_side(4), Some(4));
    }

    #[test]
    fn jumlah_batu_28() {
        assert_eq!(Tile::all().len(), 28);
    }

    #[test]
    fn baca_dari_teks() {
        assert_eq!("6-6".parse::<Tile>(), Ok(Tile::new(6, 6).unwrap()));
        assert!("7-1".parse::<Tile>().is_err());
        assert!("abc".parse::<Tile>().is_err());
    }
}
