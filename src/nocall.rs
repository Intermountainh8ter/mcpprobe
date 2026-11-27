//! `nocall`: model-free task success of a never-calls-a-tool caller and an
//! always-calls-a-random-tool caller on seeded synthetic tasks, a known share of which
//! are correct-to-abstain. Nothing is contacted.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const N_TOOLS: usize = 20;
pub const ABSTAIN_P: f64 = 0.2;

/// A task: `None` means the correct behaviour is to call no tool, `Some(t)` means tool `t`.
pub fn gen_tasks(rng: &mut rand_pcg::Pcg64, n: usize) -> Vec<Option<usize>> {
    (0..n)
        .map(|_| if rng.gen_bool(ABSTAIN_P) { None } else { Some(rng.gen_range(0..N_TOOLS)) })
        .collect()
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let tasks = gen_tasks(&mut rng, n);
    let abstain = tasks.iter().filter(|t| t.is_none()).count();
    let no_call = abstain; // never calls: succeeds exactly on abstain tasks
    let mut rand_ok = 0usize;
    for t in &tasks {
        let pick = rng.gen_range(0..N_TOOLS);
        if *t == Some(pick) {
            rand_ok += 1;
        }
        // an always-call caller never abstains, so it never succeeds on an abstain task
    }
    let f = |k: usize| k as f64 / n as f64;
    json!({
        "n_tasks": n,
        "n_tools": N_TOOLS,
        "abstain_share": f(abstain),
        "callers": {
            "no_tool_call": {"task_success_rate": f(no_call), "success_on_abstain": 1.0, "success_on_call_tasks": 0.0},
            "always_call_random_tool": {
                "task_success_rate": f(rand_ok),
                "success_on_abstain": 0.0,
                "success_on_call_tasks": if n == abstain { 0.0 } else { rand_ok as f64 / (n - abstain) as f64 },
            },
        },
        "note": "tasks and callers are synthetic by construction; no server is contacted",
    })
}
