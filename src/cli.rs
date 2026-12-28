use clap::{Parser, Subcommand, ValueEnum, builder::PossibleValue};

use crate::i18n::Lang;
use crate::mode::Mode;
use crate::player::Player;
use crate::policy::{self, PolicyRef};
use crate::rules::{OpeningRule, Variant};

#[derive(Parser, Debug)]
#[command(
    name = "domins",
    version,
    about = "Domins - gaple research sandbox",
    flatten_help = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Start an interactive game
    Play {
        /// Display language
        #[arg(short = 'l', long = "lang", value_enum, default_value_t = Lang::En)]
        lang: Lang,

        /// Use solo mode (default: duo)
        #[arg(short = 's', long = "solo", conflicts_with = "duo")]
        solo: bool,

        /// Use duo mode (default)
        #[arg(short = 'd', long = "duo", conflicts_with = "solo")]
        duo: bool,

        /// Game rules or variant
        #[arg(
            short = 'r',
            long = "rules",
            short_alias = 'm',
            alias = "mode",
            value_enum,
            default_value = "standard"
        )]
        rules: VariantArg,

        /// First player number (1-4)
        #[arg(short = 'f', long = "first")]
        first: Option<Player>,

        /// Full-screen interface
        #[arg(long)]
        tui: bool,

        /// Show the statistics behind each recommendation
        #[arg(long)]
        explain: bool,
    },

    /// Run a simulation
    Sim {
        /// Display language
        #[arg(short = 'l', long = "lang", value_enum, default_value_t = Lang::En)]
        lang: Lang,

        /// Game mode (solo, duo)
        #[arg(short, long, default_value = "duo")]
        mode: Mode,

        /// Number of simulation rounds
        #[arg(
            short,
            long,
            default_value_t = 200,
            value_parser = clap::builder::RangedU64ValueParser::<usize>::new().range(1..)
        )]
        games: usize,

        /// Sampled worlds per engine decision
        #[arg(
            short,
            long,
            default_value_t = 100,
            value_parser = clap::builder::RangedU64ValueParser::<usize>::new().range(1..)
        )]
        worlds: usize,

        /// Engine policy
        #[arg(long, default_value = "lock-aware", value_parser = policy::find)]
        engine_policy: PolicyRef,

        /// Opponent policy
        #[arg(long, default_value = "greedy", value_parser = policy::find)]
        opponent_policy: PolicyRef,

        /// Opening rule
        #[arg(short, long, default_value = "free")]
        rule: OpeningRule,

        /// Random seed, to reproduce a run
        #[arg(long)]
        seed: Option<u64>,
    },

    /// Play two policies against each other
    Versus {
        /// Display language
        #[arg(short = 'l', long = "lang", value_enum, default_value_t = Lang::En)]
        lang: Lang,

        /// First policy
        #[arg(short, value_parser = policy::find)]
        a: PolicyRef,

        /// Second policy
        #[arg(short, value_parser = policy::find)]
        b: PolicyRef,

        /// Game mode (solo, duo)
        #[arg(short, long, default_value = "duo")]
        mode: Mode,

        /// Number of deals; each is played twice with seats swapped
        #[arg(
            short,
            long,
            default_value_t = 1000,
            value_parser = clap::builder::RangedU64ValueParser::<usize>::new().range(1..)
        )]
        games: usize,

        /// Opening rule
        #[arg(short, long, default_value = "free")]
        rule: OpeningRule,

        /// Random seed, to reproduce a run
        #[arg(long)]
        seed: Option<u64>,

        /// Write one CSV row per round to this file
        #[arg(long)]
        csv: Option<std::path::PathBuf>,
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
                PossibleValue::new("standard")
                    .alias("standar")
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
