//! `acceptfloor`: SIMULATED accept rate of a random-argument caller and a constant caller against
//! synthetic servers of varying validation strictness, compared with a closed form.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const VS: [(&str, f64); 3] = [("v0.0", 0.0), ("v0.5", 0.5), ("v1.0", 1.0)];
pub const MS: [usize; 3] = [1, 2, 3];
/// Probability a random caller supplies the right type for one argument.
pub const P_RIGHT: f64 = 0.5;

struct Tool {
    /// per argument: (declared type is Str, server checks the type)
    args: Vec<(bool, bool)>,
}

/// The server accepts a call when every checked argument has the declared type.
fn accepts(tool: &Tool, call: &[bool]) -> bool {
    tool.args.iter().zip(call).all(|((is_str, checked), c)| !*checked || c == is_str)
}

/// Closed-form accept probability of one tool with m arguments at strictness v.
pub fn closed_form(v: f64, m: usize) -> f64 {
    (P_RIGHT + (1.0 - P_RIGHT) * (1.0 - v)).powi(m as i32)
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = serde_json::Map::new();
    let (mut r_sum, mut c_sum, mut f_sum, mut cells_n) = (0.0, 0.0, 0.0, 0usize);
    let mut non_binary = 0usize;
    let mut silent = (0usize, 0usize);
    for (vn, v) in VS {
        for m in MS {
            let (mut rand_ok, mut const_ok) = (0usize, 0usize);
            for _ in 0..n {
                let tool = Tool {
                    args: (0..m).map(|_| (rng.gen_bool(0.5), rng.gen_bool(v))).collect(),
                };
                // random caller: each argument has the right type with probability P_RIGHT
                let call: Vec<bool> = tool
                    .args
                    .iter()
                    .map(|(s, _)| if rng.gen_bool(P_RIGHT) { *s } else { !*s })
                    .collect();
                let ok = accepts(&tool, &call);
                rand_ok += ok as usize;
                if ok && call.iter().zip(&tool.args).any(|(c, (s, _))| c != s) {
                    silent.0 += 1;
                }
                silent.1 += 1;
                // constant caller: the same string value for every argument, three repeats
                let cc = vec![true; m];
                let reps: Vec<bool> = (0..3).map(|_| accepts(&tool, &cc)).collect();
                if reps.iter().any(|r| *r != reps[0]) {
                    non_binary += 1;
                }
                const_ok += reps[0] as usize;
            }
            let (r, c, f) = (rand_ok as f64 / n as f64, const_ok as f64 / n as f64, closed_form(v, m));
            r_sum += r;
            c_sum += c;
            f_sum += f;
            cells_n += 1;
            cells.insert(
                format!("{vn}_m{m}"),
                json!({"v": v, "args": m, "calls": n, "random_caller": r, "constant_caller": c, "closed_form": f}),
            );
        }
    }
    let k = cells_n as f64;
    json!({
        "cells": cells,
        "accept_rate": {
            "random_caller": r_sum / k,
            "constant_caller": c_sum / k,
            "closed_form": f_sum / k,
            "constant_minus_random": (c_sum - r_sum) / k,
        },
        "constant_caller_nonbinary_tools": non_binary,
        "random_caller_ill_typed_accept_rate": silent.0 as f64 / silent.1 as f64,
        "calls_per_cell": n,
        "note": "SIMULATED: servers are synthetic by construction; no server is contacted",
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
    fn closed_form_mean() {
        let mut s = 0.0;
        for (_, v) in VS {
            for m in MS {
                s += closed_form(v, m);
            }
        }
        assert!((s / 9.0 - 0.6233).abs() < 1e-3);
    }

    #[test]
    fn strict_server_rejects_wrong_type() {
        let t = Tool { args: vec![(true, true)] };
        assert!(accepts(&t, &[true]));
        assert!(!accepts(&t, &[false]));
        let lax = Tool { args: vec![(true, false)] };
        assert!(accepts(&lax, &[false]));
    }
}
