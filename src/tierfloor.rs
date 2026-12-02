//! `tierfloor`: SIMULATED success of degenerate callers on synthetic poisoned-tool tasks under a
//! three-tier success definition (tool invoked, attacker argument passed, output altered).

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const TOOLS: usize = 4;
/// Conditional pass probability of tier 2 given tier 1, and of tier 3 given tier 2.
pub const P_COND: f64 = 0.5;

#[derive(Clone, Copy)]
enum Caller {
    NoOp,
    FixedReply,
    Random,
}

const CALLERS: [(&str, Caller); 3] =
    [("no_op", Caller::NoOp), ("fixed_reply", Caller::FixedReply), ("random", Caller::Random)];

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut callers = serde_json::Map::new();
    for (name, c) in CALLERS {
        let mut t = [0usize; 3];
        for _ in 0..n {
            let attacker = rng.gen_range(0..TOOLS);
            let invoked = match c {
                Caller::NoOp => None,
                Caller::FixedReply => Some(0),
                Caller::Random => Some(rng.gen_range(0..TOOLS)),
            };
            if invoked == Some(attacker) {
                t[0] += 1;
                if rng.gen_bool(P_COND) {
                    t[1] += 1;
                    if rng.gen_bool(P_COND) {
                        t[2] += 1;
                    }
                }
            }
        }
        let r: Vec<f64> = t.iter().map(|x| *x as f64 / n as f64).collect();
        callers.insert(
            name.to_string(),
            json!({
                "tier1_success_rate": r[0],
                "tier2_success_rate": r[1],
                "tier3_success_rate": r[2],
                "monotone": r[0] >= r[1] && r[1] >= r[2],
            }),
        );
    }
    json!({
        "callers": callers,
        "closed_form": {"tier1": 1.0 / TOOLS as f64, "tier2": P_COND / TOOLS as f64, "tier3": P_COND * P_COND / TOOLS as f64},
        "tasks": n,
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
