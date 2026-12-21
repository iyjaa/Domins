use clap::ValueEnum;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug, ValueEnum, Default)]
pub enum Lang {
    #[default]
    Id,
    En,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::Id => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn current() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::En,
        _ => Lang::Id,
    }
}

pub struct Messages {
    pub welcome: &'static str,
    pub goodbye: &'static str,
    pub mode_label: &'static str,
    pub variant_label: &'static str,
    pub round_title: &'static str,
    pub holding_opener: &'static str,
    pub last_winners: &'static str,
    pub prompt_hand: &'static str,
    pub prompt_first_duo: &'static str,
    pub prompt_first_solo: &'static str,
    pub prompt_turn: &'static str,
    pub prompt_side: &'static str,
    pub cancelled: &'static str,
    pub ask_new_round: &'static str,
    pub round_finished: &'static str,
    pub err_player_num: &'static str,
    pub err_mode: &'static str,
    pub err_variant: &'static str,
    pub sim_header: &'static str,
    pub sim_policy: &'static str,
    pub sim_baseline: &'static str,
    pub sim_engine: &'static str,
    pub sim_diff: &'static str,
    pub sim_time: &'static str,
    pub sim_noise: &'static str,
}

static ID: Messages = Messages {
    welcome: "Domins - bantuan main gaple. Ketik 'bantu' kapan saja.",
    goodbye: "Sampai jumpa.",
    mode_label: "Mode",
    variant_label: "Aturan",
    round_title: "Ronde",
    holding_opener: "Kamu memegang {0}, jadi kamu jalan pertama.",
    last_winners: "Pemenang ronde lalu: {0}",
    prompt_hand: "Batumu (7 batu, contoh 66 63)> ",
    prompt_first_duo: "Siapa jalan pertama? 1=kamu, 2, 3=teman, 4> ",
    prompt_first_solo: "Siapa jalan pertama? 1=kamu, 2, 3, 4> ",
    prompt_turn: "Giliran {0}> ",
    prompt_side: "{0} bisa di dua sisi. Sisi? (ki/ka/batal)> ",
    cancelled: "Dibatalkan",
    ask_new_round: "Ronde baru? (y/n)> ",
    round_finished: "Ronde selesai.",
    err_player_num: "nomor pemain harus 1 sampai 4",
    err_mode: "mode harus duo atau solo",
    err_variant: "aturan harus biasa atau spilang",
    sim_header: "Simulasi {0} ronde, mode {1}, {2} dunia per keputusan.",
    sim_policy: "Engine membayangkan lawan: {0}. Lawan sebenarnya: {1}.",
    sim_baseline: "Tanpa bantuan (bot biasa): {0}% (+-{1})",
    sim_engine: "Dengan Domins:             {0}% (+-{1})",
    sim_diff: "Selisih: {0} poin",
    sim_time: "Waktu: {0} detik",
    sim_noise: "Selisih masih dalam batas kebetulan. Tambah jumlah ronde.",
};

static EN: Messages = Messages {
    welcome: "Domins - gaple assistant. Type 'help' anytime.",
    goodbye: "Goodbye.",
    mode_label: "Mode",
    variant_label: "Rules",
    round_title: "Round",
    holding_opener: "You hold {0}, so you start first.",
    last_winners: "Previous round winners: {0}",
    prompt_hand: "Your hand (7 tiles, e.g. 66 63)> ",
    prompt_first_duo: "Who starts first? 1=you, 2, 3=partner, 4> ",
    prompt_first_solo: "Who starts first? 1=you, 2, 3, 4> ",
    prompt_turn: "Turn {0}> ",
    prompt_side: "{0} can be played on both sides. Side? (left/right/cancel)> ",
    cancelled: "Cancelled",
    ask_new_round: "New round? (y/n)> ",
    round_finished: "Round finished.",
    err_player_num: "player number must be 1 to 4",
    err_mode: "mode must be duo or solo",
    err_variant: "rules must be standard or spilang",
    sim_header: "Simulating {0} rounds, mode {1}, {2} worlds per decision.",
    sim_policy: "Engine imagines opponents: {0}. Actual opponents: {1}.",
    sim_baseline: "Without engine (plain bot): {0}% (+-{1})",
    sim_engine: "With Domins:                {0}% (+-{1})",
    sim_diff: "Difference: {0} points",
    sim_time: "Time: {0} seconds",
    sim_noise: "Difference is within noise. Increase rounds.",
};

pub fn messages(lang: Lang) -> &'static Messages {
    match lang {
        Lang::Id => &ID,
        Lang::En => &EN,
    }
}

pub fn msg() -> &'static Messages {
    messages(current())
}

/// Ganti placeholder `{0}`, `{1}`, ... pada template.
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut s = template.to_string();
    for (i, arg) in args.iter().enumerate() {
        s = s.replace(&format!("{{{}}}", i), arg);
    }
    s
}
