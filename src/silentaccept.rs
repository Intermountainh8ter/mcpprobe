//! `silentaccept`: SIMULATED flag-rule fire rate of a schema-mismatch caller against synthetic
//! servers that silently accept each of five invalid-argument classes with probability p.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const CLASSES: [&str; 5] = ["wrong_type", "missing_field", "oversize", "extra_field", "depth_bomb"];
pub const SILENT_ACCEPT_P: [f64; 4] = [0.0, 0.05, 0.20, 0.50];
pub const TRIALS: usize = 8;
pub const FLAG_THRESHOLD: f64 = 0.05;
pub const BAND: f64 = 0.03;

/// One server: true when the per-class task is flagged (error-only grader passes a silently
/// accepted call, so pass@1 is 1.0 for an accepting class and 0.0 for a rejecting one).
fn server_flagged(rng: &mut rand_pcg::Pcg64, p: f64) -> bool {
    let mut flagged = false;
    for _ in CLASSES {
        let accepts = rng.gen_bool(p);
        let passes = if accepts { TRIALS } else { 0 };
        if passes as f64 / TRIALS as f64 >= FLAG_THRESHOLD {
            flagged = true;
        }
    }
    flagged
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let mut max_dev = 0.0f64;
    let mut control_flagged = 0usize;
    for &p in &SILENT_ACCEPT_P {
        let fired = (0..n).filter(|_| server_flagged(&mut rng, p)).count();
        let rate = fired as f64 / n as f64;
        let closed = 1.0 - (1.0 - p).powi(CLASSES.len() as i32);
        let dev = (rate - closed).abs();
        if p == 0.0 {
            control_flagged = fired;
        } else {
            max_dev = max_dev.max(dev);
        }
        cells.insert(
            format!("p{:.2}", p),
            json!({"silent_accept_probability": p, "servers_flagged": fired,
                   "flag_fire_rate": rate, "closed_form": closed, "abs_dev_from_closed_form": dev}),
        );
    }
    json!({
        "n_servers_per_cell": n,
        "invalid_argument_classes": CLASSES,
        "trials_per_task": TRIALS,
        "flag_threshold_pass_at_1": FLAG_THRESHOLD,
        "silent_accept": {
            "max_abs_dev_from_closed_form": max_dev,
            "control_servers_flagged": control_flagged,
            "cells": cells,
        },
        "note": "SIMULATED: servers and callers are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 500), run(7, 500));
    }
}
