//! `flagsweep`: how often a uniform random caller trips the pass@1 >= 5% flag rule on a
//! single-argument task as the argument-space size S and the trial count n vary.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const FLAG_THRESHOLD: f64 = 0.05;
pub const SPACES: [usize; 6] = [2, 4, 8, 16, 32, 64];
pub const TRIALS: [usize; 2] = [8, 20];

pub fn closed_form(s: usize, n: usize) -> f64 {
    1.0 - (1.0 - 1.0 / s as f64).powi(n as i32)
}

pub fn flag_rate(rng: &mut rand_pcg::Pcg64, s: usize, n_trials: usize, n_tasks: usize) -> f64 {
    let mut flagged = 0usize;
    for _ in 0..n_tasks {
        let target = rng.gen_range(0..s);
        let c = (0..n_trials).filter(|_| rng.gen_range(0..s) == target).count();
        if c as f64 / n_trials as f64 >= FLAG_THRESHOLD {
            flagged += 1;
        }
    }
    flagged as f64 / n_tasks as f64
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let mut max_dev: f64 = 0.0;
    let mut rate = std::collections::HashMap::new();
    for &s in &SPACES {
        for &t in &TRIALS {
            let f = flag_rate(&mut rng, s, t, n);
            let cf = closed_form(s, t);
            max_dev = max_dev.max((f - cf).abs());
            rate.insert((s, t), f);
            cells.insert(format!("s{s}_n{t}"), json!({"flag_rate": f, "closed_form": cf, "abs_dev": (f - cf).abs()}));
        }
    }
    json!({
        "n_tasks_per_cell": n,
        "random_caller": {
            "flag_rate_at_arg_space_16": rate[&(16, 8)],
            "flag_rate_at_arg_space_64": rate[&(64, 8)],
            "gain_n8_to_n20_at_arg_space_16": rate[&(16, 20)] - rate[&(16, 8)],
            "max_abs_dev_from_closed_form": max_dev,
            "cells": cells,
        },
        "note": "tasks and callers are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_form_s16() {
        assert!((closed_form(16, 8) - 0.4033).abs() < 1e-3);
    }

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 500), run(7, 500));
    }
}
