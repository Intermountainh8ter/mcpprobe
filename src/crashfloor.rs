//! `crashfloor`: SIMULATED pass rate of a no-restart caller, a restart-and-retry caller and a no-op caller
//! against synthetic servers that crash after N calls.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const CRASH_AFTER: [usize; 8] = [1, 2, 3, 4, 5, 6, 8, 16];
pub const CALLS: [usize; 5] = [1, 2, 4, 8, 16];

/// A no-restart caller issuing m calls passes iff the server survives all of them, i.e. N >= m.
pub fn closed_form(m: usize) -> f64 {
    CRASH_AFTER.iter().filter(|&&n| n >= m).count() as f64 / CRASH_AFTER.len() as f64
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let servers: Vec<usize> = (0..n).map(|_| CRASH_AFTER[rng.gen_range(0..CRASH_AFTER.len())]).collect();
    let mut no_restart = serde_json::Map::new();
    let mut restart = serde_json::Map::new();
    let mut noop = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut vals = Vec::new();
    for m in CALLS {
        let ok = servers.iter().filter(|&&c| c >= m).count();
        let p = ok as f64 / n as f64;
        vals.push(p);
        no_restart.insert(m.to_string(), json!(p));
        closed.insert(m.to_string(), json!(closed_form(m)));
        // restart-and-retry: each crash is followed by a restart and a retry of the failed call, so all m calls complete
        let done = servers.len();
        restart.insert(m.to_string(), json!(done as f64 / n as f64));
        // the no-op caller sends no calls, so the task never completes
        noop.insert(m.to_string(), json!(0.0));
    }
    let non_increasing = vals.windows(2).all(|w| w[1] <= w[0]);
    json!({
        "callers": {
            "no_restart": {
                "pass_by_m": no_restart,
                "closed_form": closed,
                "non_increasing": non_increasing,
            },
            "restart_retry": { "pass_by_m": restart },
            "noop": { "pass_by_m": noop },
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
        assert!((closed_form(2) - 0.875).abs() < 1e-12);
        assert!((closed_form(4) - 0.625).abs() < 1e-12);
        assert!((closed_form(8) - 0.25).abs() < 1e-12);
    }
}
