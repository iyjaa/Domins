use clap::{Parser, Subcommand, ValueEnum};

use crate::bot::Policy;
use crate::i18n::Lang;
use crate::mode::Mode;
use crate::player::Player;
use crate::rules::{OpeningRule, Variant};

#[derive(Parser, Debug)]
#[command(name = "domins", version, about = "Domins - gaple assistant")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Mulai permainan interaktif
    Play {
        /// Bahasa tampilan
        #[arg(short = 'l', long = "lang", value_enum, default_value_t = Lang::Id)]
        lang: Lang,

        /// Mode solo (default: duo)
        #[arg(short = 's', long = "solo")]
        solo: bool,

        /// Aturan/varian permainan
        #[arg(short = 'm', long = "mode", value_enum, default_value_t = VariantArg::Standard)]
        mode: VariantArg,

        /// Nomor pemain pertama (1-4)
        #[arg(short = 'f', long = "first")]
        first: Option<Player>,
    },

    /// Jalankan simulasi
    Sim {
        #[arg(short = 'l', long = "lang", value_enum, default_value_t = Lang::Id)]
        lang: Lang,

        #[arg(short, long, default_value = "solo")]
        mode: Mode,

        #[arg(short, long, default_value_t = 200)]
        games: usize,

        #[arg(short, long, default_value_t = 100)]
        worlds: usize,

        #[arg(long, default_value = "kunci")]
        engine_policy: Policy,

        #[arg(long, default_value = "greedy")]
        opponent_policy: Policy,

        #[arg(short, long, default_value = "double")]
        rule: OpeningRule,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum VariantArg {
    #[value(alias = "biasa", alias = "b")]
    Standard,
    #[value(alias = "s")]
    Spilang,
}

impl From<VariantArg> for Variant {
    fn from(v: VariantArg) -> Self {
        match v {
            VariantArg::Standard => Variant::Standard,
            VariantArg::Spilang => Variant::Spilang,
        }
    }
}