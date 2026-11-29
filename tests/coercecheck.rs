use mcpprobe::coercecheck::run;

#[test]
fn error_only_tracks_c_and_effect_preserving_credits_nothing() {
    let v = run(7, 2000);
    let t = &v["coercion"];
    assert!(t["max_abs_dev_from_c"].as_f64().unwrap() <= 0.03);
    assert_eq!(t["effect_preserving_credited_total"].as_u64().unwrap(), 0);
    let g = t["cells"]["c0.20"]["error_only_minus_effect_pass1"].as_f64().unwrap();
    assert!((0.17..=0.23).contains(&g));
}
