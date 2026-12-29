//! Seats at the table.
//!
//! Four seats take turns in the order P1, P2, P3, P4. P1 ([`Player::ME`]) is you.
//! In duo mode P3 is your partner.
//!
//! ```
//! use domins::player::Player;
//!
//! let me = Player::ME;
//! assert_eq!(me.index(), 0); // Arrays are indexed from 0.
//! assert_eq!(me.next(), Player::new(2).unwrap());
//! assert_eq!(me.partner(), Player::new(3).unwrap());
//! assert!(Player::new(5).is_none());
//! ```

use std::fmt;
use std::str::FromStr;

/// Number of players at the table.
pub const PLAYER_COUNT: u8 = 4;

/// A seat, shown as P1 to P4. P1 is you, P3 is your partner in duo mode, and
/// P2 and P4 are opponents. [`Player::index`] counts from 0.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Player(u8);

impl Player {
    /// You: player 1.
    pub const ME: Player = Player(1);

    /// Player number 1 to 4, or `None` if out of range.
    pub fn new(n: u8) -> Option<Player> {
        if (1..=PLAYER_COUNT).contains(&n) {
            Some(Player(n))
        } else {
            None
        }
    }

    /// Position from 0 to 3, for indexing arrays.
    pub fn index(&self) -> usize {
        (self.0 - 1) as usize
    }

    /// The next player in turn order.
    pub fn next(&self) -> Player {
        Player(self.0 % PLAYER_COUNT + 1)
    }

    /// The teammate in duo mode.
    pub fn partner(&self) -> Player {
        Player((self.0 + 1) % PLAYER_COUNT + 1)
    }

    /// Teams: P1 and P3 versus P2 and P4.
    pub fn same_team(&self, other: Player) -> bool {
        self.0 % 2 == other.0 % 2
    }

    /// All players in turn order.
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
            .map_err(|_| crate::i18n::msg().err_player_num.to_string())?;
        Player::new(n).ok_or_else(|| crate::i18n::msg().err_player_num.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_rotate() {
        let players = Player::all();
        assert_eq!(Player::ME.next(), players[1]);
        assert_eq!(players[3].next(), Player::ME);
    }

    #[test]
    fn partners_and_teams() {
        let players = Player::all();
        assert_eq!(Player::ME.partner(), players[2]);
        assert!(Player::ME.same_team(players[2]));
        assert!(!Player::ME.same_team(players[1]));
        assert!(players[1].same_team(players[3]));
    }

    #[test]
    fn rejects_out_of_range_player_numbers() {
        assert_eq!(Player::new(5), None);
        assert!("9".parse::<Player>().is_err());
        assert!("abc".parse::<Player>().is_err());
        assert_eq!("1".parse::<Player>(), Ok(Player::ME));
        assert_eq!("3".parse::<Player>(), Ok(Player::all()[2]));
    }

    #[test]
    fn displays_player_numbers_from_one() {
        assert_eq!(Player::ME.to_string(), "P1");
        assert_eq!(Player::all()[2].to_string(), "P3");
        assert_eq!(Player::all()[3].to_string(), "P4");
    }
}
