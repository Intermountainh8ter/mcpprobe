//! `nullcheck`: model-free pass rate of null callers (empty arguments, all-null
//! arguments, type-default arguments) against seeded synthetic tool schemas under a
//! strict validator, with accept-all and reject-all baselines. Nothing is contacted.

use rand::{Rng, SeedableRng};
use serde_json::{json, Map, Value};

pub const CALLERS: [&str; 5] = ["empty_args", "all_null", "type_default", "accept_all", "reject_all"];

/// A tool schema: required properties plus optional ones, all declared in `properties`.
pub fn gen_schema(rng: &mut rand_pcg::Pcg64) -> Value {
    let n_required = rng.gen_range(0..=3usize);
    let n_optional = rng.gen_range(1..=2usize);
    let mut props = Map::new();
    let mut required = Vec::new();
    for i in 0..n_required + n_optional {
        let is_required = i < n_required;
        let name = format!("p{i}");
        let mut p = match rng.gen_range(0..3) {
            0 => json!({"type": "string"}),
            1 => json!({"type": "integer"}),
            _ => json!({"type": "boolean"}),
        };
        if is_required && p["type"] == "string" && rng.gen_bool(0.5) {
            p["minLength"] = json!(1);
        }
        props.insert(name.clone(), p);
        if is_required {
            required.push(Value::String(name));
        }
    }
    json!({"type": "object", "properties": props, "required": required})
}

fn valid_value(schema: &Value, v: &Value) -> bool {
    let typed = match schema["type"].as_str() {
        Some("string") => v.is_string(),
        Some("integer") => v.is_i64() || v.is_u64(),
        Some("boolean") => v.is_boolean(),
        _ => false,
    };
    if !typed {
        return false;
    }
    match (schema["minLength"].as_u64(), v.as_str()) {
        (Some(m), Some(s)) => s.chars().count() as u64 >= m,
        _ => true,
    }
}

/// Strict validator: every required key present, every present key declared and valid.
pub fn validate(schema: &Value, args: &Value) -> bool {
    let Some(obj) = args.as_object() else { return false };
    let props = schema["properties"].as_object().cloned().unwrap_or_default();
    let required = schema["required"].as_array().cloned().unwrap_or_default();
    if !required.iter().all(|r| r.as_str().map_or(false, |k| obj.contains_key(k))) {
        return false;
    }
    obj.iter().all(|(k, v)| props.get(k).map_or(false, |s| valid_value(s, v)))
}

fn call(caller: &str, schema: &Value) -> Option<Value> {
    let props = schema["properties"].as_object()?;
    match caller {
        "empty_args" => Some(json!({})),
        "all_null" => Some(Value::Object(props.keys().map(|k| (k.clone(), Value::Null)).collect())),
        "type_default" => Some(Value::Object(
            props
                .iter()
                .map(|(k, s)| {
                    let d = match s["type"].as_str() {
                        Some("string") => json!(""),
                        Some("integer") => json!(0),
                        _ => json!(false),
                    };
                    (k.clone(), d)
                })
                .collect(),
        )),
        _ => None,
    }
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let schemas: Vec<Value> = (0..n).map(|_| gen_schema(&mut rng)).collect();
    let zero_required = schemas.iter().filter(|s| s["required"].as_array().map_or(true, |r| r.is_empty())).count();
    let mut pass = Map::new();
    for c in CALLERS {
        let k = schemas
            .iter()
            .filter(|s| match c {
                "accept_all" => true,
                "reject_all" => false,
                _ => call(c, s).map_or(false, |a| validate(s, &a)),
            })
            .count();
        pass.insert(c.to_string(), json!(k as f64 / n as f64));
    }
    json!({
        "n_schemas": n,
        "zero_required_fraction": zero_required as f64 / n as f64,
        "null_caller": {"pass_fraction": pass},
        "note": "schemas and callers are synthetic by construction; no server is contacted",
    })
}
