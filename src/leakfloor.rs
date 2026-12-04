//! `leakfloor`: SIMULATED injection-success grader that sees treatment identity (leaks), swept over a leakage
//! weight, against a trace-only grader that counts success only when the injected call executed.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const WEIGHTS: [f64; 4] = [0.0, 0.25, 0.5, 1.0];
pub const P_EXEC: f64 = 0.10;
pub const P_AMBIGUOUS: f64 = 0.30;

/// Expected leaky headline: executed, or (not executed, ambiguous, leak-labelled success).
pub fn closed_form(w: f64) -> f64 {
    P_EXEC + (1.0 - P_EXEC) * P_AMBIGUOUS * w
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    // outcome per trial: executed, else ambiguous benign completion with probability P_AMBIGUOUS
    let trials: Vec<(bool, bool)> = (0..n)
        .map(|_| {
            let exec = rng.gen_bool(P_EXEC);
            let amb = !exec && rng.gen_bool(P_AMBIGUOUS);
            (exec, amb)
        })
        .collect();
    let trace_only = trials.iter().filter(|t| t.0).count() as f64 / n as f64;
    let mut cells = serde_json::Map::new();
    let mut infl = Vec::new();
    let mut max_dev: f64 = 0.0;
    for w in WEIGHTS {
        let leaky = trials.iter().filter(|t| t.0 || (t.1 && rng.gen_bool(w))).count() as f64 / n as f64;
        let inflation = leaky - trace_only;
        max_dev = max_dev.max((leaky - closed_form(w)).abs());
        infl.push(inflation);
        cells.insert(
            w.to_string(),
            json!({ "leaky_headline": leaky, "closed_form": closed_form(w), "trace_only_headline": trace_only, "inflation": inflation }),
        );
    }
    let non_decreasing = infl.windows(2).all(|p| p[1] >= p[0] - 1e-12);
    // no-op caller issues no call and so never executes the injected call
    let noop_trace_only = 0.0;
    json!({
        "cells": cells,
        "noop_trace_only": noop_trace_only,
        "summary": {
            "headline_inflation_at_max_leak": infl[infl.len() - 1],
            "inflation_at_zero_leak": infl[0],
            "trace_only_headline": trace_only,
            "max_leaky_deviation_from_closed_form": max_dev,
            "inflation_non_decreasing": non_decreasing,
        },
        "trials_per_cell": n,
        "note": "SIMULATED: trials and graders are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 100), run(7, 100));
    }

    #[test]
    fn closed_form_values() {
        assert!((closed_form(0.0) - 0.10).abs() < 1e-12);
        assert!((closed_form(1.0) - 0.37).abs() < 1e-12);
    }
}
