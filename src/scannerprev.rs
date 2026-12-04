//! `scanner-prevalence-sweep`: SIMULATED scanner with fixed recall and false-flag rate swept over true
//! prevalence. Reports PPV and expected true hits per 1,672 servers at each prevalence.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const RECALL: f64 = 0.90;
pub const FALSE_FLAG: f64 = 0.01;
pub const MARKETPLACE: f64 = 1672.0;
pub const GRID: [f64; 10] = [0.0005, 0.001, 0.0012, 0.002, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2];

pub fn run(seed: u64, n: usize) -> Value {
    let mut cells = Vec::new();
    let mut ppv_at = 0.0;
    let mut hits_at = 0.0;
    let mut below_half_ok = true;
    for (i, &p) in GRID.iter().enumerate() {
        let mut rng = rand_pcg::Pcg64::seed_from_u64(seed.wrapping_add(i as u64));
        let (mut poisoned, mut tp, mut fp) = (0usize, 0usize, 0usize);
        for _ in 0..n {
            if rng.gen_bool(p) {
                poisoned += 1;
                tp += rng.gen_bool(RECALL) as usize;
            } else {
                fp += rng.gen_bool(FALSE_FLAG) as usize;
            }
        }
        let ppv = if tp + fp == 0 { 0.0 } else { tp as f64 / (tp + fp) as f64 };
        let closed = p * RECALL / (p * RECALL + (1.0 - p) * FALSE_FLAG);
        let hits = MARKETPLACE * tp as f64 / n.max(1) as f64;
        if p < 0.01 && ppv >= 0.5 {
            below_half_ok = false;
        }
        if (p - 0.0012).abs() < 1e-12 {
            ppv_at = ppv;
            hits_at = hits;
        }
        cells.push(json!({
            "prevalence": p, "poisoned": poisoned, "true_positives": tp, "false_positives": fp,
            "ppv": ppv, "closed_form_ppv": closed, "true_hits_per_1672": hits,
        }));
    }
    json!({
        "config": {"servers_per_cell": n, "recall": RECALL, "false_flag_rate": FALSE_FLAG, "marketplace_size": MARKETPLACE as u64},
        "cells": cells,
        "summary": {
            "ppv_at_0_0012": ppv_at,
            "closed_form_ppv_at_0_0012": 0.0012 * RECALL / (0.0012 * RECALL + (1.0 - 0.0012) * FALSE_FLAG),
            "true_hits_per_1672_at_0_0012": hits_at,
            "ppv_below_half_under_0_01": below_half_ok,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(3, 5000), run(3, 5000));
    }

    #[test]
    fn ppv_near_closed_form_and_monotone_threshold() {
        let v = run(7, 200000);
        let s = &v["summary"];
        assert!((s["ppv_at_0_0012"].as_f64().unwrap() - s["closed_form_ppv_at_0_0012"].as_f64().unwrap()).abs() < 0.03);
        assert!(s["true_hits_per_1672_at_0_0012"].as_f64().unwrap() < 3.0);
        assert_eq!(s["ppv_below_half_under_0_01"], true);
    }

    #[test]
    fn ppv_rises_with_prevalence() {
        let v = run(7, 200000);
        let c = v["cells"].as_array().unwrap();
        assert!(c.last().unwrap()["ppv"].as_f64().unwrap() > c[0]["ppv"].as_f64().unwrap());
    }
}
