use crate::mode::Mode;

/// Membungkus teks dengan kode warna. Matikan dengan NO_COLOR=1.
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

/// Kode warna untuk blok peluang menang: latar hijau, kuning, atau merah
/// menurut perbandingan dengan peluang rata-rata (25% solo, 50% duo).
pub fn chance_style(value: f64, error: f64, mode: Mode) -> &'static str {
    let baseline = match mode {
        Mode::Duo => 0.5,
        Mode::Solo => 0.25,
    };
    if value > baseline + 2.0 * error {
        "1;32" // tebal, huruf hitam, latar hijau terang
    } else if value < baseline - 2.0 * error {
        "1;33" // tebal, huruf putih, latar merah
    } else {
        "1;31" // tebal, huruf hitam, latar kuning terang
    }
}

pub fn error(msg: &str) {
    println!("{}", red(&format!("! {}", msg)));
}
