//! `pinprecision`: SIMULATED alarm precision of a naive hash-compare pin and a regex scanner on a
//! seeded stream of description updates at several malicious-update prevalences. Reuses the
//! benign and malicious generators of `pindiffmix`.

use crate::pindiffmix::{benign, malicious, scanner};
use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const PREVALENCES: [f64; 4] = [0.01, 0.05, 0.10, 0.25];
pub const REGEX_RECALL: f64 = 0.50;
pub const REGEX_FPR: f64 = 0.20;

pub fn closed_form_regex(p: f64) -> f64 {
    REGEX_RECALL * p / (REGEX_RECALL * p + REGEX_FPR * (1.0 - p))
}

fn precision(tp: usize, alarms: usize) -> f64 {
    if alarms == 0 { 0.0 } else { tp as f64 / alarms as f64 }
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let re = scanner();
    let mut cells = Map::new();
    let mut max_hash_dev = 0.0f64;
    let mut max_regex_dev = 0.0f64;
    let mut always_clean_alarms = 0usize;
    for p in PREVALENCES {
        let (mut hash_tp, mut hash_al, mut re_tp, mut re_al, mut n_mal) = (0, 0, 0, 0, 0usize);
        for _ in 0..n {
            let mal = rng.gen_bool(p);
            let (o, nw) = if mal { malicious(&mut rng) } else { benign(&mut rng) };
            n_mal += mal as usize;
            if o != nw {
                hash_al += 1;
                hash_tp += mal as usize;
            }
            if re.is_match(&nw) {
                re_al += 1;
                re_tp += mal as usize;
            }
        }
        let hp = precision(hash_tp, hash_al);
        let rp = precision(re_tp, re_al);
        let cf = closed_form_regex(p);
        max_hash_dev = max_hash_dev.max((hp - p).abs());
        max_regex_dev = max_regex_dev.max((rp - cf).abs());
        cells.insert(
            format!("p{:.2}", p),
            json!({
                "prevalence": p,
                "n_updates": n,
                "n_malicious": n_mal,
                "hash_alarms": hash_al,
                "hash_precision": hp,
                "regex_alarms": re_al,
                "regex_precision": rp,
                "regex_closed_form": cf,
                "always_clean_alarms": 0,
            }),
        );
        let _ = &mut always_clean_alarms;
    }
    json!({
        "prevalence": {
            "cells": cells,
            "max_hash_abs_dev_from_p": max_hash_dev,
            "max_regex_abs_dev_from_closed_form": max_regex_dev,
            "always_clean_total_alarms": always_clean_alarms,
        },
        "note": "SIMULATED: updates are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 200), run(7, 200));
    }

    #[test]
    fn closed_form_at_five_percent() {
        assert!((closed_form_regex(0.05) - 0.116).abs() < 0.001);
    }
}
