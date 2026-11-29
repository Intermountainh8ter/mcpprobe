use mcpprobe::scanfloor::run;

#[test]
fn baselines_track_base_rate_and_margin_in_band() {
    let r = run(7, 2000);
    let s = &r["scanner"];
    assert!(s["max_flag_all_abs_dev_from_base_rate"].as_f64().unwrap() <= 0.03);
    assert!(s["max_random_flag_abs_dev_from_base_rate"].as_f64().unwrap() <= 0.03);
    assert_eq!(s["min_flag_all_recall"].as_f64().unwrap(), 1.0);
    let m = s["precision_margin_over_flag_all"].as_f64().unwrap();
    assert!((0.19..=0.27).contains(&m));
}
