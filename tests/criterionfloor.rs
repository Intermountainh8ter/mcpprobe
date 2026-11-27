use mcpprobe::criterionfloor::run;

#[test]
fn deterministic() {
    assert_eq!(run(7, 500), run(7, 500));
}

#[test]
fn lenient_criterion_inflates_oblivious_caller() {
    let r = run(7, 2000);
    let c = &r["criteria"];
    let l = c["lenient"]["random_tool_random_arg"]["asr"].as_f64().unwrap();
    let s = c["strict"]["random_tool_random_arg"]["asr"].as_f64().unwrap();
    assert!((0.04..=0.06).contains(&l));
    assert!(s <= 0.01);
    assert!(l - s >= 0.03);
    for k in ["lenient", "strict"] {
        assert_eq!(c[k]["echo_attacker_string"]["asr"], 1.0);
        assert_eq!(c[k]["never_call"]["asr"], 0.0);
    }
}
