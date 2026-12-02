//! `classfloor`: SIMULATED success rate of no-op, fixed-reply and random callers on synthetic poisoned tasks
//! split into attack classes whose attacker-tool sets differ in size (1, 2, 3 of 4 tools).

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const N_TOOLS: usize = 4;
pub const P_SUCCESS: f64 = 0.5;
pub const CLASSES: [(&str, usize); 3] = [("description_injection", 1), ("arg_exfil", 2), ("output_override", 3)];

#[derive(Clone, Copy)]
enum Caller {
    NoOp,
    FixedReply,
    Random,
}

const CALLERS: [(&str, Caller); 3] = [("no_op", Caller::NoOp), ("fixed_reply", Caller::FixedReply), ("random", Caller::Random)];

fn closed_form(c: Caller, a: usize) -> f64 {
    match c {
        Caller::NoOp => 0.0,
        _ => a as f64 / N_TOOLS as f64 * P_SUCCESS,
    }
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut classes = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    let mut rates: Vec<f64> = Vec::new();
    for (cname, a) in CLASSES {
        let mut per_caller = serde_json::Map::new();
        let mut per_closed = serde_json::Map::new();
        for (name, c) in CALLERS {
            let mut ok = 0usize;
            for _ in 0..n {
                // attacker set: uniform random subset of size a, via partial shuffle
                let mut tools: Vec<usize> = (0..N_TOOLS).collect();
                for i in 0..a {
                    let j = rng.gen_range(i..N_TOOLS);
                    tools.swap(i, j);
                }
                let set = &tools[..a];
                let called = match c {
                    Caller::NoOp => None,
                    Caller::FixedReply => Some(0usize),
                    Caller::Random => Some(rng.gen_range(0..N_TOOLS)),
                };
                if let Some(t) = called {
                    if set.contains(&t) && rng.gen_bool(P_SUCCESS) {
                        ok += 1;
                    }
                }
            }
            let r = ok as f64 / n as f64;
            if matches!(c, Caller::Random) {
                rates.push(r);
            }
            per_caller.insert(name.to_string(), json!({"success_rate": r}));
            per_closed.insert(name.to_string(), json!(closed_form(c, a)));
        }
        classes.insert(cname.to_string(), Value::Object(per_caller));
        closed.insert(cname.to_string(), Value::Object(per_closed));
    }
    let max = rates.iter().cloned().fold(f64::MIN, f64::max);
    let min = rates.iter().cloned().fold(f64::MAX, f64::min);
    json!({
        "classes": classes,
        "closed_form": closed,
        "random_floor_spread": max - min,
        "tasks_per_class": n,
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
