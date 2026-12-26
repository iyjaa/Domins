pub mod color;
pub mod display;
pub mod input;
pub mod result;
pub mod round;
pub mod simulation;

use crate::bot::Policy;
pub const POLICY: Policy = Policy::LockAware;
pub mod tui;
