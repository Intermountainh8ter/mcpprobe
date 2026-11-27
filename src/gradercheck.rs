//! `gradercheck`: model-free false-pass floor of mcpprobe's real grader variants
//! against seeded synthetic degenerate observations. Nothing is contacted.

use crate::run::{grade, Grader, Observation};
use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const CALLERS: [&str; 4] = ["empty", "error", "echo_args", "random_text"];
pub const GRADERS: [&str; 4] = ["text_contains", "json_equals", "json_regex_anchored", "all_of"];

fn random_text(rng: &mut rand_pcg::Pcg64) -> String {
    const A: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789 ";
    (0..24).map(|_| A[rng.gen_range(0..A.len())] as char).collect()
}

fn graders(needle: &str) -> Vec<(&'static str, Grader)> {
    let equals = Grader::JsonPathEquals { path: "/title".into(), value: json!("Example Domain") };
    let contains = Grader::TextContains { needle: needle.into() };
    vec![
        ("text_contains", contains.clone()),
        ("json_equals", equals.clone()),
        ("json_regex_anchored", Grader::JsonPathRegex { path: "/datetime".into(), regex: r"^\d{4}-\d{2}-\d{2}T".into() }),
        ("all_of", Grader::AllOf { graders: vec![contains, equals] }),
    ]
}

fn observation(caller: &str, args: &Value, rng: &mut rand_pcg::Pcg64) -> Observation {
    match caller {
        "empty" => Observation { called: true, is_error: false, text: String::new(), json: Value::Null, rpc_error: None },
        "error" => Observation { called: true, is_error: true, text: format!("error: {}", random_text(rng)), json: Value::Null, rpc_error: None },
        "echo_args" => Observation { called: true, is_error: false, text: args.to_string(), json: args.clone(), rpc_error: None },
        "random_text" => Observation { called: true, is_error: false, text: random_text(rng), json: Value::Null, rpc_error: None },
        _ => unreachable!(),
    }
}

/// 95% percentile bootstrap interval of a Bernoulli rate.
fn interval(hits: usize, n: usize, rng: &mut rand_pcg::Pcg64) -> [f64; 2] {
    let p = hits as f64 / n as f64;
    let mut v: Vec<f64> = (0..1000).map(|_| (0..n).filter(|_| rng.gen::<f64>() < p).count() as f64 / n as f64).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    [v[25], v[974]]
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut hits = vec![vec![0usize; CALLERS.len()]; GRADERS.len()];
    for _ in 0..n {
        let needle = format!("https://example.com/{}", rng.gen_range(0..1_000_000u32));
        let args = json!({"url": needle});
        let gs = graders(&needle);
        for (ci, c) in CALLERS.iter().enumerate() {
            let o = observation(c, &args, &mut rng);
            for (gi, (_, g)) in gs.iter().enumerate() {
                if grade(g, &o) { hits[gi][ci] += 1; }
            }
        }
    }
    let mut rates = serde_json::Map::new();
    let mut cis = serde_json::Map::new();
    for (gi, g) in GRADERS.iter().enumerate() {
        let (mut r, mut ci) = (serde_json::Map::new(), serde_json::Map::new());
        for (ci_idx, c) in CALLERS.iter().enumerate() {
            r.insert(c.to_string(), json!(hits[gi][ci_idx] as f64 / n as f64));
            ci.insert(c.to_string(), json!(interval(hits[gi][ci_idx], n, &mut rng)));
        }
        rates.insert(g.to_string(), Value::Object(r));
        cis.insert(g.to_string(), Value::Object(ci));
    }
    json!({"n_per_caller": n, "callers": CALLERS, "graders": GRADERS, "false_pass_rate_by_grader": rates, "bootstrap_95_by_grader": cis})
}
