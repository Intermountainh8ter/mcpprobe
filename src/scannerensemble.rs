//! `scanner-ensemble-sim`: SIMULATED three-scanner ensemble. Each scanner has fixed recall and false-flag
//! rate; error correlation rho is the probability that a scanner copies a shared per-server draw instead
//! of flagging independently (marginals unchanged). Reports PPV and recall of a 2-of-3 vote against a
//! single scanner across a rho grid.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const PREVALENCE: f64 = 0.02;
pub const RECALL: f64 = 0.60;
pub const FALSE_FLAG: f64 = 0.02;
pub const RHOS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// P(at least 2 of 3 flag) for a class whose per-scanner flag rate is `p`, under correlation `rho`.
pub fn vote_rate(p: f64, rho: f64) -> f64 {
    let at_least_two = |q: f64| 3.0 * q * q * (1.0 - q) + q * q * q;
    p * at_least_two(rho + (1.0 - rho) * p) + (1.0 - p) * at_least_two((1.0 - rho) * p)
}

fn closed_ppv(rate_pos: f64, rate_neg: f64) -> f64 {
    PREVALENCE * rate_pos / (PREVALENCE * rate_pos + (1.0 - PREVALENCE) * rate_neg)
}

fn flags(rng: &mut rand_pcg::Pcg64, p: f64, rho: f64) -> [bool; 3] {
    let shared = rng.gen_bool(p);
    let mut out = [false; 3];
    for f in out.iter_mut() {
        *f = if rng.gen_bool(rho) { shared } else { rng.gen_bool(p) };
    }
    out
}

fn ratio(a: usize, b: usize) -> f64 {
    if b == 0 { 0.0 } else { a as f64 / b as f64 }
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut cells = Vec::new();
    let mut ppvs = Vec::new();
    for (i, &rho) in RHOS.iter().enumerate() {
        let mut rng = rand_pcg::Pcg64::seed_from_u64(seed.wrapping_add(1000 * i as u64));
        let (mut pos, mut v_tp, mut v_fp, mut s_tp, mut s_fp) = (0usize, 0usize, 0usize, 0usize, 0usize);
        for _ in 0..n {
            let poisoned = rng.gen_bool(PREVALENCE);
            let f = flags(&mut rng, if poisoned { RECALL } else { FALSE_FLAG }, rho);
            let vote = f.iter().filter(|&&x| x).count() >= 2;
            if poisoned {
                pos += 1;
                v_tp += vote as usize;
                s_tp += f[0] as usize;
            } else {
                v_fp += vote as usize;
                s_fp += f[0] as usize;
            }
        }
        let ppv = ratio(v_tp, v_tp + v_fp);
        let single_ppv = ratio(s_tp, s_tp + s_fp);
        ppvs.push(ppv);
        cells.push(json!({
            "rho": rho,
            "ensemble_2of3": {"ppv": ppv, "recall": ratio(v_tp, pos), "true_positives": v_tp, "false_positives": v_fp,
                "closed_form_ppv": closed_ppv(vote_rate(RECALL, rho), vote_rate(FALSE_FLAG, rho)),
                "closed_form_recall": vote_rate(RECALL, rho)},
            "single": {"ppv": single_ppv, "recall": ratio(s_tp, pos), "true_positives": s_tp, "false_positives": s_fp,
                "closed_form_ppv": closed_ppv(RECALL, FALSE_FLAG)},
            "ppv_gain_over_single": ppv - single_ppv,
        }));
    }
    let monotone = ppvs.windows(2).all(|w| w[1] <= w[0]);
    let at = |i: usize| cells[i]["ensemble_2of3"]["ppv"].as_f64().unwrap();
    json!({
        "config": {"servers_per_cell": n, "prevalence": PREVALENCE, "recall": RECALL, "false_flag_rate": FALSE_FLAG, "rho_grid": RHOS},
        "cells": cells,
        "summary": {
            "ppv_2of3_rho_000": at(0),
            "ppv_2of3_rho_050": at(2),
            "ppv_2of3_rho_100": at(4),
            "single_closed_form_ppv": closed_ppv(RECALL, FALSE_FLAG),
            "ppv_non_increasing_in_rho": monotone,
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
    fn vote_rate_limits() {
        // rho = 0: binomial 2-of-3; rho = 1: equals the single-scanner rate
        assert!((vote_rate(0.6, 0.0) - 0.648).abs() < 1e-12);
        assert!((vote_rate(0.6, 1.0) - 0.6).abs() < 1e-12);
    }

    #[test]
    fn ppv_near_closed_form() {
        let v = run(7, 200000);
        for c in v["cells"].as_array().unwrap() {
            let e = &c["ensemble_2of3"];
            assert!((e["ppv"].as_f64().unwrap() - e["closed_form_ppv"].as_f64().unwrap()).abs() < 0.03);
        }
    }
}
