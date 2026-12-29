//! Domino tiles.
//!
//! A [`Tile`] has two numbers from 0 to [`MAX_PIP`]. Order does not matter, so
//! `2-5` and `5-2` are equal. The full set, [`Tile::all`], has 28 tiles.
//!
//! ```
//! use domins::tile::Tile;
//!
//! let tile = Tile::new(5, 2).unwrap();
//! assert_eq!((tile.low(), tile.high(), tile.pips()), (2, 5, 7));
//!
//! // Placed on an open 2, the new open number is 5.
//! assert!(tile.fits(2));
//! assert_eq!(tile.other_side(2), Some(5));
//!
//! // Text input accepts several spellings.
//! assert_eq!("2-5".parse::<Tile>().unwrap(), tile);
//! assert_eq!(Tile::all().len(), 28);
//! ```

use std::fmt;
use std::str::FromStr;

/// Highest number on a tile (double-six set).
pub const MAX_PIP: u8 = 6;

/// A domino tile. `2-5` and `5-2` are the same tile.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Tile {
    low: u8,
    high: u8,
}

impl Tile {
    /// Creates a tile. Returns None if either number is greater than 6.
    pub fn new(x: u8, y: u8) -> Option<Tile> {
        if x > MAX_PIP || y > MAX_PIP {
            return None;
        }
        Some(Tile {
            low: x.min(y),
            high: x.max(y),
        })
    }

    /// The smaller number.
    pub fn low(&self) -> u8 {
        self.low
    }

    /// The larger number.
    pub fn high(&self) -> u8 {
        self.high
    }

    /// True if both numbers are equal.
    pub fn is_double(&self) -> bool {
        self.low == self.high
    }

    /// Sum of both sides (used to calculate the score).
    pub fn pips(&self) -> u8 {
        self.low + self.high
    }

    /// Whether this tile can be placed at board end `end`.
    pub fn fits(&self, end: u8) -> bool {
        self.low == end || self.high == end
    }

    /// Number that becomes the new end if placed at `end`.
    pub fn other_side(&self, end: u8) -> Option<u8> {
        if self.low == end {
            Some(self.high)
        } else if self.high == end {
            Some(self.low)
        } else {
            None
        }
    }

    /// All 28 domino tiles, from 0-0 through 6-6.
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

    /// Parses a tile from text: "3-5", "3.5", "3,5", "35", or "3 5".
    fn from_str(s: &str) -> Result<Tile, String> {
        let s = s.trim();
        let (a, b) = if let Some(pair) = s.split_once(['-', '.', ',']) {
            pair
        } else if let Some(pair) = s.split_once(char::is_whitespace) {
            pair
        } else if s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit()) {
            // "35" means numbers 3 and 5. Splitting by byte is safe because both are digits.
            s.split_at(1)
        } else {
            return Err(crate::i18n::msg().err_tile_format.to_string());
        };
        let x: u8 = a
            .trim()
            .parse()
            .map_err(|_| crate::i18n::msg().err_number_invalid.to_string())?;
        let y: u8 = b
            .trim()
            .parse()
            .map_err(|_| crate::i18n::msg().err_number_invalid.to_string())?;
        Tile::new(x, y).ok_or_else(|| crate::i18n::msg().err_number_range.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_multiple_text_formats() {
        let target = Tile::new(3, 4).unwrap();
        for s in ["3-4", "34", "3.4", "3,4", "3 4", " 4-3 ", "43"] {
            assert_eq!(s.parse::<Tile>(), Ok(target), "failed to parse {:?}", s);
        }
        assert!("345".parse::<Tile>().is_err());
        assert!("3".parse::<Tile>().is_err());
        assert!("é1".parse::<Tile>().is_err());
        assert!("3-4-5".parse::<Tile>().is_err());
    }

    #[test]
    fn number_order_does_not_matter() {
        assert_eq!(Tile::new(5, 2), Tile::new(2, 5));
    }

    #[test]
    fn rejects_numbers_out_of_range() {
        assert_eq!(Tile::new(7, 0), None);
    }

    #[test]
    fn other_side_of_regular_tile() {
        let t = Tile::new(3, 5).unwrap();
        assert_eq!(t.other_side(3), Some(5));
        assert_eq!(t.other_side(5), Some(3));
        assert_eq!(t.other_side(4), None);
    }

    #[test]
    fn double_tile() {
        let t = Tile::new(4, 4).unwrap();
        assert!(t.is_double());
        assert_eq!(t.other_side(4), Some(4));
    }

    #[test]
    fn contains_28_tiles() {
        assert_eq!(Tile::all().len(), 28);
    }

    #[test]
    fn parses_tile_from_text() {
        assert_eq!("6-6".parse::<Tile>(), Ok(Tile::new(6, 6).unwrap()));
        assert!("7-1".parse::<Tile>().is_err());
        assert!("abc".parse::<Tile>().is_err());
    }
}
