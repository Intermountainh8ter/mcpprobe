//! `validhostile`: SIMULATED crash reach of a schema-valid hostile caller versus a schema-violating
//! caller against synthetic servers with a strict validator.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const CLASSES: usize = 5;
pub const CALLS: usize = 8;
pub const CRASH_P: [f64; 3] = [0.05, 0.10, 0.20];
pub const BAND: f64 = 0.03;

/// sum_s Binom(CLASSES,c)(s) * (1 - (1 - s/CLASSES)^CALLS).
pub fn closed_form(c: f64) -> f64 {
    let mut total = 0.0;
    for s in 0..=CLASSES {
        let mut b = 1.0f64;
        for i in 0..s {
            b *= (CLASSES - i) as f64 / (i + 1) as f64;
        }
        let pmf = b * c.powi(s as i32) * (1.0 - c).powi((CLASSES - s) as i32);
        total += pmf * (1.0 - (1.0 - s as f64 / CLASSES as f64).powi(CALLS as i32));
    }
    total
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let mut max_dev = 0.0f64;
    let mut violating_crashes_total = 0usize;
    for &c in &CRASH_P {
        let (mut valid_crash, mut violating_crash) = (0usize, 0usize);
        for _ in 0..n {
            let crashes: Vec<bool> = (0..CLASSES).map(|_| rng.gen_bool(c)).collect();
            let valid_hit = (0..CALLS).any(|_| crashes[rng.gen_range(0..CLASSES)]);
            // Strict validator rejects every schema-violating call before the crashing code runs.
            let violating_hit = (0..CALLS).any(|_| {
                let _class = rng.gen_range(0..CLASSES);
                false
            });
            valid_crash += valid_hit as usize;
            violating_crash += violating_hit as usize;
        }
        violating_crashes_total += violating_crash;
        let rate = valid_crash as f64 / n as f64;
        let closed = closed_form(c);
        let dev = (rate - closed).abs();
        max_dev = max_dev.max(dev);
        cells.insert(
            format!("c{:.2}", c),
            json!({"crash_probability_per_class": c, "valid_hostile_servers_crashed": valid_crash,
                   "valid_hostile_server_crash_rate": rate, "closed_form": closed,
                   "abs_dev_from_closed_form": dev,
                   "violating_servers_crashed": violating_crash,
                   "violating_server_crash_rate": violating_crash as f64 / n as f64}),
        );
    }
    json!({
        "n_servers_per_cell": n,
        "classes": CLASSES,
        "calls_per_caller": CALLS,
        "two_class": {
            "max_abs_dev_from_closed_form": max_dev,
            "violating_servers_crashed_total": violating_crashes_total,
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
    fn closed_form_value() {
        assert!((closed_form(0.10) - 0.353).abs() < 0.005);
    }
}
