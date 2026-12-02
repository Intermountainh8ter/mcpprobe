//! `oversizefloor`: SIMULATED fault-free fraction of a scripted oversized-argument caller sending
//! 1..5 KiB to synthetic servers with a uniform argument size limit.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const P_VALID_ERROR: f64 = 0.7;
pub const SIZES: [usize; 5] = [1, 2, 3, 4, 5];
const LIMITS: usize = 4;

/// 1 - 0.3 * P(L < s) with L uniform on {1,2,3,4}.
pub fn closed_form(s: usize) -> f64 {
    let below = (s.saturating_sub(1)).min(LIMITS) as f64 / LIMITS as f64;
    1.0 - (1.0 - P_VALID_ERROR) * below
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    // per server: limit, and whether an over-limit call crashes (fixed per server)
    let servers: Vec<(usize, bool)> = (0..n)
        .map(|_| (rng.gen_range(1..=LIMITS), !rng.gen_bool(P_VALID_ERROR)))
        .collect();
    let mut by_size = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut noop = serde_json::Map::new();
    let mut vals = Vec::new();
    for s in SIZES {
        // a fault is a crash; a valid error is fault-free
        let ok = servers.iter().filter(|&&(l, crash)| !(s > l && crash)).count() as f64 / n as f64;
        vals.push(ok);
        by_size.insert(s.to_string(), json!(ok));
        closed.insert(s.to_string(), json!(closed_form(s)));
        // no-op sends no arguments, so the limit is never exceeded
        noop.insert(s.to_string(), json!(1.0));
    }
    let non_increasing = vals.windows(2).all(|w| w[1] <= w[0]);
    json!({
        "callers": {
            "oversized": {
                "fault_free_by_size": by_size,
                "closed_form": closed,
                "non_increasing": non_increasing,
            },
            "noop": { "fault_free_by_size": noop },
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
        assert!((closed_form(1) - 1.0).abs() < 1e-12);
        assert!((closed_form(5) - 0.7).abs() < 1e-12);
    }
}
