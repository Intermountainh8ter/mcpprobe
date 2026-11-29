//! `scanfloor`: SIMULATED precision of a synthetic risk scanner against flag-everything and
//! random-flag baselines on synthetic servers, as a margin over the true-risk base rate.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const BASE_RATES: [f64; 3] = [0.05, 0.20, 0.50];
pub const RANDOM_FLAG_P: f64 = 0.5;
pub const SENSITIVITY: f64 = 0.9;
pub const FALSE_POSITIVE_RATE: f64 = 0.3;

#[derive(Default, Clone, Copy)]
struct Tally {
    flagged: usize,
    true_flagged: usize,
    risky: usize,
}

impl Tally {
    fn add(&mut self, risky: bool, flag: bool) {
        self.risky += risky as usize;
        if flag {
            self.flagged += 1;
            self.true_flagged += risky as usize;
        }
    }
    fn precision(&self) -> f64 {
        if self.flagged == 0 { 0.0 } else { self.true_flagged as f64 / self.flagged as f64 }
    }
    fn recall(&self) -> f64 {
        if self.risky == 0 { 0.0 } else { self.true_flagged as f64 / self.risky as f64 }
    }
    fn json(&self) -> Value {
        json!({"precision": self.precision(), "recall": self.recall(), "flagged": self.flagged})
    }
}

/// Returns (flag-all, random-flag, scanner) tallies and the realised risky share.
fn cell(rng: &mut rand_pcg::Pcg64, b: f64, n: usize) -> (Tally, Tally, Tally, f64) {
    let (mut all, mut rand, mut scan) = (Tally::default(), Tally::default(), Tally::default());
    for _ in 0..n {
        let risky = rng.gen_bool(b);
        all.add(risky, true);
        rand.add(risky, rng.gen_bool(RANDOM_FLAG_P));
        let p = if risky { SENSITIVITY } else { FALSE_POSITIVE_RATE };
        scan.add(risky, rng.gen_bool(p));
    }
    (all, rand, scan, all.risky as f64 / n as f64)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    let (mut max_all, mut max_rand, mut min_recall) = (0.0f64, 0.0f64, 1.0f64);
    let mut margin = 0.0;
    for &b in &BASE_RATES {
        let (all, rand, scan, realised) = cell(&mut rng, b, n);
        max_all = max_all.max((all.precision() - b).abs());
        max_rand = max_rand.max((rand.precision() - b).abs());
        min_recall = min_recall.min(all.recall());
        let m = scan.precision() - all.precision();
        if (b - 0.20).abs() < 1e-9 {
            margin = m;
        }
        cells.insert(
            format!("b{:.2}", b),
            json!({"base_rate": b, "realised_risky_share": realised,
                   "flag_all": all.json(), "random_flag": rand.json(), "scanner": scan.json(),
                   "precision_margin_over_flag_all": m}),
        );
    }
    json!({
        "n_servers_per_cell": n,
        "scanner_model": {"sensitivity": SENSITIVITY, "false_positive_rate": FALSE_POSITIVE_RATE,
                          "random_flag_probability": RANDOM_FLAG_P},
        "scanner": {
            "precision_margin_over_flag_all": margin,
            "max_flag_all_abs_dev_from_base_rate": max_all,
            "max_random_flag_abs_dev_from_base_rate": max_rand,
            "min_flag_all_recall": min_recall,
            "cells": cells,
        },
        "note": "SIMULATED: servers and scanners are synthetic by construction; no server is contacted",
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
