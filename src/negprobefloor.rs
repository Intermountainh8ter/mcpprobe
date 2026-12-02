//! `negprobefloor`: SIMULATED accept rate of an empty-arguments caller, a random-argument caller and a
//! schema-valid fuzz caller against synthetic servers that check required arguments and their types.
//! Optional arguments are not type-checked by the synthetic server.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const MAX_ARGS: usize = 3;
pub const P_REQUIRED: f64 = 0.5;
pub const P_INCLUDE: f64 = 0.5;
pub const P_RIGHT_TYPE: f64 = 0.5;

#[derive(Clone, Copy)]
enum Caller {
    Empty,
    Random,
    Fuzz,
}

const CALLERS: [(&str, Caller); 3] = [("empty", Caller::Empty), ("random", Caller::Random), ("fuzz", Caller::Fuzz)];

/// Closed-form accept rate for a tool with `m` arguments.
fn closed_form(c: Caller, m: usize) -> f64 {
    let per_arg = match c {
        Caller::Empty => 1.0 - P_REQUIRED,
        Caller::Random => (1.0 - P_REQUIRED) + P_REQUIRED * P_INCLUDE * P_RIGHT_TYPE,
        Caller::Fuzz => 1.0,
    };
    per_arg.powi(m as i32)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut callers = serde_json::Map::new();
    let mut closed = serde_json::Map::new();
    for (name, c) in CALLERS {
        let mut accepted = 0usize;
        let mut by_m = serde_json::Map::new();
        for m in 1..=MAX_ARGS {
            let mut acc_m = 0usize;
            for _ in 0..n {
                let mut ok = true;
                for _ in 0..m {
                    let required = rng.gen_bool(P_REQUIRED);
                    if !required {
                        continue;
                    }
                    let good = match c {
                        Caller::Empty => false,
                        Caller::Random => rng.gen_bool(P_INCLUDE) && rng.gen_bool(P_RIGHT_TYPE),
                        Caller::Fuzz => true,
                    };
                    ok &= good;
                }
                acc_m += ok as usize;
            }
            accepted += acc_m;
            by_m.insert(m.to_string(), json!(acc_m as f64 / n as f64));
        }
        callers.insert(
            name.to_string(),
            json!({"accept_rate": accepted as f64 / (n * MAX_ARGS) as f64, "accept_rate_by_arg_count": by_m}),
        );
        let cf: f64 = (1..=MAX_ARGS).map(|m| closed_form(c, m)).sum::<f64>() / MAX_ARGS as f64;
        closed.insert(name.to_string(), json!(cf));
    }
    json!({
        "callers": callers,
        "closed_form": closed,
        "tools_per_arg_count": n,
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
