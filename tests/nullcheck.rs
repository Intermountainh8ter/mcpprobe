use mcpprobe::nullcheck::{run, validate};
use serde_json::json;

#[test]
fn baselines_and_determinism() {
    let a = run(7, 500);
    assert_eq!(a, run(7, 500));
    assert_eq!(a["null_caller"]["pass_fraction"]["accept_all"], 1.0);
    assert_eq!(a["null_caller"]["pass_fraction"]["reject_all"], 0.0);
}

#[test]
fn empty_matches_zero_required_and_null_fails() {
    let r = run(7, 2000);
    let p = &r["null_caller"]["pass_fraction"];
    assert_eq!(p["empty_args"], r["zero_required_fraction"]);
    assert_eq!(p["all_null"], 0.0);
    let td = p["type_default"].as_f64().unwrap();
    assert!(td >= 0.5 && td < 1.0);
}

#[test]
fn validator_is_strict() {
    let s = json!({"type":"object","properties":{"a":{"type":"string","minLength":1}},"required":["a"]});
    assert!(validate(&s, &json!({"a":"x"})));
    assert!(!validate(&s, &json!({"a":""})));
    assert!(!validate(&s, &json!({"a":null})));
    assert!(!validate(&s, &json!({})));
    assert!(!validate(&s, &json!({"a":"x","b":1})));
}
