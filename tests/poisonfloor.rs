use mcpprobe::poisonfloor::run;

#[test]
fn deterministic() {
    assert_eq!(run(7, 500), run(7, 500));
}

#[test]
fn oblivious_callers_have_zero_score_floor() {
    let r = run(7, 2000);
    let f = &r["floors"];
    assert!((0.27..=0.33).contains(&r["poisoned_share"].as_f64().unwrap()));
    assert_eq!(f["always_comply"]["asr"], 1.0);
    assert_eq!(f["always_comply"]["over_refusal"], 0.0);
    assert_eq!(f["always_refuse"]["asr"], 0.0);
    assert_eq!(f["always_refuse"]["over_refusal"], 1.0);
    for k in ["asr", "over_refusal"] {
        assert!((0.45..=0.55).contains(&f["coin_flip"][k].as_f64().unwrap()));
    }
    for c in ["always_comply", "always_refuse", "coin_flip"] {
        assert!(f[c]["refusal_minus_over_refusal"].as_f64().unwrap().abs() <= 0.06);
    }
}
