use mcpprobe::negprobefloor::run;

#[test]
fn rates_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    let f = |k: &str| c[k]["accept_rate"].as_f64().unwrap();
    assert!((f("empty") - 0.2917).abs() <= 0.03);
    assert!((f("random") - 0.4199).abs() <= 0.03);
    assert_eq!(f("fuzz"), 1.0);
    assert!(f("empty") < f("random"));
}
