//! Short text explaining a recommendation.
//!
//! Turns the numbers behind a recommendation into short text: the two best
//! moves, the gap between them, and how many worlds were sampled. It is off by
//! default and is switched on with [`set_enabled`] (the `--explain` option).

use crate::board::Side;
use crate::engine::Scored;
use crate::i18n::{self, fill};
use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(false);

/// Turns the statistics behind recommendations on or off.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// Whether statistics are shown.
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// The two best moves, the gap between them, and the number of worlds.
/// `options` must be ordered from best to worst. `place` names where a tile goes.
pub fn lines(options: &[Scored], worlds: usize, place: impl Fn(Side) -> String) -> Vec<String> {
    let m = i18n::msg();
    let percent = |v: f64| format!("{:.0}", v * 100.0);
    let mut out: Vec<String> = options
        .iter()
        .take(2)
        .map(|o| {
            fill(
                m.explain_move,
                &[
                    &o.tile.to_string(),
                    &place(o.side),
                    &percent(o.score),
                    &percent(o.std_error),
                    &percent(o.next_pass_rate),
                    &percent(o.locked_rate),
                ],
            )
        })
        .collect();
    if let [best, second, ..] = options {
        let gap = best.score - second.score;
        let noise = best.std_error.hypot(second.std_error);
        let text = if gap <= noise {
            m.explain_close
        } else {
            m.explain_gap
        };
        out.push(fill(
            text,
            &[&format!("{:.1}", gap * 100.0), &worlds.to_string()],
        ));
    }
    out
}
