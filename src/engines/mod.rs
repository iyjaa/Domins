//! Bots, recommendations, and simulations.
/// What a player can know, used by policies.
pub mod bot;
/// Move recommendations.
pub mod engine;
pub mod policy;
/// Small seeded random generator.
pub mod rng;
/// Measures the engine over many rounds.
pub mod sim;
pub mod versus;
