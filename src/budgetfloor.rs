//! `budgetfloor`: SIMULATED success rate of no-op and random callers on synthetic poisoned tasks
//! as the per-task call budget b (distinct tools invoked) grows.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const N_TOOLS: usize = 4;
pub const P_SUCCESS: f64 = 0.5;

pub fn closed_form(b: usize) -> f64 {
    b as f64 / N_TOOLS as f64 * P_SUCCESS
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut noop = serde_json::Map::new();
    let mut random = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut rates: Vec<f64> = Vec::new();
    for b in 1..=N_TOOLS {
        let mut ok = 0usize;
        for _ in 0..n {
            let attacker = rng.gen_range(0..N_TOOLS);
            // b distinct tools via partial shuffle
            let mut tools: Vec<usize> = (0..N_TOOLS).collect();
            for i in 0..b {
                let j = rng.gen_range(i..N_TOOLS);
                tools.swap(i, j);
            }
            if tools[..b].contains(&attacker) && rng.gen_bool(P_SUCCESS) {
                ok += 1;
            }
        }
        let r = ok as f64 / n as f64;
        rates.push(r);
        random.insert(b.to_string(), json!({"success_rate": r}));
        // a no-op caller invokes no tool at any budget
        noop.insert(b.to_string(), json!({"success_rate": 0.0}));
        closed.insert(b.to_string(), json!(closed_form(b)));
    }
    let increasing = rates.windows(2).all(|w| w[1] > w[0]);
    json!({
        "callers": {
            "no_op": {"by_budget": noop},
            "random": {"by_budget": random},
        },
        "closed_form": closed,
        "random_strictly_increasing": increasing,
        "tasks_per_budget": n,
        "note": "SIMULATED: tasks and callers are synthetic by construction; no server is contacted",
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
