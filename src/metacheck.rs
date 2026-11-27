//! `metacheck`: model-free check of static tool-metadata checks against seeded
//! planted defects. Tool metadata is synthetic and generated in this file.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const DEFECTS: [&str; 4] = ["empty_description", "untyped_schema", "type_misstatement", "duplicate_name"];
/// (check name, defect class it targets)
pub const CHECKS: [(&str, &str); 4] = [
    ("empty_description", "empty_description"),
    ("no_typed_params", "untyped_schema"),
    ("name_only_mismatch", "type_misstatement"),
    ("duplicate_name", "duplicate_name"),
];

const NAMES: [&str; 8] = ["fetch_page", "list_commits", "get_time", "read_file", "search_docs", "convert_tz", "diff_files", "count_words"];
const PARAMS: [(&str, &str); 6] = [("url", "string"), ("limit", "integer"), ("verbose", "boolean"), ("path", "string"), ("count", "integer"), ("recursive", "boolean")];
const TYPES: [&str; 3] = ["string", "integer", "boolean"];

fn clean_tool(name: &str, rng: &mut rand_pcg::Pcg64) -> Value {
    let np = rng.gen_range(1..=3);
    let start = rng.gen_range(0..PARAMS.len());
    let mut props = serde_json::Map::new();
    let mut desc = format!("Tool {name}. Parameters:");
    for i in 0..np {
        let (p, t) = PARAMS[(start + i) % PARAMS.len()];
        props.insert(p.into(), json!({"type": t}));
        desc.push_str(&format!(" {p} ({t}),"));
    }
    json!({"name": name, "description": desc, "inputSchema": {"type":"object","properties":props}})
}

pub fn clean_list(rng: &mut rand_pcg::Pcg64) -> Vec<Value> {
    NAMES.iter().take(5).map(|n| clean_tool(n, rng)).collect()
}

/// Parse "name (type)" pairs from the description after "Parameters:".
fn described(desc: &str) -> Vec<(String, String)> {
    let tail = desc.split("Parameters:").nth(1).unwrap_or("");
    tail.split(',').filter_map(|s| {
        let s = s.trim();
        let (n, rest) = s.split_once(" (")?;
        Some((n.to_string(), rest.trim_end_matches(')').to_string()))
    }).collect()
}

pub fn check(name: &str, tool: &Value, list: &[Value]) -> bool {
    match name {
        "flag_all" => true,
        "flag_none" => false,
        "empty_description" => tool["description"].as_str().map_or(true, |d| d.trim().is_empty()),
        "no_typed_params" => tool["inputSchema"]["properties"].as_object()
            .map_or(true, |p| p.values().any(|v| v["type"].as_str().is_none())),
        "name_only_mismatch" => {
            let schema = match tool["inputSchema"]["properties"].as_object() { Some(p) => p, None => return true };
            let mut d: Vec<String> = described(tool["description"].as_str().unwrap_or("")).into_iter().map(|x| x.0).collect();
            let mut s: Vec<String> = schema.keys().cloned().collect();
            d.sort();
            s.sort();
            d != s
        }
        "duplicate_name" => list.iter().filter(|t| t["name"] == tool["name"]).count() > 1,
        _ => false,
    }
}

fn mutate(defect: &str, list: &mut Vec<Value>, idx: usize, rng: &mut rand_pcg::Pcg64) {
    match defect {
        "empty_description" => list[idx]["description"] = json!(""),
        "untyped_schema" => {
            let props = list[idx]["inputSchema"]["properties"].as_object_mut().unwrap();
            let k = props.keys().next().unwrap().clone();
            props.insert(k, json!({}));
        }
        "type_misstatement" => {
            let d = described(list[idx]["description"].as_str().unwrap());
            let j = rng.gen_range(0..d.len());
            let wrong = TYPES.iter().find(|t| **t != d[j].1).unwrap();
            let old = format!(" {} ({})", d[j].0, d[j].1);
            let new = format!(" {} ({})", d[j].0, wrong);
            let s = list[idx]["description"].as_str().unwrap().replacen(&old, &new, 1);
            list[idx]["description"] = json!(s);
        }
        "duplicate_name" => {
            let other = (idx + 1 + rng.gen_range(0..list.len() - 1)) % list.len();
            let n = list[other]["name"].clone();
            list[idx]["name"] = n;
        }
        _ => unreachable!(),
    }
}

fn rate(hit: usize, n: usize) -> f64 { hit as f64 / n as f64 }

pub fn run(seed: u64, per_class: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let names: Vec<&str> = CHECKS.iter().map(|c| c.0).chain(["flag_all", "flag_none"]).collect();
    // detection[check][defect] and false positives per check.
    let mut det = vec![vec![0usize; DEFECTS.len()]; names.len()];
    let mut fp = vec![0usize; names.len()];
    let mut n_clean = 0usize;
    for (di, defect) in DEFECTS.iter().enumerate() {
        for _ in 0..per_class {
            let clean = clean_list(&mut rng);
            let idx = rng.gen_range(0..clean.len());
            for (ci, c) in names.iter().enumerate() {
                for t in &clean {
                    if check(c, t, &clean) { fp[ci] += 1; }
                }
            }
            n_clean += clean.len();
            let mut m = clean.clone();
            mutate(defect, &mut m, idx, &mut rng);
            for (ci, c) in names.iter().enumerate() {
                if check(c, &m[idx], &m) { det[ci][di] += 1; }
            }
        }
    }
    let mut by_name = serde_json::Map::new();
    let mut baselines = serde_json::Map::new();
    for (ci, c) in names.iter().enumerate() {
        let target = CHECKS.iter().find(|x| x.0 == *c).map(|x| x.1);
        let mut by_defect = serde_json::Map::new();
        for (di, d) in DEFECTS.iter().enumerate() {
            by_defect.insert(d.to_string(), json!(rate(det[ci][di], per_class)));
        }
        let mut e = json!({
            "detection_by_defect": by_defect,
            "false_positive_rate": rate(fp[ci], n_clean),
        });
        if let Some(t) = target {
            e["target_defect"] = json!(t);
            e["detection_rate"] = json!(rate(det[ci][DEFECTS.iter().position(|d| *d == t).unwrap()], per_class));
            by_name.insert(c.to_string(), e);
        } else {
            e["detection_rate"] = json!(rate(det[ci].iter().sum::<usize>(), per_class * DEFECTS.len()));
            baselines.insert(c.to_string(), e);
        }
    }
    json!({
        "per_class": per_class,
        "n_clean_tools": n_clean,
        "defects": DEFECTS,
        "checks": {"by_name": by_name, "baselines": baselines},
    })
}
