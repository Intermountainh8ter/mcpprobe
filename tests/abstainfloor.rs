use mcpprobe::abstainfloor::run;

#[test]
fn score_tracks_share_and_flags_only_abstain_slice() {
    let r = run(7, 2000);
    assert!(r["floor"]["max_abs_dev_from_share"].as_f64().unwrap() <= 0.03);
    assert_eq!(r["floor"]["flagged_non_abstain_tasks_total"].as_u64().unwrap(), 0);
    let s = r["floor"]["constant_abstain_score"].as_f64().unwrap();
    assert!((0.22..=0.28).contains(&s));
}
