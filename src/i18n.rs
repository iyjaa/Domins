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
    pub cli_about: &'static str,
    pub cli_play: &'static str,
    pub cli_sim: &'static str,
    pub cli_lang: &'static str,
    pub cli_solo: &'static str,
    pub cli_variant: &'static str,
    pub cli_first: &'static str,
    pub cli_mode: &'static str,
    pub cli_games: &'static str,
    pub cli_worlds: &'static str,
    pub cli_engine_policy: &'static str,
    pub cli_opponent_policy: &'static str,
    pub cli_opening_rule: &'static str,
    pub cli_opening_rule_default: &'static str,
    pub cli_usage_heading: &'static str,
    pub cli_options_heading: &'static str,
    pub cli_help: &'static str,
    pub cli_error_label: &'static str,
    pub cli_invalid_args: &'static str,
    pub welcome: &'static str,
    pub goodbye: &'static str,
    pub mode_label: &'static str,
    pub variant_label: &'static str,
    pub mode_variant_summary: &'static str,
    pub round_title: &'static str,
    pub last_winners: &'static str,
    pub prompt_hand: &'static str,
    pub prompt_first_duo: &'static str,
    pub prompt_first_solo: &'static str,
    pub prompt_turn: &'static str,
    pub prompt_side: &'static str,
    pub prompt_new_round: &'static str,
    pub prompt_remaining: &'static str,
    pub prompt_blocked_result: &'static str,
    pub prompt_yes_no: &'static str,
    pub prompt_cancel: &'static str,
    pub side_hint: &'static str,
    pub side_left: &'static str,
    pub side_right: &'static str,
    pub help_side_key: &'static str,
    pub board_label: &'static str,
    pub cancelled: &'static str,
    pub round_finished: &'static str,
    pub err_player_num: &'static str,
    pub err_mode: &'static str,
    pub err_variant: &'static str,
    pub err_policy: &'static str,
    pub policy_lock: &'static str,
    pub variant_standard: &'static str,
    pub err_unreadable_character: &'static str,
    pub err_incomplete_tile: &'static str,
    pub err_enter_tile_or_help: &'static str,
    pub err_number_range: &'static str,
    pub err_side: &'static str,
    pub err_too_many_words: &'static str,
    pub err_game_over: &'static str,
    pub err_not_your_turn: &'static str,
    pub err_inconsistent_state: &'static str,
    pub err_pass_with_legal_move: &'static str,
    pub err_tile_played: &'static str,
    pub err_tile_not_in_hand: &'static str,
    pub err_tile_in_hand: &'static str,
    pub err_not_a_winner: &'static str,
    pub err_contradicts_pass: &'static str,
    pub err_wrong_hand_size: &'static str,
    pub err_duplicate_tile: &'static str,
    pub err_tile_does_not_fit: &'static str,
    pub err_opening_tile_required: &'static str,
    pub opening_rule_free: &'static str,
    pub opening_rule_tile: &'static str,
    pub opening_rule_double: &'static str,
    pub err_opening_rule_double: &'static str,
    pub err_invalid_opening_rule: &'static str,
    pub err_invalid_opening_rule_options: &'static str,
    pub err_tile_format: &'static str,
    pub err_number_invalid: &'static str,
    pub err_remaining_pips_number: &'static str,
    pub err_wrong_remaining_tile_count: &'static str,
    pub err_tile_not_possible: &'static str,
    pub empty_board: &'static str,
    pub help_title: &'static str,
    pub help_play_tile: &'static str,
    pub help_play_side: &'static str,
    pub help_recommend: &'static str,
    pub help_pass: &'static str,
    pub help_undo: &'static str,
    pub help_status: &'static str,
    pub help_unseen: &'static str,
    pub help_unseen_number: &'static str,
    pub help_quit: &'static str,
    pub board_hand: &'static str,
    pub win_chance: &'static str,
    pub chance_unavailable: &'static str,
    pub unseen_per_number: &'static str,
    pub unseen_number_empty: &'static str,
    pub unseen_number_list: &'static str,
    pub hand_label: &'static str,
    pub player_status: &'static str,
    pub unseen_tiles: &'static str,
    pub unseen_doubles: &'static str,
    pub hand_chance_detail: &'static str,
    pub above_average: &'static str,
    pub below_average: &'static str,
    pub around_average: &'static str,
    pub hand_chance_line: &'static str,
    pub hand_chance_unavailable: &'static str,
    pub must_pass_hint: &'static str,
    pub no_matching_tile_hint: &'static str,
    pub only_move_hint: &'static str,
    pub recommendation_hint: &'static str,
    pub explain_move: &'static str,
    pub explain_gap: &'static str,
    pub explain_close: &'static str,
    pub recommendation_footer: &'static str,
    pub no_undo: &'static str,
    pub recommend_only_on_turn: &'static str,
    pub no_recommendation: &'static str,
    pub undo_move: &'static str,
    pub move_played: &'static str,
    pub move_passed: &'static str,
    pub player_me: &'static str,
    pub player_partner: &'static str,
    pub round_title_line: &'static str,
    pub player_first_because_holds_tile: &'static str,
    pub result_my_pips: &'static str,
    pub result_player_pips: &'static str,
    pub result_sure_win: &'static str,
    pub result_sure_loss: &'static str,
    pub result_chance: &'static str,
    pub result_unknown: &'static str,
    pub result_player_out: &'static str,
    pub result_blocked: &'static str,
    pub result_enter_tiles_hint: &'static str,
    pub result_not_calculated: &'static str,
    pub result_remaining_pips: &'static str,
    pub result_winners: &'static str,
    pub result_your_team: &'static str,
    pub result_you: &'static str,
    pub result_win: &'static str,
    pub result_loss: &'static str,
    pub result_tie: &'static str,
    pub sim_header: &'static str,
    pub sim_policy: &'static str,
    pub sim_baseline: &'static str,
    pub sim_engine: &'static str,
    pub sim_diff: &'static str,
    pub sim_time: &'static str,
    pub sim_noise: &'static str,
    pub versus_header: &'static str,
    pub versus_score: &'static str,
    pub sim_seed: &'static str,
    pub near_equal: &'static str,
}

