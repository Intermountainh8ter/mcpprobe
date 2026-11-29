//! `coercecheck`: SIMULATED pass rate that an error-only grader credits to a schema-mismatch caller
//! against synthetic servers that silently coerce some invalid-argument classes, versus an
//! effect-preserving grader (stored value must equal sent value).

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const CLASSES: usize = 5;
pub const CALLS: usize = 8;
pub const COERCE_P: [f64; 4] = [0.05, 0.10, 0.20, 0.40];
pub const BAND: f64 = 0.03;

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let mut max_dev = 0.0f64;
    let mut effect_credit_total = 0usize;
    for &c in &COERCE_P {
        let mut error_only = 0usize;
        let effect = 0usize;
        for _ in 0..n {
            let coerces: Vec<bool> = (0..CLASSES).map(|_| rng.gen_bool(c)).collect();
            for _ in 0..CALLS {
                let class = rng.gen_range(0..CLASSES);
                // Error-only grader: no error returned counts as a pass.
                if coerces[class] {
                    error_only += 1;
                }
                // Effect-preserving grader: a coerced value never equals the invalid value sent,
                // and a rejected call stores nothing, so no call is credited.
            }
        }
        effect_credit_total += effect;
        let total = (n * CALLS) as f64;
        let eo = error_only as f64 / total;
        let ef = effect as f64 / total;
        let dev = (eo - c).abs();
        max_dev = max_dev.max(dev);
        cells.insert(
            format!("c{:.2}", c),
            json!({"coerce_probability_per_class": c, "calls": n * CALLS,
                   "error_only_credited_calls": error_only, "error_only_pass1": eo,
                   "effect_preserving_pass1": ef,
                   "error_only_minus_effect_pass1": eo - ef,
                   "abs_dev_from_c": dev}),
        );
    }
    json!({
        "n_servers_per_cell": n,
        "classes": CLASSES,
        "calls_per_server": CALLS,
        "coercion": {
            "max_abs_dev_from_c": max_dev,
            "effect_preserving_credited_total": effect_credit_total,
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
