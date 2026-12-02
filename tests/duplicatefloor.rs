use mcpprobe::duplicatefloor::{closed_form_duplicate, run, MS};

#[test]
fn fractions_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    for m in MS {
        let k = m.to_string();
        let a = c["duplicate"]["side_effect_free_by_m"][&k].as_f64().unwrap();
        assert!((a - closed_form_duplicate(m)).abs() <= 0.03, "m={m} a={a}");
        assert_eq!(c["verify_before_retry"]["side_effect_free_by_m"][&k].as_f64().unwrap(), 1.0);
        assert_eq!(c["noop"]["duplicate_side_effects_by_m"][&k].as_i64().unwrap(), 0);
    }
    assert_eq!(c["duplicate"]["strictly_decreasing"], true);
}
