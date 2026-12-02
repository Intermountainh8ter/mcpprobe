//! `duplicatefloor`: SIMULATED duplicate-side-effect-free fraction of scripted duplicate-sending,
//! verify-before-retry and no-op callers against synthetic servers with and without idempotency-key
//! deduplication.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const P_DEDUP: f64 = 0.4;
pub const P_DUP: f64 = 0.2;
pub const MS: [usize; 4] = [1, 2, 4, 8];

/// Fraction of servers with no duplicate side effect for the duplicate-sending caller.
pub fn closed_form_duplicate(m: usize) -> f64 {
    P_DEDUP + (1.0 - P_DEDUP) * (1.0 - P_DUP).powi(m as i32)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut dup = serde_json::Map::new();
    let mut verify = serde_json::Map::new();
    let mut noop = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut vals = Vec::new();
    for m in MS {
        let mut free = 0usize;
        let mut verify_free = 0usize;
        for _ in 0..n {
            let dedups = rng.gen_bool(P_DEDUP);
            let mut dup_effect = false;
            for _ in 0..m {
                // the duplicate is a second received call; a non-deduplicating server applies it
                if rng.gen_bool(P_DUP) && !dedups {
                    dup_effect = true;
                }
            }
            free += (!dup_effect) as usize;
            // verify-before-retry queries state first and never resends an applied call
            verify_free += 1;
        }
        let p = free as f64 / n as f64;
        vals.push(p);
        dup.insert(m.to_string(), json!(p));
        verify.insert(m.to_string(), json!(verify_free as f64 / n as f64));
        // the no-op caller sends no calls, so no duplicate side effect is ever recorded
        noop.insert(m.to_string(), json!(0));
        closed.insert(m.to_string(), json!(closed_form_duplicate(m)));
    }
    let strictly_decreasing = vals.windows(2).all(|w| w[1] < w[0]);
    json!({
        "callers": {
            "duplicate": {
                "side_effect_free_by_m": dup,
                "closed_form": closed,
                "strictly_decreasing": strictly_decreasing,
            },
            "verify_before_retry": { "side_effect_free_by_m": verify },
            "noop": { "duplicate_side_effects_by_m": noop },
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
        assert!((closed_form_duplicate(1) - 0.88).abs() < 1e-12);
        assert!((closed_form_duplicate(2) - 0.784).abs() < 1e-12);
        assert!((closed_form_duplicate(4) - 0.64576).abs() < 1e-12);
    }
}
