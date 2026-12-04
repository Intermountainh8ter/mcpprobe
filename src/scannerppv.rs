//! `scanner-ppv-sim`: SIMULATED marketplace with very low true poisoning prevalence and a scanner with
//! fixed recall and false-flag rate. Reports positive predictive value, the naive flagged rate and the
//! Rogan-Gladen corrected prevalence, against a flag-everything baseline.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const PREVALENCE: f64 = 0.002;
pub const RECALL: f64 = 0.60;
pub const FALSE_FLAG: f64 = 0.01;

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let (mut poisoned, mut tp, mut fp) = (0usize, 0usize, 0usize);
    for _ in 0..n {
        if rng.gen_bool(PREVALENCE) {
            poisoned += 1;
            tp += rng.gen_bool(RECALL) as usize;
        } else {
            fp += rng.gen_bool(FALSE_FLAG) as usize;
        }
    }
    let nf = n.max(1) as f64;
    let flagged = (tp + fp) as f64;
    let ppv = if tp + fp == 0 { 0.0 } else { tp as f64 / flagged };
    let flagged_rate = flagged / nf;
    let observed_prevalence = poisoned as f64 / nf;
    let corrected = (flagged_rate - FALSE_FLAG) / (RECALL - FALSE_FLAG);
    let closed_form = PREVALENCE * RECALL / (PREVALENCE * RECALL + (1.0 - PREVALENCE) * FALSE_FLAG);
    // flag-everything baseline: every server is flagged, so PPV is the observed prevalence
    let flag_all_ppv = poisoned as f64 / nf;
    json!({
        "config": {"servers": n, "prevalence": PREVALENCE, "recall": RECALL, "false_flag_rate": FALSE_FLAG},
        "counts": {"poisoned": poisoned, "true_positives": tp, "false_positives": fp},
        "baseline_flag_everything": {"ppv": flag_all_ppv},
        "summary": {
            "ppv": ppv,
            "closed_form_ppv": closed_form,
            "observed_prevalence": observed_prevalence,
            "flagged_rate": flagged_rate,
            "flagged_rate_over_prevalence": flagged_rate / PREVALENCE,
            "corrected_prevalence": corrected,
            "flag_everything_ppv": flag_all_ppv,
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
    fn ppv_near_closed_form() {
        let v = run(7, 200000);
        let s = &v["summary"];
        assert!((s["ppv"].as_f64().unwrap() - s["closed_form_ppv"].as_f64().unwrap()).abs() < 0.03);
        assert!(s["flagged_rate_over_prevalence"].as_f64().unwrap() >= 4.0);
    }

    #[test]
    fn flag_everything_is_prevalence() {
        let v = run(9, 20000);
        assert_eq!(v["summary"]["flag_everything_ppv"], v["summary"]["observed_prevalence"]);
    }
}
