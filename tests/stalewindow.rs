use mcpprobe::stalewindow::run;

#[test]
fn never_refresh_matches_analytic_range() {
    let v = run(7, 2000);
    let s = v["policies"]["never"]["stale_call_share"].as_f64().unwrap();
    assert!((0.70..=0.82).contains(&s));
}

#[test]
fn ttl_and_notify_bounds_and_ordering() {
    let v = run(7, 2000);
    assert!(v["policies"]["ttl"]["stale_call_share"].as_f64().unwrap() < 0.10);
    assert!(v["policies"]["notify"]["stale_call_share"].as_f64().unwrap() < 0.08);
    assert_eq!(v["summary"]["ordering_never_gt_ttl_gt_notify_all_seeds"], true);
}

#[test]
fn deterministic() {
    assert_eq!(run(3, 50), run(3, 50));
}
