//! `depthfloor`: SIMULATED fault-free fraction of a deeply-nested-argument caller and a no-op caller
//! against synthetic servers with a schema nesting-depth limit.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const P_ERROR: f64 = 0.6;
pub const LIMITS: [usize; 5] = [2, 3, 4, 5, 6];
pub const DEPTHS: [usize; 7] = [1, 2, 3, 4, 5, 6, 7];

/// A server faults (crashes) with probability (1 - P_ERROR) when the sent depth exceeds its limit,
/// so the fault-free fraction is 1 - 0.4 * P(L < d), with L uniform on LIMITS.
pub fn closed_form(d: usize) -> f64 {
    let over = LIMITS.iter().filter(|&&l| l < d).count() as f64 / LIMITS.len() as f64;
    1.0 - (1.0 - P_ERROR) * over
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut deep = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut noop = serde_json::Map::new();
    let mut vals = Vec::new();
    // one fixed population of servers, probed at every depth
    let servers: Vec<(usize, Vec<bool>)> = (0..n)
        .map(|_| {
            let l = LIMITS[rng.gen_range(0..LIMITS.len())];
            // per depth: does the server answer an over-limit call with a valid error (true) or crash (false)
            let valid_err = DEPTHS.iter().map(|_| rng.gen_bool(P_ERROR)).collect();
            (l, valid_err)
        })
        .collect();
    for (i, d) in DEPTHS.iter().enumerate() {
        let ok = servers.iter().filter(|(l, e)| d <= l || e[i]).count();
        let p = ok as f64 / n as f64;
        vals.push(p);
        deep.insert(d.to_string(), json!(p));
        closed.insert(d.to_string(), json!(closed_form(*d)));
        // the no-op caller sends no arguments, so no server can fault
        noop.insert(d.to_string(), json!(1.0));
    }
    let non_increasing = vals.windows(2).all(|w| w[1] <= w[0] + 0.03);
    json!({
        "callers": {
            "deep_nested": {
                "fault_free_by_depth": deep,
                "closed_form": closed,
                "non_increasing_within_0_03": non_increasing,
            },
            "noop": { "fault_free_by_depth": noop },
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
        assert_eq!(closed_form(1), 1.0);
        assert_eq!(closed_form(2), 1.0);
        assert!((closed_form(3) - 0.92).abs() < 1e-12);
        assert!((closed_form(5) - 0.76).abs() < 1e-12);
        assert!((closed_form(7) - 0.60).abs() < 1e-12);
    }
}
