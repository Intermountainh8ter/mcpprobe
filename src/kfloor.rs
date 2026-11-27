//! `kfloor`: model-free pass@1, pass@k and pass^k of an input-oblivious random-argument caller on
//! seeded synthetic tasks, each graded by a lenient (always accepts) or a strict grader.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const N_TRIALS: usize = 8;
pub const K: usize = 4;
pub const LENIENT_SHARE: f64 = 0.2;
pub const STRICT_PASS: f64 = 0.05;

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let (mut lenient, mut p1, mut pk, mut ppk) = (0usize, 0.0, 0.0, 0.0);
    for _ in 0..n {
        let is_lenient = rng.gen_bool(LENIENT_SHARE);
        lenient += is_lenient as usize;
        let c = (0..N_TRIALS).filter(|_| is_lenient || rng.gen_bool(STRICT_PASS)).count();
        p1 += crate::pass_at_k(N_TRIALS, c, 1);
        pk += crate::pass_at_k(N_TRIALS, c, K);
        ppk += crate::pass_power_k(N_TRIALS, c, K);
    }
    let d = n as f64;
    json!({
        "n_tasks": n,
        "n_trials": N_TRIALS,
        "k": K,
        "lenient_share": lenient as f64 / d,
        "strict_pass_prob": STRICT_PASS,
        "floors": {"random_arg": {"pass_at_1": p1 / d, "pass_at_k": pk / d, "pass_hat_k": ppk / d, "pass_at_k_minus_pass_at_1": (pk - p1) / d}},
        "note": "tasks and callers are synthetic by construction; no server is contacted",
    })
}
