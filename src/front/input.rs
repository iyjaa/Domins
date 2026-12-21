use crate::board::Side;
use crate::color::{bold, error};
use crate::i18n::{self, fill};
use crate::mode::Mode;
use crate::player::Player;
use crate::rules::Variant;
use crate::state::GameState;
use crate::tile::Tile;
use std::io::{self, Write};

pub enum Command {
    UnseenNumber(u8),
    Quit,
    Help,
    Status,
    Undo,
    Pass,
    Recommend,
    Unseen,
    Play(Tile, Option<Side>),
}

/// Reads one line. None means input ended (Ctrl+D) or a serious error occurred.
/// Unexpected characters from a phone keyboard do not stop the program.
pub fn read_line(prompt: &str) -> Option<String> {
    print!("{}", bold(prompt));
    let _ = io::stdout().flush();
    let mut buf = String::new();
    match io::stdin().read_line(&mut buf) {
        Ok(0) => None,
        Ok(_) => Some(buf.trim().to_string()),
        Err(e) if e.kind() == io::ErrorKind::InvalidData => {
            error(i18n::msg().err_unreadable_character);
            Some(String::new())
        }
        Err(_) => None,
    }
}

pub fn is_quit(line: &str) -> bool {
    let l = line.trim();
    l.eq_ignore_ascii_case(i18n::msg().help_quit)
        || l.eq_ignore_ascii_case("keluar")
        || l.eq_ignore_ascii_case("q")
        || l.eq_ignore_ascii_case("quit")
        || l.eq_ignore_ascii_case("exit")
}

pub fn parse_side(s: &str) -> Option<Side> {
    let messages = i18n::msg();
    if s.eq_ignore_ascii_case(messages.side_left)
        || ["ki", "kiri", "left", "l"]
            .iter()
            .any(|alias| s.eq_ignore_ascii_case(alias))
    {
        Some(Side::Left)
    } else if s.eq_ignore_ascii_case(messages.side_right)
        || ["ka", "kanan", "right", "r"]
            .iter()
            .any(|alias| s.eq_ignore_ascii_case(alias))
    {
        Some(Side::Right)
    } else {
        None
    }
}

pub fn is_single_digit(s: &str) -> bool {
    s.len() == 1 && s.bytes().all(|b| b.is_ascii_digit())
}

/// Parses a list of tiles. Adjacent single digits are paired ("3 4" = 3-4).
pub fn parse_tiles(line: &str) -> Result<Vec<Tile>, String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let mut tiles = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i];
        if is_single_digit(tok) {
            match tokens.get(i + 1) {
                Some(next) if is_single_digit(next) => {
                    let tile = format!("{}{}", tok, next)
                        .parse::<Tile>()
                        .map_err(|e| format!("'{} {}': {}", tok, next, e))?;
                    tiles.push(tile);
                    i += 2;
                }
                _ => return Err(i18n::fill(i18n::msg().err_incomplete_tile, &[tok])),
            }
        } else {
            let tile = tok
                .parse::<Tile>()
                .map_err(|e| format!("'{}': {}", tok, e))?;
            tiles.push(tile);
            i += 1;
        }
    }
    Ok(tiles)
}

