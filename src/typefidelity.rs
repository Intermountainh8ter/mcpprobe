//! `typefidelity`: SIMULATED pass rate that an error-only grader and an intent-preserving grader
//! credit to a schema-mismatch caller against synthetic servers that silently coerce some
//! type-confusion classes. Lossless coercions store the intended value; lossy ones do not.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const CLASSES: usize = 4;
/// Classes 0 and 1 (number as string, boolean as string) coerce losslessly.
pub const LOSSLESS: [bool; CLASSES] = [true, true, false, false];
pub const CALLS: usize = 8;
pub const COERCE_P: [f64; 4] = [0.05, 0.10, 0.20, 0.40];
pub const BAND: f64 = 0.03;

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let mut max_dev_eo = 0.0f64;
    let mut max_dev_ip = 0.0f64;
    for &c in &COERCE_P {
        let (mut error_only, mut intent) = (0usize, 0usize);
        for _ in 0..n {
            let coerces: Vec<bool> = (0..CLASSES).map(|_| rng.gen_bool(c)).collect();
            for _ in 0..CALLS {
                let class = rng.gen_range(0..CLASSES);
                if coerces[class] {
                    error_only += 1;
                    if LOSSLESS[class] {
                        intent += 1;
                    }
                }
            }
        }
        let total = (n * CALLS) as f64;
        let eo = error_only as f64 / total;
        let ip = intent as f64 / total;
        max_dev_eo = max_dev_eo.max((eo - c).abs());
        max_dev_ip = max_dev_ip.max((ip - c / 2.0).abs());
        cells.insert(
            format!("c{:.2}", c),
            json!({"coerce_probability_per_class": c, "calls": n * CALLS,
                   "error_only_credited_calls": error_only, "error_only_pass1": eo,
                   "intent_preserving_credited_calls": intent, "intent_preserving_pass1": ip,
                   "lossy_share_of_error_only_credit": if error_only > 0 { 1.0 - intent as f64 / error_only as f64 } else { 0.0 },
                   "error_only_abs_dev_from_c": (eo - c).abs(),
                   "intent_abs_dev_from_half_c": (ip - c / 2.0).abs()}),
        );
    }
    json!({
        "n_servers_per_cell": n,
        "classes": CLASSES,
        "calls_per_server": CALLS,
        "type_fidelity": {
            "max_error_only_abs_dev_from_c": max_dev_eo,
            "max_intent_abs_dev_from_half_c": max_dev_ip,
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

    #[test]
    fn intent_credit_never_exceeds_error_only() {
        let v = run(3, 300);
        for (_, cell) in v["type_fidelity"]["cells"].as_object().unwrap() {
            assert!(cell["intent_preserving_pass1"].as_f64() <= cell["error_only_pass1"].as_f64());
        }
    }
}
