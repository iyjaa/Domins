//! Written guides. Their examples run as part of `cargo test`.

/// Rules of the game, installation, and your first round.
#[doc = include_str!("../docs/start.md")]
pub mod start {}

#[doc = include_str!("../docs/user.md")]
pub mod user {}

#[doc = include_str!("../docs/contributor.md")]
pub mod contributor {}
