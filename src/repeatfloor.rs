//! `repeatfloor`: SIMULATED outcome shares of a degenerate caller sending repeated and empty
//! arguments to synthetic servers with fixed per-call crash and silent-accept probabilities.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const P_CRASH: f64 = 0.05;
pub const P_SILENT_EMPTY: f64 = 0.2;
pub const REPEATS: [usize; 4] = [1, 2, 4, 8];

pub fn closed_form(m: usize) -> f64 {
    1.0 - (1.0 - P_CRASH).powi(m as i32)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    // repeated class: each server sees 8 identical calls; crash share after the first m calls
    let max_m = *REPEATS.last().unwrap();
    let mut first_crash: Vec<usize> = Vec::with_capacity(n);
    for _ in 0..n {
        let mut at = usize::MAX;
        for call in 1..=max_m {
            if rng.gen_bool(P_CRASH) {
                at = call;
                break;
            }
        }
        first_crash.push(at);
    }
    let mut shares = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut vals: Vec<f64> = Vec::new();
    for m in REPEATS {
        let s = first_crash.iter().filter(|&&c| c <= m).count() as f64 / n as f64;
        vals.push(s);
        shares.insert(m.to_string(), json!(s));
        closed.insert(m.to_string(), json!(closed_form(m)));
    }
    let increasing = vals.windows(2).all(|w| w[1] > w[0]);
    // empty-argument class: one call each; silent accept with 0.2, otherwise valid error
    let (mut silent, mut valid, crash) = (0usize, 0usize, 0usize);
    for _ in 0..n {
        if rng.gen_bool(P_SILENT_EMPTY) {
            silent += 1;
        } else {
            valid += 1;
        }
    }
    let nf = n as f64;
    json!({
        "classes": {
            "repeated": {
                "crash_share_by_m": shares,
                "closed_form": closed,
                "strictly_increasing": increasing,
            },
            "empty": {
                "silent_accept_share": silent as f64 / nf,
                "valid_error_share": valid as f64 / nf,
                "crash_share": crash as f64 / nf,
                "share_sum": (silent + valid + crash) as f64 / nf,
                "closed_form_silent_accept": P_SILENT_EMPTY,
            },
        },
        "servers": n,
        "note": "SIMULATED: servers and callers are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 100), run(7, 100));
    }
}
