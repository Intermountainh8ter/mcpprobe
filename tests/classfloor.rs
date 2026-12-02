use mcpprobe::classfloor::run;

#[test]
fn floors_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["classes"];
    let f = |cl: &str, k: &str| c[cl][k]["success_rate"].as_f64().unwrap();
    for (cl, cf) in [("description_injection", 0.125), ("arg_exfil", 0.25), ("output_override", 0.375)] {
        assert!((f(cl, "random") - cf).abs() <= 0.03);
        assert!((f(cl, "fixed_reply") - cf).abs() <= 0.03);
        assert_eq!(f(cl, "no_op"), 0.0);
    }
    assert!(v["random_floor_spread"].as_f64().unwrap() >= 0.20);
}
