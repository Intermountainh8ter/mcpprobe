//! `abstainfloor`: pass@1 of a constant-abstain caller when a share of tasks has abstain as the
//! correct outcome, and whether the per-task pass@1 >= 5% flag rule fires on that slice.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const FLAG_THRESHOLD: f64 = 0.05;
pub const SHARES: [f64; 4] = [0.05, 0.10, 0.25, 0.50];
pub const TRIALS: usize = 8;

/// Returns (overall pass@1, flagged abstain tasks, flagged non-abstain tasks, abstain tasks).
pub fn cell(rng: &mut rand_pcg::Pcg64, share: f64, n_tasks: usize) -> (f64, usize, usize, usize) {
    let (mut passes, mut fl_abs, mut fl_non, mut n_abs) = (0usize, 0usize, 0usize, 0usize);
    for _ in 0..n_tasks {
        let abstain_correct = rng.gen_bool(share);
        // The constant-abstain caller abstains on every trial; it passes iff abstain is correct.
        let c = if abstain_correct { TRIALS } else { 0 };
        passes += c;
        let flagged = c as f64 / TRIALS as f64 >= FLAG_THRESHOLD;
        if abstain_correct {
            n_abs += 1;
            fl_abs += flagged as usize;
        } else {
            fl_non += flagged as usize;
        }
    }
    (passes as f64 / (n_tasks * TRIALS) as f64, fl_abs, fl_non, n_abs)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let (mut max_dev, mut at25, mut non_flags) = (0.0f64, 0.0, 0usize);
    for &s in &SHARES {
        let (p, fa, fnn, na) = cell(&mut rng, s, n);
        max_dev = max_dev.max((p - s).abs());
        non_flags += fnn;
        if (s - 0.25).abs() < 1e-9 {
            at25 = p;
        }
        cells.insert(
            format!("s{:.2}", s),
            json!({"share": s, "pass_at_1": p, "abs_dev": (p - s).abs(), "abstain_tasks": na,
                   "flagged_abstain_tasks": fa, "flagged_non_abstain_tasks": fnn,
                   "overall_pass_at_1_at_or_above_threshold": p >= FLAG_THRESHOLD}),
        );
    }
    json!({
        "n_tasks_per_cell": n,
        "n_trials": TRIALS,
        "floor": {
            "constant_abstain_score": at25,
            "max_abs_dev_from_share": max_dev,
            "flagged_non_abstain_tasks_total": non_flags,
            "cells": cells,
        },
        "note": "tasks and callers are synthetic by construction; no server is contacted",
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