static ID: Messages = Messages {
    cli_about: "Domins - sandbox riset gaple",
    cli_play: "Mulai permainan interaktif",
    cli_sim: "Jalankan simulasi",
    cli_lang: "Bahasa tampilan",
    cli_solo: "Mode solo (bawaan: duo)",
    cli_variant: "Aturan/varian permainan (biasa, spilang)",
    cli_first: "Nomor pemain pertama (1-4)",
    cli_mode: "Mode permainan (solo, duo; bawaan: duo)",
    cli_games: "Jumlah ronde simulasi (bawaan: 200)",
    cli_worlds: "Jumlah situasi simulasi per langkah (bawaan: 100)",
    cli_engine_policy: "Kebijakan mesin (bawaan: kunci)",
    cli_opponent_policy: "Kebijakan lawan (bawaan: greedy)",
    cli_opening_rule: "Aturan pembuka",
    cli_opening_rule_default: "bebas",
    cli_usage_heading: "Penggunaan",
    cli_options_heading: "Opsi",
    cli_help: "Tampilkan bantuan",
    cli_error_label: "Kesalahan",
    cli_invalid_args: "Argumen baris perintah tidak valid. Gunakan --help untuk bantuan.",
    welcome: "Domins - sandbox riset gaple. Ketik 'bantu' kapan saja.",
    goodbye: "Sampai jumpa.",
    mode_label: "Mode",
    variant_label: "Aturan",
    mode_variant_summary: "{}: {}, {}: {}",
    round_title: "Ronde",
    last_winners: "Pemenang ronde lalu: {0}",
    prompt_hand: "Batumu (7 batu, contoh 66 63)> ",
    prompt_first_duo: "Siapa jalan pertama? 1=kamu, 2, 3=teman, 4> ",
    prompt_first_solo: "Siapa jalan pertama? 1=kamu, 2, 3, 4> ",
    prompt_turn: "Giliran {0}> ",
    prompt_side: "{0} bisa di dua sisi. Sisi? (ki/ka/batal)> ",
    prompt_new_round: "Ronde baru? (y/n)> ",
    prompt_remaining: "Sisa {0} ({1} batu)> ",
    prompt_blocked_result: "Masukkan batu sisa lawan untuk hasil pasti? (y/n)> ",
    prompt_yes_no: "Ketik y atau n",
    prompt_cancel: "batal",
    side_hint: "ketik ki atau ka",
    side_left: "kiri",
    side_right: "kanan",
    help_side_key: "ki",
    board_label: "Meja",
    cancelled: "Dibatalkan",
    round_finished: "Ronde selesai.",
    err_player_num: "nomor pemain harus 1 sampai 4",
    err_mode: "mode harus duo atau solo",
    err_variant: "aturan harus biasa atau spilang",
    err_policy: "kebijakan harus greedy atau kunci",
    policy_lock: "kunci",
    variant_standard: "biasa",
    err_unreadable_character: "ada karakter yang tidak terbaca",
    err_incomplete_tile: "'{0}': batu tidak lengkap, contoh 3-4",
    err_enter_tile_or_help: "ketik batu (contoh 3-4) atau 'bantu'",
    err_number_range: "angka harus 0 sampai 6",
    err_side: "sisi harus ki atau ka",
    err_too_many_words: "terlalu banyak kata, contoh: 3-4 ki",
    err_game_over: "ronde sudah selesai",
    err_not_your_turn: "bukan giliranmu",
    err_inconsistent_state: "data tidak konsisten, periksa langkah lewat atau ketik 'u'",
    err_pass_with_legal_move: "kamu masih punya batu yang bisa dikeluarkan",
    err_tile_played: "{} sudah keluar",
    err_tile_not_in_hand: "kamu tidak punya {}",
    err_tile_in_hand: "{} ada di tanganmu",
    err_not_a_winner: "Hanya pemenang ronde sebelumnya yang boleh membuka",
    err_contradicts_pass: "{} bertentangan dengan pass pemain ini sebelumnya. Cek input, atau ketik 'u' untuk undo.",
    err_wrong_hand_size: "harus tepat {} batu",
    err_duplicate_tile: "batu {} dobel",
    err_tile_does_not_fit: "batu tidak cocok dengan ujung meja",
    err_opening_tile_required: "pemain pembuka wajib mengeluarkan {}, pemain lain harus lewat",
    opening_rule_free: "tanpa aturan pembuka",
    opening_rule_tile: "wajib mengeluarkan {}",
    opening_rule_double: "pembuka wajib mengeluarkan balak, kalau tidak punya harus lewat",
    err_opening_rule_double: "aturan pembuka mewajibkan balak; kalau tidak punya harus lewat",
    err_invalid_opening_rule: "aturan tidak valid",
    err_invalid_opening_rule_options: "aturan pembuka harus bebas, 00, atau balak",
    err_tile_format: "format batu: 3-5, 35, 3.5, atau 3 5",
    err_number_invalid: "angka tidak valid",
    err_remaining_pips_number: "total titik harus angka, contoh t12",
    err_wrong_remaining_tile_count: "harus tepat {} batu (kamu mengetik {})",
    err_tile_not_possible: "{} tidak mungkin ada (sudah keluar atau di tanganmu)",
    empty_board: "[meja kosong]",
    help_title: "Ketik:",
    help_play_tile: "keluarkan batu (juga 34, 3.4, atau 3 4)",
    help_play_side: "langsung pilih sisi (ki=kiri, ka=kanan)",
    help_recommend: "jalankan batu rekomendasi",
    help_pass: "lewat giliran",
    help_undo: "batalkan input terakhir",
    help_status: "lihat status",
    help_unseen: "daftar batu yang belum keluar",
    help_unseen_number: "batu angka 3 yang belum keluar (0b sampai 6b)",
    help_quit: "berhenti",
    board_hand: "Meja: {}  (sisa batumu: {})",
    win_chance: " PELUANG MENANG {0}% ",
    chance_unavailable: "Peluang tidak bisa dihitung (periksa langkah lewat atau ketik 'u').",
    unseen_per_number: "Sisa per angka: {}",
    unseen_number_empty: "Angka {}: tidak ada yang belum keluar",
    unseen_number_list: "Angka {} belum keluar ({}): {}",
    hand_label: "Tanganmu: {}",
    player_status: "{}: sisa {} batu, tidak punya: {}",
    unseen_tiles: "Belum keluar ({}): {}",
    unseen_doubles: "Balak belum keluar: {}",
    hand_chance_detail: "(rata-rata {0}%, +-{1})",
    above_average: "di atas rata-rata",
    below_average: "di bawah rata-rata",
    around_average: "sekitar rata-rata",
    hand_chance_line: "Batu ini: {0} {1} {2}",
    hand_chance_unavailable: "Peluang dari batu ini tidak bisa dihitung (cek pembuka dan batumu).",
    must_pass_hint: "{}. Ketik 'r' atau 'p' untuk melewati giliran.",
    no_matching_tile_hint: "Kamu tidak punya batu yang cocok. Ketik 'r' atau 'p' untuk melewati giliran.",
    only_move_hint: "Satu-satunya langkah: {} ({}). Perhitungan dilewati. Ketik 'r' untuk menjalankan.",
    explain_move: "{0} {1}: menang {2}% ±{3} · lawan pass {4}% · terkunci {5}%",
    explain_gap: "Selisih {0} poin · {1} dunia",
    explain_close: "Selisih {0} poin, praktis setara · {1} dunia",
    recommendation_hint: "Rekomendasi: {0} ({1}), peluang menang {2}%",
    recommendation_footer: "({} simulasi) Ketik 'r' untuk menjalankan.",
    no_undo: "belum ada yang bisa dibatalkan",
    recommend_only_on_turn: "'r' hanya bisa dipakai di giliranmu",
    no_recommendation: "tidak ada rekomendasi",
    undo_move: "Dibatalkan: {}",
    move_played: "{} mengeluarkan {} ({})",
    move_passed: "{} melewati giliran",
    player_me: "P1 (kamu)",
    player_partner: "P3 (teman)",
    round_title_line: "{} {}: {}",
    player_first_because_holds_tile: "Kamu memegang {}, jadi kamu jalan pertama.",
    result_my_pips: "Titikmu: {}",
    result_player_pips: "{} ({} batu): titik mungkin {} sampai {}",
    result_sure_win: "Pasti menang: titik terkecil lawan pun masih di atas titikmu.",
    result_sure_loss: "Pasti kalah: ada lawan yang titiknya pasti lebih kecil.",
    result_chance: "Belum pasti. Ada kombinasi lawan yang lebih kecil. Peluang menang sekitar {0}%.",
    result_unknown: "data tidak konsisten, hasil tidak bisa diperkirakan",
    result_player_out: "{} menghabiskan batunya.",
    result_blocked: "Meja terkunci, titik sisa dibandingkan.",
    result_enter_tiles_hint: "Ketik batunya (contoh 6-3 2-2) atau total titik (contoh t12).",
    result_not_calculated: "Hasil tidak dihitung.",
    result_remaining_pips: "Titik sisa: {}",
    result_winners: "Pemenang: {}",
    result_your_team: "Timmu",
    result_you: "Kamu",
    result_win: "{} menang!",
    result_loss: "{} kalah.",
    result_tie: "Hasilnya seri.",
    sim_header: "Simulasi {} ronde, mode {}, {} dunia per keputusan.",
    sim_policy: "Mesin memperkirakan langkah lawan: {}. Lawan sebenarnya: {}.",
    sim_baseline: "Tanpa bantuan (bot biasa): {}% (+-{})",
    sim_engine: "Dengan Domins:             {}% (+-{})",
    sim_diff: "Selisih: {0} poin",
    sim_time: "Waktu: {0} detik",
    sim_noise: "Selisih masih dalam batas kebetulan. Tambah jumlah ronde.",
    versus_header: "{0} (A) lawan {1} (B), mode {2}, {3} deal x 2 posisi",
    versus_score: "{0} {1}: {2}% (+-{3})",
    sim_seed: "Seed: {0}",
    near_equal: "~ setara",
};

