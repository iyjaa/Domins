use clap::{Parser, Subcommand, ValueEnum, builder::PossibleValue};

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
    /// Starts an interactive game
    Play {
        /// Display language
        #[arg(short = 'l', long = "lang", value_enum, default_value_t = Lang::Id)]
        lang: Lang,

        /// Use solo mode (default: duo)
        #[arg(short = 's', long = "solo")]
        solo: bool,

        /// Game rules or variant
        #[arg(short = 'm', long = "mode", value_enum, default_value = "standard")]
        mode: VariantArg,

        /// First player number (1-4)
        #[arg(short = 'f', long = "first")]
        first: Option<Player>,
    },

    /// Runs a simulation
    Sim {
        #[arg(short = 'l', long = "lang", value_enum, default_value_t = Lang::Id)]
        lang: Lang,

        #[arg(short, long, default_value = "solo")]
        mode: Mode,

        #[arg(short, long, default_value_t = 200)]
        games: usize,

        #[arg(short, long, default_value_t = 100)]
        worlds: usize,

        #[arg(long, default_value = "lock-aware")]
        engine_policy: Policy,

        #[arg(long, default_value = "greedy")]
        opponent_policy: Policy,

        #[arg(short, long, default_value = "double")]
        rule: OpeningRule,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum VariantArg {
    Standard,
    Spilang,
}

impl ValueEnum for VariantArg {
    fn value_variants<'a>() -> &'a [Self] {
        const VARIANTS: &[VariantArg] = &[VariantArg::Standard, VariantArg::Spilang];
        VARIANTS
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        match self {
            VariantArg::Standard => Some(
                PossibleValue::new(crate::i18n::msg().variant_standard)
                    .alias("standard")
                    .alias("biasa")
                    .alias("b"),
            ),
            VariantArg::Spilang => Some(PossibleValue::new("spilang").alias("s")),
        }
    }
}

impl From<VariantArg> for Variant {
    fn from(v: VariantArg) -> Self {
        match v {
            VariantArg::Standard => Variant::Standard,
            VariantArg::Spilang => Variant::Spilang,
        }
    }
}
