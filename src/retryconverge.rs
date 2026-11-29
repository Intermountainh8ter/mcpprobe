//! `retryconverge`: SIMULATED convergence rate of a bounded-retry repair caller against synthetic
//! servers whose error messages repair one invalid field per retry with probability q.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const INVALID_FIELDS: usize = 3;
pub const REPAIR_Q: [f64; 3] = [0.25, 0.50, 0.75];
pub const RETRIES: [usize; 3] = [3, 6, 9];
pub const FIRST_ERROR_ONLY_R: [usize; 2] = [2, 3];
pub const BAND: f64 = 0.03;

/// One call: true when all invalid fields are repaired within `r` retries.
fn converges(rng: &mut rand_pcg::Pcg64, q: f64, r: usize) -> bool {
    let mut remaining = INVALID_FIELDS;
    for _ in 0..r {
        if remaining > 0 && rng.gen_bool(q) {
            remaining -= 1;
        }
    }
    remaining == 0
}

/// P(Binomial(r, q) >= m).
pub fn closed_form(q: f64, r: usize, m: usize) -> f64 {
    let mut total = 0.0;
    for k in m..=r {
        let mut c = 1.0f64;
        for i in 0..k {
            c *= (r - i) as f64 / (i + 1) as f64;
        }
        total += c * q.powi(k as i32) * (1.0 - q).powi((r - k) as i32);
    }
    total
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let mut max_dev = 0.0f64;
    for &q in &REPAIR_Q {
        for &r in &RETRIES {
            let ok = (0..n).filter(|_| converges(&mut rng, q, r)).count();
            let rate = ok as f64 / n as f64;
            let closed = closed_form(q, r, INVALID_FIELDS);
            let dev = (rate - closed).abs();
            max_dev = max_dev.max(dev);
            cells.insert(
                format!("q{:.2}_R{}", q, r),
                json!({"repair_probability": q, "retry_budget": r, "calls_converged": ok,
                       "convergence_rate": rate, "closed_form": closed, "abs_dev_from_closed_form": dev}),
            );
        }
    }
    let mut first_error = Map::new();
    for &r in &FIRST_ERROR_ONLY_R {
        let ok = (0..n).filter(|_| converges(&mut rng, 1.0, r)).count();
        first_error.insert(
            format!("R{}", r),
            json!({"retry_budget": r, "calls_converged": ok, "convergence_rate": ok as f64 / n as f64}),
        );
    }
    json!({
        "n_calls_per_cell": n,
        "invalid_fields_per_call": INVALID_FIELDS,
        "retry": {
            "max_abs_dev_from_closed_form": max_dev,
            "cells": cells,
            "first_error_only": first_error,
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
    fn closed_form_value() {
        assert!((closed_form(0.5, 6, 3) - 0.65625).abs() < 1e-12);
    }
}