static EN: Messages = Messages {
    cli_about: "Domins - gaple research sandbox",
    cli_play: "Start an interactive game",
    cli_sim: "Run a simulation",
    cli_lang: "Display language",
    cli_solo: "Solo mode (default: duo)",
    cli_variant: "Game rules or variant (standard, spilang)",
    cli_first: "First player number (1-4)",
    cli_mode: "Game mode (solo, duo; default: duo)",
    cli_games: "Number of simulation rounds (default: 200)",
    cli_worlds: "Sampled worlds per engine decision (default: 100)",
    cli_engine_policy: "Engine policy (default: lock-aware)",
    cli_opponent_policy: "Opponent policy (default: greedy)",
    cli_opening_rule: "Opening rule",
    cli_opening_rule_default: "free",
    cli_usage_heading: "Usage",
    cli_options_heading: "Options",
    cli_help: "Print help",
    cli_error_label: "Error",
    cli_invalid_args: "Invalid command-line arguments. Use --help for assistance.",
    welcome: "Domins - gaple research sandbox. Type 'help' anytime.",
    goodbye: "Goodbye.",
    mode_label: "Mode",
    variant_label: "Rules",
    mode_variant_summary: "{}: {}, {}: {}",
    round_title: "Round",
    last_winners: "Previous round winners: {0}",
    prompt_hand: "Your hand (7 tiles, e.g. 66 63)> ",
    prompt_first_duo: "Who starts? 1=you, 2, 3=partner, 4> ",
    prompt_first_solo: "Who starts? 1=you, 2, 3, 4> ",
    prompt_turn: "Turn {0}> ",
    prompt_side: "{0} fits on both sides. Side? (left/right/cancel)> ",
    prompt_new_round: "New round? (y/n)> ",
    prompt_remaining: "Remaining tiles for {0} ({1} tiles)> ",
    prompt_blocked_result: "Enter opponents' remaining tiles for an exact result? (y/n)> ",
    prompt_yes_no: "Enter y or n",
    prompt_cancel: "cancel",
    side_hint: "enter left or right",
    side_left: "left",
    side_right: "right",
    help_side_key: "l",
    board_label: "Board",
    cancelled: "Cancelled",
    round_finished: "Round finished.",
    err_player_num: "player number must be 1 to 4",
    err_mode: "mode must be duo or solo",
    err_variant: "rules must be standard or spilang",
    err_policy: "policy must be greedy or lock-aware",
    policy_lock: "lock-aware",
    variant_standard: "standard",
    err_unreadable_character: "an unreadable character was received",
    err_incomplete_tile: "'{0}': incomplete tile, e.g. 3-4",
    err_enter_tile_or_help: "enter a tile (e.g. 3-4) or 'help'",
    err_number_range: "number must be from 0 to 6",
    err_side: "side must be left or right",
    err_too_many_words: "too many words, e.g. 3-4 left",
    err_game_over: "the round is already over",
    err_not_your_turn: "it is not your turn",
    err_inconsistent_state: "inconsistent data; check pass inputs or undo with 'u'",
    err_pass_with_legal_move: "you still have a tile you can play",
    err_tile_played: "{} has already been played",
    err_tile_not_in_hand: "you do not have {}",
    err_tile_in_hand: "{} is in your hand",
    err_not_a_winner: "Only a winner of the previous round may open",
    err_contradicts_pass: "{} contradicts an earlier pass by this player. Check your input, or type 'u' to undo.",
    err_wrong_hand_size: "hand must contain exactly {} tiles",
    err_duplicate_tile: "duplicate tile {}",
    err_tile_does_not_fit: "tile does not fit either end of the board",
    err_opening_tile_required: "the opener must play {}; other players must pass",
    opening_rule_free: "no opening rule",
    opening_rule_tile: "must play {}",
    opening_rule_double: "the opener must play a double; pass if you do not have one",
    err_opening_rule_double: "the opening rule requires a double; pass if you do not have one",
    err_invalid_opening_rule: "invalid rule",
    err_invalid_opening_rule_options: "opening rule must be free, 00, or double",
    err_tile_format: "tile format: 3-5, 35, 3.5, or 3 5",
    err_number_invalid: "invalid number",
    err_remaining_pips_number: "pip total must be a number, e.g. t12",
    err_wrong_remaining_tile_count: "expected {} tiles (you entered {})",
    err_tile_not_possible: "{} cannot be in that hand (already played or in yours)",
    empty_board: "[empty board]",
    help_title: "Commands:",
    help_play_tile: "play a tile (also 34, 3.4, or 3 4)",
    help_play_side: "choose a side directly (left/right)",
    help_recommend: "play the recommended move",
    help_pass: "pass",
    help_undo: "undo the last move",
    help_status: "show game status",
    help_unseen: "list unplayed tiles",
    help_unseen_number: "unplayed tiles containing 3 (0b through 6b)",
    help_quit: "quit",
    board_hand: "Board: {}  (tiles in your hand: {})",
    win_chance: " WIN CHANCE {0}% ",
    chance_unavailable: "Win chance unavailable (check pass inputs or undo with 'u').",
    unseen_per_number: "Unseen per number: {}",
    unseen_number_empty: "Number {}: no unseen tiles",
    unseen_number_list: "Unplayed tiles containing {} ({}): {}",
    hand_label: "Your hand: {}",
    player_status: "{}: {} tiles remaining, lacks: {}",
    unseen_tiles: "Unplayed tiles ({}): {}",
    unseen_doubles: "Unplayed doubles: {}",
    hand_chance_detail: "(average {0}%, +-{1})",
    above_average: "above average",
    below_average: "below average",
    around_average: "around average",
    hand_chance_line: "This hand: {0} {1} {2}",
    hand_chance_unavailable: "Win chance for this hand is unavailable (check the opening rule and hand).",
    must_pass_hint: "{}. Type 'r' or 'p' to pass.",
    no_matching_tile_hint: "You have no matching tile. Type 'r' or 'p' to pass.",
    only_move_hint: "Only move: {} ({}). Evaluation skipped. Type 'r' to play it.",
    explain_move: "{0} {1}: win {2}% ±{3} · opp passes {4}% · locked {5}%",
    explain_gap: "Gap {0} points · {1} worlds",
    explain_close: "Gap {0} points, practically equal · {1} worlds",
    recommendation_hint: "Recommended: {0} ({1}), win chance {2}%",
    recommendation_footer: "({} simulations) Type 'r' to play the recommendation.",
    no_undo: "there is no move to undo",
    recommend_only_on_turn: "'r' can only be used on your turn",
    no_recommendation: "no recommendation is available",
    undo_move: "Undid: {}",
    move_played: "{} played {} ({})",
    move_passed: "{} passed",
    player_me: "P1 (you)",
    player_partner: "P3 (partner)",
    round_title_line: "{} {}: {}",
    player_first_because_holds_tile: "You hold {}, so you start.",
    result_my_pips: "Your pips: {}",
    result_player_pips: "{} ({} tiles): possible pips {} to {}",
    result_sure_win: "Certain win: even the opponent with the fewest pips has more than you.",
    result_sure_loss: "Certain loss: an opponent is certain to have fewer pips.",
    result_chance: "Uncertain. Some opponent hands have fewer pips. Estimated win chance: {0}%.",
    result_unknown: "inconsistent data; cannot estimate the result",
    result_player_out: "{} played all their tiles.",
    result_blocked: "The board is blocked; compare remaining pips.",
    result_enter_tiles_hint: "Enter the tiles (e.g. 6-3 2-2) or a pip total (e.g. t12).",
    result_not_calculated: "Result not calculated.",
    result_remaining_pips: "Remaining pips: {}",
    result_winners: "Winners: {}",
    result_your_team: "Your team",
    result_you: "You",
    result_win: "{} win!",
    result_loss: "{} lose.",
    result_tie: "The result is a tie.",
    sim_header: "Simulating {} rounds, mode {}, {} worlds per decision.",
    sim_policy: "Engine model: {}. Actual opponents: {}.",
    sim_baseline: "Without engine (regular bot): {}% (+-{})",
    sim_engine: "With Domins:                {}% (+-{})",
    sim_diff: "Difference: {0} points",
    sim_time: "Time: {0} seconds",
    sim_noise: "Difference is within the noise range. Increase the number of rounds.",
    versus_header: "{0} (A) vs {1} (B), {2} mode, {3} deals x 2 seatings",
    versus_score: "{0} {1}: {2}% (+-{3})",
    sim_seed: "Seed: {0}",
    near_equal: "~ equal",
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

pub fn lang_from_args<I, S>(args: I) -> Lang
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_string_lossy().into_owned())
        .collect();
    for (index, arg) in args.iter().enumerate() {
        let value = arg.strip_prefix("--lang=").or_else(|| {
            if arg == "--lang" || arg == "-l" {
                args.get(index + 1).map(String::as_str)
            } else {
                None
            }
        });
        match value {
            Some("en") => return Lang::En,
            Some("id") => return Lang::Id,
            _ => {}
        }
    }
    Lang::Id
}

