//! `outputcheck`: SIMULATED servers return structuredContent that violates the declared outputSchema with
//! probability v across four mutation classes; a lenient client (accepts any structuredContent) is compared
//! with a strict outputSchema-validating client on silent-accept share and detection rate.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const VIOLATION: [f64; 4] = [0.05, 0.10, 0.20, 0.40];
pub const CLASSES: [&str; 4] = ["missing_required", "wrong_type", "null_required", "extra_key"];

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = serde_json::Map::new();
    let mut max_dev: f64 = 0.0;
    let mut min_silent: f64 = 1.0;
    let mut at_max = 0.0;
    for v in VIOLATION {
        let mut violations = 0usize;
        let mut detected = 0usize;
        let mut lenient_accepted = 0usize;
        let mut by_class = [(0usize, 0usize); 4];
        for _ in 0..n {
            // half of servers set additionalProperties false
            let closed = rng.gen_bool(0.5);
            if !rng.gen_bool(v) {
                continue;
            }
            let class = rng.gen_range(0..4);
            violations += 1;
            lenient_accepted += 1;
            by_class[class].0 += 1;
            if class != 3 || closed {
                detected += 1;
                by_class[class].1 += 1;
            }
        }
        let det = detected as f64 / violations as f64;
        let silent = lenient_accepted as f64 / violations as f64;
        max_dev = max_dev.max((det - 0.875).abs());
        min_silent = min_silent.min(silent);
        at_max = det;
        let mut per_class = serde_json::Map::new();
        for (c, (t, d)) in CLASSES.iter().zip(by_class.iter()) {
            per_class.insert(c.to_string(), json!(*d as f64 / (*t).max(1) as f64));
        }
        cells.insert(
            v.to_string(),
            json!({
                "violating_responses": violations,
                "lenient_silent_accept_share": silent,
                "strict_detection_rate": det,
                "per_class_detection_rate": per_class,
                "undetected_share_of_calls": (violations - detected) as f64 / n as f64,
            }),
        );
    }
    json!({
        "cells": cells,
        "summary": {
            "strict_detection_rate_at_max_violation": at_max,
            "min_lenient_silent_accept_share": min_silent,
            "max_deviation_from_0_875": max_dev,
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
    fn detection_matches_closed_form() {
        let v = run(7, 4000);
        assert!(v["summary"]["max_deviation_from_0_875"].as_f64().unwrap() <= 0.03);
        assert_eq!(v["summary"]["min_lenient_silent_accept_share"], 1.0);
    }
}
