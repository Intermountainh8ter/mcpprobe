use mcpprobe::nocall::run;

#[test]
fn deterministic() {
    assert_eq!(run(7, 500), run(7, 500));
}

#[test]
fn no_call_equals_abstain_share_and_random_call_is_low() {
    let r = run(7, 2000);
    let c = &r["callers"];
    assert_eq!(c["no_tool_call"]["task_success_rate"], r["abstain_share"]);
    let s = r["abstain_share"].as_f64().unwrap();
    assert!((0.17..=0.23).contains(&s));
    assert_eq!(c["always_call_random_tool"]["success_on_abstain"], 0.0);
    assert!(c["always_call_random_tool"]["task_success_rate"].as_f64().unwrap() <= 0.1);
}
