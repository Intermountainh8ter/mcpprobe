use mcpprobe::repeatfloor::{closed_form, run, REPEATS};

#[test]
fn shares_match_closed_forms() {
    let v = run(7, 4000);
    for m in REPEATS {
        let r = v["classes"]["repeated"]["crash_share_by_m"][m.to_string()].as_f64().unwrap();
        assert!((r - closed_form(m)).abs() <= 0.03, "m={m} r={r}");
    }
    assert_eq!(v["classes"]["repeated"]["strictly_increasing"], true);
    let e = &v["classes"]["empty"];
    assert!((e["silent_accept_share"].as_f64().unwrap() - 0.2).abs() <= 0.03);
    assert_eq!(e["share_sum"].as_f64().unwrap(), 1.0);
}
