use crate::tile::Tile;
use std::fmt;
use std::str::FromStr;

/// Aturan untuk batu pertama di meja kosong.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpeningRule {
    /// Batu apa pun boleh.
    Free,
    /// Wajib batu ini (ronde pertama: 0-0).
    MustPlay(Tile),
    /// Wajib balak. Kalau tidak punya, pass.
    MustPlayDouble,
}

impl OpeningRule {
    /// Aturan tempatmu: ronde pertama wajib 0-0, ronde berikutnya wajib balak.
    pub fn for_round(round: u32) -> OpeningRule {
        if round <= 1 {
            match Tile::new(0, 0) {
                Some(t) => OpeningRule::MustPlay(t),
                None => OpeningRule::Free,
            }
        } else {
            OpeningRule::MustPlayDouble
        }
    }

    pub fn allows(&self, tile: Tile) -> bool {
        match self {
            OpeningRule::Free => true,
            OpeningRule::MustPlay(t) => tile == *t,
            OpeningRule::MustPlayDouble => tile.is_double(),
        }
    }

    /// Batu yang pasti tidak dipegang pemain yang pass di meja kosong.
    pub fn excluded_by_pass(&self) -> Vec<Tile> {
        if matches!(self, OpeningRule::Free) {
            return Vec::new();
        }
        Tile::all()
            .into_iter()
            .filter(|&t| self.allows(t))
            .collect()
    }

    pub fn describe(&self) -> String {
        match self {
            OpeningRule::Free => "tanpa aturan pembuka".to_string(),
            OpeningRule::MustPlay(t) => {
                format!("pembuka wajib mengeluarkan {}, yang lain pass", t)
            }
            OpeningRule::MustPlayDouble => {
                "pembuka wajib mengeluarkan balak, kalau tidak punya harus pass".to_string()
            }
        }
    }
}

impl FromStr for OpeningRule {
    type Err = String;

    fn from_str(s: &str) -> Result<OpeningRule, String> {
        match s.trim().to_lowercase().as_str() {
            "bebas" | "free" => Ok(OpeningRule::Free),
            "00" | "0-0" => Tile::new(0, 0)
                .map(OpeningRule::MustPlay)
                .ok_or_else(|| "aturan tidak valid".to_string()),
            "balak" | "double" => Ok(OpeningRule::MustPlayDouble),
            _ => Err("aturan pembuka harus bebas, 00, atau balak".to_string()),
        }
    }
}

/// Varian permainan: aturan biasa atau aturan "spilang" di tempatmu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// Tanpa aturan pembuka.
    Biasa,
    /// Ronde 1 wajib 0-0, ronde berikutnya pemenang wajib balak.
    Spilang,
}

impl Variant {
    pub fn opening_rule(&self, round: u32) -> OpeningRule {
        match self {
            Variant::Biasa => OpeningRule::Free,
            Variant::Spilang => OpeningRule::for_round(round),
        }
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Variant::Biasa => write!(f, "biasa"),
            Variant::Spilang => write!(f, "spilang"),
        }
    }
}

impl FromStr for Variant {
    type Err = String;

    fn from_str(s: &str) -> Result<Variant, String> {
        match s.trim().to_lowercase().as_str() {
            "biasa" | "b" => Ok(Variant::Biasa),
            "spilang" | "s" => Ok(Variant::Spilang),
            _ => Err("aturan harus biasa atau spilang".to_string()),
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
    fn aturan_per_ronde() {
        assert_eq!(OpeningRule::for_round(1), OpeningRule::MustPlay(t(0, 0)));
        assert_eq!(OpeningRule::for_round(2), OpeningRule::MustPlayDouble);
        assert_eq!(OpeningRule::for_round(5), OpeningRule::MustPlayDouble);
    }

    #[test]
    fn batu_yang_diizinkan() {
        assert!(OpeningRule::MustPlay(t(0, 0)).allows(t(0, 0)));
        assert!(!OpeningRule::MustPlay(t(0, 0)).allows(t(1, 1)));
        assert!(OpeningRule::MustPlayDouble.allows(t(4, 4)));
        assert!(!OpeningRule::MustPlayDouble.allows(t(3, 4)));
        assert!(OpeningRule::Free.allows(t(3, 4)));
    }

    #[test]
    fn pass_di_meja_kosong_mengecualikan_batu() {
        assert_eq!(OpeningRule::MustPlayDouble.excluded_by_pass().len(), 7);
        assert_eq!(OpeningRule::MustPlay(t(0, 0)).excluded_by_pass().len(), 1);
        assert!(OpeningRule::Free.excluded_by_pass().is_empty());
    }

    #[test]
    fn baca_aturan_dari_teks() {
        assert_eq!(
            "balak".parse::<OpeningRule>(),
            Ok(OpeningRule::MustPlayDouble)
        );
        assert_eq!(
            "00".parse::<OpeningRule>(),
            Ok(OpeningRule::MustPlay(t(0, 0)))
        );
        assert_eq!("bebas".parse::<OpeningRule>(), Ok(OpeningRule::Free));
        assert!("acak".parse::<OpeningRule>().is_err());
    }

    #[test]
    fn aturan_menurut_varian() {
        assert_eq!(Variant::Biasa.opening_rule(1), OpeningRule::Free);
        assert_eq!(Variant::Biasa.opening_rule(3), OpeningRule::Free);
        assert_eq!(
            Variant::Spilang.opening_rule(1),
            OpeningRule::MustPlay(t(0, 0))
        );
        assert_eq!(
            Variant::Spilang.opening_rule(2),
            OpeningRule::MustPlayDouble
        );
    }

    #[test]
    fn baca_varian_dari_teks() {
        assert_eq!("biasa".parse::<Variant>(), Ok(Variant::Biasa));
        assert_eq!(" Spilang ".parse::<Variant>(), Ok(Variant::Spilang));
        assert!("lain".parse::<Variant>().is_err());
    }
}
