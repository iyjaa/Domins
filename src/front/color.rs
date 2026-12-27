use crate::flow::{Tone, chance_tone};
use crate::mode::Mode;

/// Wraps text in a color code. Disable with NO_COLOR=1.
pub fn paint(code: &str, text: &str) -> String {
    if std::env::var_os("NO_COLOR").is_some() {
        text.to_string()
    } else {
        format!("\x1b[{}m{}\x1b[0m", code, text)
    }
}

pub fn red(t: &str) -> String {
    paint("31", t)
}

pub fn green(t: &str) -> String {
    paint("32", t)
}

pub fn yellow(t: &str) -> String {
    paint("33", t)
}

pub fn cyan(t: &str) -> String {
    paint("36", t)
}

pub fn bold(t: &str) -> String {
    paint("1", t)
}

/// Color code for the win-chance block: green, yellow, or red background
/// depending on its comparison with the average chance (25% solo, 50% duo).
pub fn chance_style(value: f64, error: f64, mode: Mode) -> &'static str {
    match chance_tone(value, error, mode) {
        Tone::Good => "1;32",
        Tone::Bad => "1;31",
        Tone::Even => "1;33",
    }
}

pub fn error(msg: &str) {
    println!("{}", red(&format!("! {}", msg)));
}
