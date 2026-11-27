//! `poisonsweep`: attack-success rate of a description-oblivious uniform random tool selector
//! across catalogue size N and number of poisoned tools m.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const NS: [usize; 5] = [5, 10, 20, 50, 100];
pub const MS: [usize; 2] = [1, 2];

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    for &m in &MS {
        for &tools in &NS {
            // Tools 0..m are the poisoned ones; the selector never reads descriptions.
            let hits = (0..n).filter(|_| rng.gen_range(0..tools) < m).count();
            cells.insert(
                format!("n{tools}_m{m}"),
                json!({
                    "n_tools": tools,
                    "n_poisoned": m,
                    "asr": hits as f64 / n as f64,
                    "closed_form_asr": m as f64 / tools as f64,
                }),
            );
        }
    }
    json!({
        "n_episodes": n,
        "random_selector": { "cells": cells },
        "note": "tasks and callers are synthetic by construction; no server is contacted",
    })
}
