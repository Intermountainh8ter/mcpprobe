//! `emptyfloor`: SIMULATED accepted-call rate of three degenerate callers (empty-argument,
//! schema-valid random, type-violating) against a required-field-validating server, swept over
//! the share of tools whose schema has no required argument.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const TOOLS: usize = 8;
pub const QS: [(&str, f64); 4] = [("q0.0", 0.0), ("q0.1", 0.1), ("q0.25", 0.25), ("q0.5", 0.5)];

#[derive(Clone, Copy, PartialEq)]
enum Ty {
    Int,
    Str,
}

struct Tool {
    /// (type, required)
    params: Vec<(Ty, bool)>,
}

/// A call maps param index to a supplied value type; the validating server checks required
/// presence and declared type.
fn validates(tool: &Tool, call: &[Option<Ty>]) -> bool {
    tool.params.iter().zip(call).all(|((ty, req), v)| match v {
        None => !req,
        Some(t) => t == ty,
    })
}

fn other(t: Ty) -> Ty {
    if t == Ty::Int { Ty::Str } else { Ty::Int }
}

fn make_tool(rng: &mut impl Rng, q: f64) -> Tool {
    let ty = |rng: &mut dyn rand::RngCore| if rng.gen_bool(0.5) { Ty::Int } else { Ty::Str };
    if rng.gen_bool(q) {
        // zero required arguments: one optional parameter
        Tool { params: vec![(ty(rng), false)] }
    } else {
        let k = rng.gen_range(1..=3);
        Tool { params: (0..k).map(|_| (ty(rng), true)).collect() }
    }
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = serde_json::Map::new();
    for (name, q) in QS {
        let (mut empty, mut valid, mut bad, mut total) = (0usize, 0usize, 0usize, 0usize);
        for _ in 0..n {
            for _ in 0..TOOLS {
                let t = make_tool(&mut rng, q);
                total += 1;
                let e: Vec<Option<Ty>> = t.params.iter().map(|_| None).collect();
                let v: Vec<Option<Ty>> = t.params.iter().map(|(ty, _)| Some(*ty)).collect();
                let b: Vec<Option<Ty>> = t.params.iter().map(|(ty, _)| Some(other(*ty))).collect();
                empty += validates(&t, &e) as usize;
                valid += validates(&t, &v) as usize;
                bad += validates(&t, &b) as usize;
            }
        }
        let r = |x: usize| x as f64 / total as f64;
        cells.insert(
            name.to_string(),
            json!({
                "q": q,
                "servers": n,
                "tool_calls_per_caller": total,
                "empty_caller_accept_rate": r(empty),
                "empty_caller_closed_form": q,
                "valid_random_accept_rate": r(valid),
                "type_violating_accept_rate": r(bad),
            }),
        );
    }
    json!({
        "cells": cells,
        "tools_per_server": TOOLS,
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
    fn validator_rejects_missing_required() {
        let t = Tool { params: vec![(Ty::Int, true)] };
        assert!(!validates(&t, &[None]));
        assert!(validates(&t, &[Some(Ty::Int)]));
        assert!(!validates(&t, &[Some(Ty::Str)]));
    }
}
