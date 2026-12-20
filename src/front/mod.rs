pub mod input;
pub mod result;
pub mod round;
pub mod simulation;
pub mod color;
pub mod display;

use crate::bot::Policy;
pub const POLICY: Policy = Policy::LockAware;