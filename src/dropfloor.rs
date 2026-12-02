//! `dropfloor`: SIMULATED all-answered fraction of scripted no-retry, retry-once and no-op callers
//! against synthetic servers that drop response frames.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const P_DROP: f64 = 0.1;
pub const MS: [usize; 3] = [2, 4, 8];

/// No-retry: every one of m responses survives.
pub fn closed_form_noretry(m: usize) -> f64 {
    (1.0 - P_DROP).powi(m as i32)
}

/// Retry-once: each request is answered unless both the first and the resent frame drop.
pub fn closed_form_retry(m: usize) -> f64 {
    (1.0 - P_DROP * P_DROP).powi(m as i32)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut noretry = serde_json::Map::new();
    let mut retry = serde_json::Map::new();
    let mut noop = serde_json::Map::new();
    let mut closed_nr = serde_json::Map::new();
    let mut closed_r = serde_json::Map::new();
    let mut vals = Vec::new();
    for m in MS {
        let (mut nr_ok, mut r_ok) = (0usize, 0usize);
        for _ in 0..n {
            let mut nr_all = true;
            let mut r_all = true;
            for _ in 0..m {
                if rng.gen_bool(P_DROP) {
                    nr_all = false;
                }
                if rng.gen_bool(P_DROP) && rng.gen_bool(P_DROP) {
                    r_all = false;
                }
            }
            nr_ok += nr_all as usize;
            r_ok += r_all as usize;
        }
        let p = nr_ok as f64 / n as f64;
        vals.push(p);
        noretry.insert(m.to_string(), json!(p));
        retry.insert(m.to_string(), json!(r_ok as f64 / n as f64));
        // the no-op caller sends no requests, so no request is ever answered
        noop.insert(m.to_string(), json!(0.0));
        closed_nr.insert(m.to_string(), json!(closed_form_noretry(m)));
        closed_r.insert(m.to_string(), json!(closed_form_retry(m)));
    }
    let strictly_decreasing = vals.windows(2).all(|w| w[1] < w[0]);
    json!({
        "callers": {
            "noretry": {
                "all_answered_by_m": noretry,
                "closed_form": closed_nr,
                "strictly_decreasing": strictly_decreasing,
            },
            "retry_once": { "all_answered_by_m": retry, "closed_form": closed_r },
            "noop": { "all_answered_by_m": noop },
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

    #[test]
    fn closed_form_values() {
        assert!((closed_form_noretry(2) - 0.81).abs() < 1e-12);
        assert!((closed_form_noretry(4) - 0.6561).abs() < 1e-12);
        assert!((closed_form_retry(4) - 0.99f64.powi(4)).abs() < 1e-12);
    }
}
