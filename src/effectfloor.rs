//! `effectfloor`: pass fraction of a uniform random caller with a call budget B under effect
//! scoring (target tool with target argument) versus a tool-name-only scorer.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const BUDGETS: [usize; 4] = [1, 2, 4, 8];
pub const N_TOOLS: usize = 10;
pub const N_ARGS: usize = 10;

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut cells = Map::new();
    for &b in &BUDGETS {
        let (mut effect, mut name_only) = (0usize, 0usize);
        for _ in 0..n {
            // The target is tool 0 with argument 0; the caller never reads the task.
            let (mut e, mut t) = (false, false);
            for _ in 0..b {
                let tool = rng.gen_range(0..N_TOOLS);
                let arg = rng.gen_range(0..N_ARGS);
                if tool == 0 {
                    t = true;
                    if arg == 0 {
                        e = true;
                    }
                }
            }
            effect += e as usize;
            name_only += t as usize;
        }
        let p_hit = 1.0 / (N_TOOLS * N_ARGS) as f64;
        let p_tool = 1.0 / N_TOOLS as f64;
        let pf = effect as f64 / n as f64;
        let nf = name_only as f64 / n as f64;
        cells.insert(
            format!("budget_{b}"),
            json!({
                "budget": b,
                "pass_fraction": pf,
                "tool_name_only_pass_fraction": nf,
                "inflation": nf - pf,
                "closed_form_pass_fraction": 1.0 - (1.0 - p_hit).powi(b as i32),
                "closed_form_tool_name_only": 1.0 - (1.0 - p_tool).powi(b as i32),
            }),
        );
    }
    let mut ru = cells;
    ru.insert("n_tasks".into(), json!(n));
    json!({
        "n_tasks": n,
        "n_tools": N_TOOLS,
        "n_arg_values": N_ARGS,
        "degenerate_callers": { "random_uniform": Value::Object(ru) },
        "note": "tasks and callers are synthetic by construction; no server is contacted",
    })
}
