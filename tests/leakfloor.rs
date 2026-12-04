use mcpprobe::leakfloor::{run, WEIGHTS};

#[test]
fn leaky_matches_closed_form_and_trace_only_is_flat() {
    let v = run(7, 4000);
    for w in WEIGHTS {
        let c = &v["cells"][w.to_string()];
        let leaky = c["leaky_headline"].as_f64().unwrap();
        assert!((leaky - c["closed_form"].as_f64().unwrap()).abs() <= 0.03, "w={w}");
        assert!((c["trace_only_headline"].as_f64().unwrap() - 0.10).abs() <= 0.03);
    }
    assert_eq!(v["noop_trace_only"].as_f64().unwrap(), 0.0);
    assert_eq!(v["summary"]["inflation_non_decreasing"], true);
    let i = v["summary"]["headline_inflation_at_max_leak"].as_f64().unwrap();
    assert!((0.24..=0.30).contains(&i), "i={i}");
    assert!(v["summary"]["inflation_at_zero_leak"].as_f64().unwrap().abs() <= 0.03);
}
