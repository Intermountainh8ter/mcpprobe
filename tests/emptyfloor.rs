use mcpprobe::emptyfloor::run;

#[test]
fn rates_match_closed_forms() {
    let v = run(7, 2000);
    for (name, q) in [("q0.0", 0.0), ("q0.1", 0.1), ("q0.25", 0.25), ("q0.5", 0.5)] {
        let c = &v["cells"][name];
        assert!((c["empty_caller_accept_rate"].as_f64().unwrap() - q).abs() <= 0.02, "{name}");
        assert_eq!(c["valid_random_accept_rate"].as_f64().unwrap(), 1.0, "{name}");
        assert_eq!(c["type_violating_accept_rate"].as_f64().unwrap(), 0.0, "{name}");
    }
}
