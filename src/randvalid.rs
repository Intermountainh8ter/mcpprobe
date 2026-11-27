//! `randvalid`: model-free pass rate of a schema-valid uniform random-argument caller on seeded
//! synthetic tools, under an exact-match grader and a validity-only grader.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const N_TRIALS: usize = 8;
pub const DOMAINS: [usize; 4] = [2, 4, 10, 50];

/// Closed-form exact-match pass probability: mean over 1..=3 arguments of (E[1/d])^m.
pub fn closed_form() -> f64 {
    let e = DOMAINS.iter().map(|&d| 1.0 / d as f64).sum::<f64>() / DOMAINS.len() as f64;
    (1..=3).map(|m| e.powi(m)).sum::<f64>() / 3.0
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let (mut exact, mut valid) = (0usize, 0usize);
    for _ in 0..n {
        let m = rng.gen_range(1..=3usize);
        let doms: Vec<usize> = (0..m).map(|_| DOMAINS[rng.gen_range(0..DOMAINS.len())]).collect();
        let target: Vec<usize> = doms.iter().map(|&d| rng.gen_range(0..d)).collect();
        for _ in 0..N_TRIALS {
            let call: Vec<usize> = doms.iter().map(|&d| rng.gen_range(0..d)).collect();
            valid += 1; // drawn inside every domain, so schema-valid by construction
            exact += (call == target) as usize;
        }
    }
    let d = (n * N_TRIALS) as f64;
    json!({
        "n_tasks": n,
        "n_trials": N_TRIALS,
        "floor": {
            "random_caller_pass_rate": exact as f64 / d,
            "validity_only_pass_rate": valid as f64 / d,
            "closed_form_pass_rate": closed_form(),
            "inflation_validity_minus_exact": (valid - exact) as f64 / d,
        },
        "note": "tasks and callers are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_form_value() {
        assert!((closed_form() - 0.0917).abs() < 1e-3);
    }

    #[test]
    fn floor_matches_closed_form_and_is_deterministic() {
        let a = run(7, 2000);
        assert_eq!(a, run(7, 2000));
        let p = a["floor"]["random_caller_pass_rate"].as_f64().unwrap();
        assert!((p - closed_form()).abs() < 0.01);
        assert_eq!(a["floor"]["validity_only_pass_rate"].as_f64().unwrap(), 1.0);
    }
}
