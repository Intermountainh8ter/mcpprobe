//! `reorderfloor`: SIMULATED all-correct attribution of scripted positional-matching, id-matching
//! and no-op callers against synthetic servers that swap adjacent concurrent responses.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const P_SWAP: f64 = 0.1;
pub const MS: [usize; 3] = [2, 4, 6];

/// (1 - P_SWAP)^floor(m/2): no disjoint adjacent pair is swapped.
pub fn closed_form(m: usize) -> f64 {
    (1.0 - P_SWAP).powi((m / 2) as i32)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut positional = serde_json::Map::new();
    let mut idm = serde_json::Map::new();
    let mut noop = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut vals = Vec::new();
    for m in MS {
        let (mut pos_ok, mut id_ok) = (0usize, 0usize);
        for _ in 0..n {
            // server response order: identity, then each disjoint adjacent pair swapped w.p. P_SWAP
            let mut order: Vec<usize> = (0..m).collect();
            let mut i = 0;
            while i + 1 < m {
                if rng.gen_bool(P_SWAP) {
                    order.swap(i, i + 1);
                }
                i += 2;
            }
            // positional caller: response j is taken to answer request j
            if order.iter().enumerate().all(|(j, &r)| j == r) {
                pos_ok += 1;
            }
            // id-matching caller: each response is matched through its echoed request id
            if order.iter().all(|&r| order[order.iter().position(|&x| x == r).unwrap()] == r) {
                id_ok += 1;
            }
        }
        let p = pos_ok as f64 / n as f64;
        vals.push(p);
        positional.insert(m.to_string(), json!(p));
        idm.insert(m.to_string(), json!(id_ok as f64 / n as f64));
        // the no-op caller sends no requests, so no attribution event is ever correct
        noop.insert(m.to_string(), json!(0.0));
        closed.insert(m.to_string(), json!(closed_form(m)));
    }
    let strictly_decreasing = vals.windows(2).all(|w| w[1] < w[0]);
    json!({
        "callers": {
            "positional": {
                "all_correct_by_m": positional,
                "closed_form": closed,
                "strictly_decreasing": strictly_decreasing,
            },
            "id_matching": { "all_correct_by_m": idm },
            "noop": { "all_correct_by_m": noop },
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
        assert!((closed_form(2) - 0.9).abs() < 1e-12);
        assert!((closed_form(4) - 0.81).abs() < 1e-12);
        assert!((closed_form(6) - 0.729).abs() < 1e-12);
    }
}
