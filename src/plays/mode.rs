use crate::player::Player;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Duo,
    Solo,
}

/// Cara satu ronde berakhir.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Finish {
    /// Seorang pemain menghabiskan batunya.
    Emptied(Player),
    /// Meja terkunci. Berisi jumlah titik sisa batu tiap pemain.
    Blocked { pips: [u32; 4] },
}

impl Mode {
    /// Apakah `a` dan `b` dianggap satu pihak.
    pub fn allies(&self, a: Player, b: Player) -> bool {
        match self {
            Mode::Duo => a.same_team(b),
            Mode::Solo => a == b,
        }
    }

    /// Pemenang ronde. Bisa lebih dari satu kalau titik terkecilnya seri.
    pub fn winners(&self, finish: Finish) -> Vec<Player> {
        match finish {
            Finish::Emptied(w) => vec![w],
            Finish::Blocked { pips } => {
                let lowest = pips.iter().min().copied().unwrap_or(0);
                Player::all()
                    .into_iter()
                    .filter(|p| pips[p.index()] == lowest)
                    .collect()
            }
        }
    }

    /// Nilai hasil ronde untuk `me`: 1.0 menang, 0.0 kalah, di antaranya seri.
    pub fn value(&self, me: Player, finish: Finish) -> f64 {
        match finish {
            Finish::Emptied(winner) => {
                if self.allies(me, winner) {
                    1.0
                } else {
                    0.0
                }
            }
            Finish::Blocked { pips } => {
                // Aturan kunci: titik terkecil menang (di duo, timnya ikut menang).
                let lowest = match pips.iter().min() {
                    Some(&m) => m,
                    None => return 0.5,
                };
                let mut holders = 0;
                let mut mine = 0;
                for p in Player::all() {
                    if pips[p.index()] == lowest {
                        holders += 1;
                        if self.allies(me, p) {
                            mine += 1;
                        }
                    }
                }
                if holders == 0 {
                    0.5
                } else {
                    mine as f64 / holders as f64
                }
            }
        }
    }
    /// Nama pemain untuk ditampilkan. "teman" hanya ada di mode duo.
    pub fn label(&self, p: Player) -> String {
        match (*self, p.index()) {
            (_, 0) => "P1 (kamu)".to_string(),
            (Mode::Duo, 2) => "P3 (teman)".to_string(),
            _ => format!("P{}", p.index() + 1),
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Mode::Duo => write!(f, "duo"),
            Mode::Solo => write!(f, "solo"),
        }
    }
}

impl FromStr for Mode {
    type Err = String;

    fn from_str(s: &str) -> Result<Mode, String> {
        match s.trim().to_lowercase().as_str() {
            "duo" | "d" => Ok(Mode::Duo),
            "solo" | "s" => Ok(Mode::Solo),
            _ => Err("mode harus duo atau solo".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(n: u8) -> Player {
        Player::all()[n as usize]
    }

    #[test]
    fn label_duo_dan_solo() {
        assert_eq!(Mode::Duo.label(Player::ME), "P1 (kamu)");
        assert_eq!(Mode::Duo.label(p(2)), "P3 (teman)");
        assert_eq!(Mode::Duo.label(p(1)), "P2");
        assert_eq!(Mode::Solo.label(Player::ME), "P1 (kamu)");
        assert_eq!(Mode::Solo.label(p(2)), "P3");
    }

    #[test]
    fn duo_pasangan_menang_bersama() {
        assert_eq!(Mode::Duo.value(Player::ME, Finish::Emptied(p(2))), 1.0);
        assert_eq!(Mode::Duo.value(Player::ME, Finish::Emptied(p(1))), 0.0);
    }

    #[test]
    fn solo_hanya_pemenang_sendiri() {
        assert_eq!(
            Mode::Solo.value(Player::ME, Finish::Emptied(Player::ME)),
            1.0
        );
        assert_eq!(Mode::Solo.value(Player::ME, Finish::Emptied(p(2))), 0.0);
    }

    #[test]
    fn kunci_titik_terkecil_menang() {
        let b = Finish::Blocked {
            pips: [9, 5, 2, 20],
        }; // P2 terkecil
        assert_eq!(Mode::Duo.value(Player::ME, b), 1.0);
        assert_eq!(Mode::Solo.value(Player::ME, b), 0.0);
        let c = Finish::Blocked {
            pips: [10, 5, 12, 20],
        }; // P1 terkecil
        assert_eq!(Mode::Duo.value(Player::ME, c), 0.0);
    }

    #[test]
    fn kunci_seri() {
        let a = Finish::Blocked { pips: [4, 4, 9, 9] }; // kamu dan P1 sama
        assert_eq!(Mode::Duo.value(Player::ME, a), 0.5);
        assert_eq!(Mode::Solo.value(Player::ME, a), 0.5);
        let b = Finish::Blocked { pips: [4, 9, 4, 9] }; // kamu dan temanmu sama
        assert_eq!(Mode::Duo.value(Player::ME, b), 1.0);
        assert_eq!(Mode::Solo.value(Player::ME, b), 0.5);
    }

    #[test]
    fn baca_mode_dari_teks() {
        assert_eq!("duo".parse::<Mode>(), Ok(Mode::Duo));
        assert_eq!(" Solo ".parse::<Mode>(), Ok(Mode::Solo));
        assert!("trio".parse::<Mode>().is_err());
    }
}
