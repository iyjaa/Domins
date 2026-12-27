pub mod color;
pub mod display;
pub mod flow;
pub mod input;
pub mod result;
pub mod round;
pub mod simulation;

use crate::policy::{self, PolicyRef};
pub const POLICY: PolicyRef = &policy::LockAware;
pub mod tui;