pub fn parse_command(line: &str) -> Result<Command, String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let first = match tokens.first() {
        Some(f) => *f,
        None => return Err(i18n::msg().err_enter_tile_or_help.to_string()),
    };
    let lower = first.to_lowercase();
    if lower == i18n::msg().help_quit.to_lowercase() {
        return Ok(Command::Quit);
    }
    match lower.as_str() {
        "keluar" | "q" | "quit" | "exit" => Ok(Command::Quit),
        "bantu" | "?" | "help" => Ok(Command::Help),
        "status" | "s" | "st" => Ok(Command::Status),
        "undo" | "u" => Ok(Command::Undo),
        "pass" | "p" => Ok(Command::Pass),
        "rekomendasi" | "r" | "recommend" | "rec" => Ok(Command::Recommend),
        "belum" | "b" | "unseen" => Ok(Command::Unseen),
        _ => {
            // "3b" = any unplayed tile containing 3.
            if let Some(digits) = lower.strip_suffix('b') {
                if let Ok(n) = digits.parse::<u8>() {
                    return if n <= 6 {
                        Ok(Command::UnseenNumber(n))
                    } else {
                        Err(i18n::msg().err_number_range.to_string())
                    };
                }
            }
            // Tiles: "3-4", "34", "3.4", or "3 4" (two numbers separated by a space).
            let (tile, rest): (Tile, &[&str]) =
                if is_single_digit(first) && tokens.len() >= 2 && is_single_digit(tokens[1]) {
                    let joined = format!("{}{}", first, tokens[1]);
                    (joined.parse::<Tile>()?, &tokens[2..])
                } else {
                    (first.parse::<Tile>()?, &tokens[1..])
                };
            let side = match rest.first() {
                None => None,
                Some(s) => Some(parse_side(s).ok_or(i18n::msg().err_side)?),
            };
            if rest.len() > 1 {
                return Err(i18n::msg().err_too_many_words.to_string());
            }
            Ok(Command::Play(tile, side))
        }
    }
}

pub fn ask_variant() -> Option<Variant> {
    loop {
        let line = read_line(i18n::msg().prompt_variant)?;
        if line.is_empty() {
            continue;
        }
        if is_quit(&line) {
            return None;
        }
        match line.parse::<Variant>() {
            Ok(v) => return Some(v),
            Err(e) => error(&e),
        }
    }
}

pub fn ask_mode() -> Option<Mode> {
    loop {
        let line = read_line(i18n::msg().prompt_mode)?;
        if line.is_empty() {
            continue;
        }
        if is_quit(&line) {
            return None;
        }
        match line.parse::<Mode>() {
            Ok(m) => return Some(m),
            Err(e) => error(&e),
        }
    }
}

pub fn ask_hand() -> Option<Vec<Tile>> {
    loop {
        let line = read_line(i18n::msg().prompt_hand)?;
        if line.is_empty() {
            continue;
        }
        if is_quit(&line) {
            return None;
        }
        let tiles = match parse_tiles(&line) {
            Ok(t) => t,
            Err(e) => {
                error(&e);
                continue;
            }
        };
        // GameState::new also validates the count and duplicate tiles.
        match GameState::new(&tiles, Player::ME) {
            Ok(_) => return Some(tiles),
            Err(e) => error(&e),
        }
    }
}

pub fn ask_first(mode: Mode) -> Option<Player> {
    let prompt = match mode {
        Mode::Duo => i18n::msg().prompt_first_duo,
        Mode::Solo => i18n::msg().prompt_first_solo,
    };
    loop {
        let line = read_line(prompt)?;
        if line.is_empty() {
            continue;
        }
        if is_quit(&line) {
            return None;
        }
        match line.parse::<Player>() {
            Ok(p) => return Some(p),
            Err(e) => error(&e),
        }
    }
}

pub fn ask_side(tile: Tile) -> Option<Side> {
    loop {
        let prompt = fill(i18n::msg().prompt_side, &[&tile.to_string()]);
        let line = read_line(&prompt)?;
        if line.is_empty() {
            continue;
        }
        if line.eq_ignore_ascii_case(i18n::msg().prompt_cancel)
            || line.eq_ignore_ascii_case("cancel")
        {
            return None;
        }
        match parse_side(&line) {
            Some(s) => return Some(s),
            None => error(i18n::msg().side_hint),
        }
    }
}

pub fn ask_yes_no(prompt: &str) -> bool {
    loop {
        let line = match read_line(prompt) {
            Some(l) => l,
            None => return false,
        };
        match line.to_lowercase().as_str() {
            "y" | "ya" | "yes" => return true,
            "n" | "t" | "tidak" | "no" => return false,
            _ => error(i18n::msg().prompt_yes_no),
        }
    }
}
