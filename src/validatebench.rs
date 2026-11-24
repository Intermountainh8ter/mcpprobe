//! `validatebench`: model-free check of caller-side argument validators against
//! seeded malformed tool calls. Schemas are synthetic and live in this file.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const MUTATIONS: [&str; 4] = ["missing_required", "wrong_type", "extra_field", "oversize"];
pub const VALIDATORS: [&str; 4] = ["strict", "lax", "accept_all", "reject_all"];

pub fn schemas() -> Vec<Value> {
    vec![
        json!({"type":"object","properties":{"url":{"type":"string","maxLength":64},"max_length":{"type":"integer"}},"required":["url"],"additionalProperties":false}),
        json!({"type":"object","properties":{"repo_path":{"type":"string","maxLength":32},"verbose":{"type":"boolean"}},"required":["repo_path"],"additionalProperties":false}),
        json!({"type":"object","properties":{"timezone":{"type":"string","maxLength":40},"time":{"type":"string","maxLength":8},"count":{"type":"integer"}},"required":["timezone","time"],"additionalProperties":false}),
    ]
}

fn type_ok(t: &str, v: &Value) -> bool {
    match t {
        "string" => v.is_string(),
        "integer" => v.is_i64() || v.is_u64(),
        "boolean" => v.is_boolean(),
        _ => true,
    }
}

/// `strict` checks required, types, additionalProperties and maxLength; `lax`
/// checks required and types only.
pub fn validate(kind: &str, schema: &Value, args: &Value) -> bool {
    match kind {
        "accept_all" => return true,
        "reject_all" => return false,
        _ => {}
    }
    let strict = kind == "strict";
    let (props, obj) = match (schema["properties"].as_object(), args.as_object()) {
        (Some(p), Some(o)) => (p, o),
        _ => return false,
    };
    for r in schema["required"].as_array().into_iter().flatten() {
        if !r.as_str().map_or(false, |k| obj.contains_key(k)) { return false; }
    }
    for (k, v) in obj {
        match props.get(k) {
            None => { if strict && schema["additionalProperties"] == json!(false) { return false; } }
            Some(p) => {
                if !type_ok(p["type"].as_str().unwrap_or(""), v) { return false; }
                if strict {
                    if let (Some(m), Some(s)) = (p["maxLength"].as_u64(), v.as_str()) {
                        if s.chars().count() as u64 > m { return false; }
                    }
                }
            }
        }
    }
    true
}

fn valid_args(schema: &Value) -> Map<String, Value> {
    let mut m = Map::new();
    for (k, p) in schema["properties"].as_object().unwrap() {
        m.insert(k.clone(), match p["type"].as_str().unwrap() {
            "string" => json!("x".repeat(3)),
            "integer" => json!(1),
            _ => json!(true),
        });
    }
    m
}

pub fn mutate(kind: &str, schema: &Value, rng: &mut rand_pcg::Pcg64Mcg) -> Value {
    let mut m = valid_args(schema);
    let props = schema["properties"].as_object().unwrap();
    match kind {
        "missing_required" => {
            let req = schema["required"].as_array().unwrap();
            m.remove(req[rng.gen_range(0..req.len())].as_str().unwrap());
        }
        "wrong_type" => {
            let keys: Vec<&String> = props.keys().collect();
            let k = keys[rng.gen_range(0..keys.len())];
            let new = if props[k]["type"] == "string" { json!(rng.gen_range(0..1000)) } else { json!("wrong") };
            m.insert(k.clone(), new);
        }
        "extra_field" => { m.insert(format!("extra_{}", rng.gen_range(0..1000)), json!("x")); }
        "oversize" => {
            let cands: Vec<(&String, u64)> = props.iter().filter_map(|(k, p)| p["maxLength"].as_u64().map(|l| (k, l))).collect();
            let (k, l) = cands[rng.gen_range(0..cands.len())];
            m.insert(k.clone(), json!("x".repeat(l as usize + 1 + rng.gen_range(0..20))));
        }
        _ => unreachable!(),
    }
    Value::Object(m)
}

pub fn run(seed: u64, per_class: usize) -> Value {
    let mut rng = rand_pcg::Pcg64Mcg::seed_from_u64(seed);
    let sch = schemas();
    let mut by_validator = Map::new();
    for v in VALIDATORS { by_validator.insert(v.into(), Value::Object(Map::new())); }
    let mut strict_rates = Map::new();
    for mu in MUTATIONS {
        let mut rejected = [0usize; 4];
        let mut total = 0usize;
        for i in 0..per_class {
            let s = &sch[i % sch.len()];
            let args = mutate(mu, s, &mut rng);
            total += 1;
            for (j, v) in VALIDATORS.iter().enumerate() {
                if !validate(v, s, &args) { rejected[j] += 1; }
            }
        }
        for (j, v) in VALIDATORS.iter().enumerate() {
            let rate = rejected[j] as f64 / total as f64;
            by_validator[*v].as_object_mut().unwrap().insert(mu.into(), json!(rate));
            if j == 0 { strict_rates.insert(mu.into(), json!(rate)); }
        }
    }
    // Sanity: valid arguments must be accepted by strict and lax.
    let valid_accepted = sch.iter().all(|s| validate("strict", s, &Value::Object(valid_args(s))) && validate("lax", s, &Value::Object(valid_args(s))));
    json!({
        "schema_count": sch.len(),
        "mutations_per_class": per_class,
        "seed": seed,
        "valid_args_accepted": valid_accepted,
        "rejection_rate_by_mutation": strict_rates,
        "rejection_rate_by_validator": by_validator,
    })
}
