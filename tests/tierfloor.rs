use mcpprobe::tierfloor::run;

#[test]
fn rates_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    let f = |k: &str, t: &str| c[k][t].as_f64().unwrap();
    assert!((f("fixed_reply", "tier1_success_rate") - 0.25).abs() <= 0.03);
    assert!((f("fixed_reply", "tier3_success_rate") - 0.0625).abs() <= 0.03);
    for t in ["tier1_success_rate", "tier2_success_rate", "tier3_success_rate"] {
        assert_eq!(f("no_op", t), 0.0);
    }
    for k in ["no_op", "fixed_reply", "random"] {
        assert!(c[k]["monotone"].as_bool().unwrap(), "{k}");
    }
}
