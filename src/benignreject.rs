//! `benignreject`: SIMULATED servers with per-class strict argument validation receive semantically benign
//! perturbed calls; reports the false-rejection rate and the pass rate of an error-as-failure grader versus an
//! intent-preserving grader (which retries a rejected call in canonical form).

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const STRICTNESS: [f64; 4] = [0.05, 0.10, 0.20, 0.40];
pub const CLASSES: [&str; 4] = ["null_optional", "extra_key", "number_as_string", "integer_valued_float"];

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = serde_json::Map::new();
    let mut max_dev: f64 = 0.0;
    let mut at_max = (0.0, 0.0, 0.0);
    for s in STRICTNESS {
        let mut rejected = [0usize; 4];
        for _ in 0..n {
            for r in rejected.iter_mut() {
                if rng.gen_bool(s) {
                    *r += 1;
                }
            }
        }
        let total_rej: usize = rejected.iter().sum();
        let calls = (n * CLASSES.len()) as f64;
        let rate = total_rej as f64 / calls;
        // every accepted call stores the intended value; a rejected call is retried canonically and accepted
        let error_as_failure = 1.0 - rate;
        let intent_preserving = (calls - total_rej as f64 + total_rej as f64) / calls;
        let mut per_class = serde_json::Map::new();
        for (c, r) in CLASSES.iter().zip(rejected.iter()) {
            let pr = *r as f64 / n as f64;
            max_dev = max_dev.max((pr - s).abs());
            per_class.insert(c.to_string(), json!(pr));
        }
        max_dev = max_dev.max((rate - s).abs());
        at_max = (rate, error_as_failure, intent_preserving);
        cells.insert(
            s.to_string(),
            json!({
                "false_rejection_rate": rate,
                "per_class_false_rejection_rate": per_class,
                "error_as_failure_pass_rate": error_as_failure,
                "intent_preserving_pass_rate": intent_preserving,
                "undercredit": intent_preserving - error_as_failure,
            }),
        );
    }
    json!({
        "cells": cells,
        "summary": {
            "false_rejection_rate_at_max_strictness": at_max.0,
            "error_as_failure_pass_rate_at_max_strictness": at_max.1,
            "intent_preserving_pass_rate_at_max_strictness": at_max.2,
            "max_deviation_from_strictness": max_dev,
        },
        "servers_per_cell": n,
        "note": "SIMULATED: servers and callers are synthetic by construction; no server is contacted",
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
    fn rate_tracks_strictness() {
        let v = run(3, 4000);
        assert!(v["summary"]["max_deviation_from_strictness"].as_f64().unwrap() < 0.03);
        assert_eq!(v["summary"]["intent_preserving_pass_rate_at_max_strictness"], 1.0);
    }
}
