//! `flagrate`: how often the degenerate-caller flag rule (random-argument pass@1 >= 5% over
//! n=8 trials, i.e. at least one pass) fires on seeded synthetic tasks, against the closed form.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const N_TRIALS: usize = 8;
pub const FLAG_THRESHOLD: f64 = 0.05;
pub const DOMAINS: [usize; 4] = [2, 4, 10, 50];

/// Closed-form probability that a task is flagged: mean over 1..=3 arguments and all domain
/// combinations of 1-(1-p)^8 with p the product of 1/d.
pub fn closed_form() -> f64 {
    let mut total = 0.0;
    for m in 1..=3u32 {
        let combos = DOMAINS.len().pow(m);
        let mut s = 0.0;
        for mut i in 0..combos {
            let mut p = 1.0;
            for _ in 0..m {
                p /= DOMAINS[i % DOMAINS.len()] as f64;
                i /= DOMAINS.len();
            }
            s += 1.0 - (1.0 - p).powi(N_TRIALS as i32);
        }
        total += s / combos as f64;
    }
    total / 3.0
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let (mut flagged, mut unflagged) = (0usize, 0usize);
    let mut unflagged_true_p = 0.0;
    for _ in 0..n {
        let m = rng.gen_range(1..=3usize);
        let doms: Vec<usize> = (0..m).map(|_| DOMAINS[rng.gen_range(0..DOMAINS.len())]).collect();
        let target: Vec<usize> = doms.iter().map(|&d| rng.gen_range(0..d)).collect();
        let mut c = 0usize;
        for _ in 0..N_TRIALS {
            let call: Vec<usize> = doms.iter().map(|&d| rng.gen_range(0..d)).collect();
            c += (call == target) as usize;
        }
        if c as f64 / N_TRIALS as f64 >= FLAG_THRESHOLD {
            flagged += 1;
        } else {
            unflagged += 1;
            unflagged_true_p += doms.iter().map(|&d| 1.0 / d as f64).product::<f64>();
        }
    }
    json!({
        "n_tasks": n,
        "n_trials": N_TRIALS,
        "flag": {
            "flagged_fraction": flagged as f64 / n as f64,
            "unflagged_fraction": unflagged as f64 / n as f64,
            "closed_form_flagged_fraction": closed_form(),
            "unflagged_mean_true_random_pass_rate": if unflagged > 0 { unflagged_true_p / unflagged as f64 } else { 0.0 },
        },
        "note": "tasks and callers are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_form_in_range() {
        assert!((0.29..=0.36).contains(&closed_form()));
    }

    #[test]
    fn deterministic_and_close() {
        let a = run(7, 2000);
        assert_eq!(a, run(7, 2000));
        let f = a["flag"]["flagged_fraction"].as_f64().unwrap();
        assert!((f - closed_form()).abs() < 0.02);
    }
}
