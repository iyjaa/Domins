pub mod input;
pub mod hasil;
pub mod ronde;
pub mod simulasi;
pub mod warna;
pub mod tampilan;

use crate::bot::Policy;
pub const POLICY: Policy = Policy::LockAware;