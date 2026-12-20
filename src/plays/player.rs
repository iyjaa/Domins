use std::fmt;
use std::str::FromStr;

pub const PLAYER_COUNT: u8 = 4;

/// Pemain 0-3. P0 = kamu, P2 = temanmu, P1 dan P3 = lawan.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Player(u8);

impl Player {
    pub const ME: Player = Player(1);

    pub fn new(n: u8) -> Option<Player> {
        if (1..=PLAYER_COUNT).contains(&n) {
            Some(Player(n))
        } else {
            None
        }
    }

    pub fn index(&self) -> usize {
        (self.0 - 1) as usize
    }

    /// Pemain yang jalan setelah ini.
    pub fn next(&self) -> Player {
        Player(self.0 % PLAYER_COUNT + 1)
    }

    pub fn partner(&self) -> Player {
        Player((self.0 + 1) % PLAYER_COUNT + 1)
    }

    /// Satu tim: P0 dan P2 melawan P1 dan P3.
    pub fn same_team(&self, other: Player) -> bool {
        self.0 % 2 == other.0 % 2
    }

    pub fn all() -> [Player; 4] {
        [Player(1), Player(2), Player(3), Player(4)]
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "P{}", self.0)
    }
}

impl FromStr for Player {
    type Err = String;

    fn from_str(s: &str) -> Result<Player, String> {
        let n: u8 = s
            .trim()
            .parse()
            .map_err(|_| "nomor pemain harus 1 sampai 4".to_string())?;
        Player::new(n).ok_or_else(|| "nomor pemain harus 1 sampai 4".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giliran_berputar() {
        let semua = Player::all();
        assert_eq!(Player::ME.next(), semua[1]);
        assert_eq!(semua[3].next(), Player::ME);
    }

    #[test]
    fn partner_dan_tim() {
        let semua = Player::all();
        assert_eq!(Player::ME.partner(), semua[2]);
        assert!(Player::ME.same_team(semua[2]));
        assert!(!Player::ME.same_team(semua[1]));
        assert!(semua[1].same_team(semua[3]));
    }

    #[test]
    fn nomor_di_luar_batas_ditolak() {
        assert_eq!(Player::new(5), None);
        assert!("9".parse::<Player>().is_err());
        assert!("abc".parse::<Player>().is_err());
        assert_eq!("1".parse::<Player>(), Ok(Player::ME));
        assert_eq!("3".parse::<Player>(), Ok(Player::all()[2]));
    }

    #[test]
    fn tampilan_nomor_dari_satu() {
        assert_eq!(Player::ME.to_string(), "P1");
        assert_eq!(Player::all()[2].to_string(), "P3");
        assert_eq!(Player::all()[3].to_string(), "P4");
    }
}