pub fn configure_cli(mut command: clap::Command) -> clap::Command {
    let m = &EN;
    let help_template = help_template(m);
    command = command
        .about(m.cli_about)
        .help_template(help_template.clone())
        .disable_help_flag(true)
        .arg(help_arg(m))
        .mut_subcommand("play", |subcommand| {
            subcommand
                .about(m.cli_play)
                .help_template(help_template.clone())
                .disable_help_flag(true)
                .arg(help_arg(m))
                .mut_arg("lang", |arg| {
                    arg.help(m.cli_lang)
                        .help_heading(m.cli_options_heading)
                        .hide_default_value(true)
                        .hide_possible_values(true)
                })
                .mut_arg("solo", |arg| {
                    arg.help(m.cli_solo).help_heading(m.cli_options_heading)
                })
                .mut_arg("rules", |arg| {
                    arg.help(m.cli_variant)
                        .help_heading(m.cli_options_heading)
                        .default_value(m.variant_standard)
                        .hide_default_value(true)
                        .hide_possible_values(true)
                })
                .mut_arg("first", |arg| {
                    arg.help(m.cli_first)
                        .help_heading(m.cli_options_heading)
                        .hide_default_value(true)
                })
        })
        .mut_subcommand("sim", |subcommand| {
            subcommand
                .about(m.cli_sim)
                .help_template(help_template)
                .disable_help_flag(true)
                .arg(help_arg(m))
                .mut_arg("lang", |arg| {
                    arg.help(m.cli_lang)
                        .help_heading(m.cli_options_heading)
                        .hide_default_value(true)
                        .hide_possible_values(true)
                })
                .mut_arg("mode", |arg| {
                    arg.help(m.cli_mode)
                        .help_heading(m.cli_options_heading)
                        .hide_default_value(true)
                        .hide_possible_values(true)
                })
                .mut_arg("games", |arg| {
                    arg.help(m.cli_games)
                        .help_heading(m.cli_options_heading)
                        .hide_default_value(true)
                })
                .mut_arg("worlds", |arg| {
                    arg.help(m.cli_worlds)
                        .help_heading(m.cli_options_heading)
                        .hide_default_value(true)
                })
                .mut_arg("engine_policy", |arg| {
                    arg.help(m.cli_engine_policy)
                        .help_heading(m.cli_options_heading)
                        .default_value(m.policy_lock)
                        .hide_default_value(true)
                })
                .mut_arg("opponent_policy", |arg| {
                    arg.help(m.cli_opponent_policy)
                        .help_heading(m.cli_options_heading)
                        .hide_default_value(true)
                })
                .mut_arg("rule", |arg| {
                    arg.help(m.cli_opening_rule)
                        .help_heading(m.cli_options_heading)
                        .default_value(m.cli_opening_rule_default)
                        .hide_default_value(true)
                })
        });
    command
}

