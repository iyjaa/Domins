//! Solo and duo, and how a round is won.
//!
//! A round ends as [`Finish::Emptied`] when someone plays their last tile, or as
//! [`Finish::Blocked`] after four passes in a row. [`Mode`] turns that into
//! winners. When blocked, the lowest hand wins, and in duo mode the win also
//! counts for that player's partner.
//!
//! ```
//! use domins::mode::{Finish, Mode};
//! use domins::player::Player;
//!
//! let [p1, _, p3, _] = Player::all();
//! let blocked = Finish::Blocked { pips: [9, 4, 3, 8] };
//!
//! // P3 holds the fewest pips.
//! assert_eq!(Mode::Duo.winners(blocked), vec![p3]);
//!
//! // `value` is the score from one player's point of view, from 0.0 to 1.0.
//! assert_eq!(Mode::Duo.value(p1, blocked), 1.0); // P3 is P1's partner.
//! assert_eq!(Mode::Solo.value(p1, blocked), 0.0);
//! ```

use crate::player::Player;
use crate::tile::Tile;
use std::fmt;
use std::str::FromStr;

/// Who wins together.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// P1 and P3 against P2 and P4.
    Duo,
    /// Every player for themselves.
    Solo,
}

/// How a round ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Finish {
    /// A player plays all their tiles.
    Emptied(Player),
    /// The board is blocked. Contains each player's remaining pip total.
    /// Nobody can play. `pips` is the total left in each hand.
    Blocked {
        /// Pips left in each hand.
        pips: [u32; 4],
    },
}

impl Finish {
    /// The result of a finished round, from each player's remaining tiles.
    pub fn from_hands(hands: &[Vec<Tile>; 4]) -> Finish {
        match Player::all()
            .into_iter()
            .find(|p| hands[p.index()].is_empty())
        {
            Some(p) => Finish::Emptied(p),
            None => Finish::Blocked {
                pips: std::array::from_fn(|i| hands[i].iter().map(|t| u32::from(t.pips())).sum()),
            },
        }
    }
}

impl Mode {
    /// Whether `a` and `b` are considered teammates.
    pub fn allies(&self, a: Player, b: Player) -> bool {
        match self {
            Mode::Duo => a.same_team(b),
            Mode::Solo => a == b,
        }
    }

    /// Round winners. There may be multiple winners if the lowest pip total is tied.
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

    /// Round score for `me`: 1.0 for a win, 0.0 for a loss, and values between for ties.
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
                // Blocking rule: the lowest pip total wins (in duo, their team wins).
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
    /// Display name for a player. The partner label appears only in duo mode.
    pub fn label(&self, p: Player) -> String {
        match (*self, p.index()) {
            (_, 0) => crate::i18n::msg().player_me.to_string(),
            (Mode::Duo, 2) => crate::i18n::msg().player_partner.to_string(),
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
            _ => Err(crate::i18n::msg().err_mode.to_string()),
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
    fn duo_and_solo_labels() {
        assert_eq!(Mode::Duo.label(Player::ME), "P1 (kamu)");
        assert_eq!(Mode::Duo.label(p(2)), "P3 (teman)");
        assert_eq!(Mode::Duo.label(p(1)), "P2");
        assert_eq!(Mode::Solo.label(Player::ME), "P1 (kamu)");
        assert_eq!(Mode::Solo.label(p(2)), "P3");
    }

    #[test]
    fn duo_partners_win_together() {
        assert_eq!(Mode::Duo.value(Player::ME, Finish::Emptied(p(2))), 1.0);
        assert_eq!(Mode::Duo.value(Player::ME, Finish::Emptied(p(1))), 0.0);
    }

    #[test]
    fn solo_only_rewards_the_winner() {
        assert_eq!(
            Mode::Solo.value(Player::ME, Finish::Emptied(Player::ME)),
            1.0
        );
        assert_eq!(Mode::Solo.value(Player::ME, Finish::Emptied(p(2))), 0.0);
    }

    #[test]
    fn lowest_pip_total_wins_when_blocked() {
        let b = Finish::Blocked {
            pips: [9, 5, 2, 20],
        }; // P2 has the fewest pips.
        assert_eq!(Mode::Duo.value(Player::ME, b), 1.0);
        assert_eq!(Mode::Solo.value(Player::ME, b), 0.0);
        let c = Finish::Blocked {
            pips: [10, 5, 12, 20],
        }; // P1 has the fewest pips.
        assert_eq!(Mode::Duo.value(Player::ME, c), 0.0);
    }

    #[test]
    fn blocked_game_can_end_in_a_tie() {
        let a = Finish::Blocked { pips: [4, 4, 9, 9] }; // You and P1 tie.
        assert_eq!(Mode::Duo.value(Player::ME, a), 0.5);
        assert_eq!(Mode::Solo.value(Player::ME, a), 0.5);
        let b = Finish::Blocked { pips: [4, 9, 4, 9] }; // You and your partner tie.
        assert_eq!(Mode::Duo.value(Player::ME, b), 1.0);
        assert_eq!(Mode::Solo.value(Player::ME, b), 0.5);
    }

    #[test]
    fn parses_mode_from_text() {
        assert_eq!("duo".parse::<Mode>(), Ok(Mode::Duo));
        assert_eq!(" Solo ".parse::<Mode>(), Ok(Mode::Solo));
        assert!("trio".parse::<Mode>().is_err());
    }
}