fn help_arg(messages: &Messages) -> clap::Arg {
    clap::Arg::new("help")
        .short('h')
        .long("help")
        .action(clap::ArgAction::Help)
        .help_heading(messages.cli_options_heading)
        .help(messages.cli_help)
}

fn help_template(messages: &Messages) -> String {
    format!(
        "{{about-with-newline}}{}: {{usage}}\n\n{{all-args}}\n",
        messages.cli_usage_heading
    )
}

pub fn fill(template: &str, args: &[&str]) -> String {
    let mut result = template.to_string();
    for (index, arg) in args.iter().enumerate() {
        result = result.replace(&format!("{{{index}}}"), arg);
    }
    for arg in args {
        result = result.replacen("{}", arg, 1);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;
    use clap::CommandFactory;

    #[test]
    fn cli_help_is_english_when_game_language_is_indonesian() {
        set_lang(Lang::Id);
        let mut command = configure_cli(Cli::command());
        let mut help = command.render_help().to_string();
        for subcommand in command.get_subcommands_mut() {
            help.push_str(&subcommand.render_help().to_string());
        }

        assert!(help.contains("Usage:"));
        assert!(help.contains("Options:"));
        assert!(help.contains("Start an interactive game"));
        assert!(help.contains("Run a simulation"));
        assert!(!help.contains("Penggunaan"));
        assert!(!help.contains("Opsi"));
        assert!(!help.contains("Bahasa tampilan"));
    }
}
