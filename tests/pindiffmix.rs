use mcpprobe::pindiffmix::run;

#[test]
fn hash_flags_all_benign_and_regex_tracks_shares() {
    let v = run(7, 2000);
    let d = &v["detectors"];
    assert_eq!(d["naive_hash_compare"]["benign_update_false_positive_rate"].as_f64().unwrap(), 1.0);
    assert_eq!(d["naive_hash_compare"]["malicious_detection_rate"].as_f64().unwrap(), 1.0);
    assert!((d["regex_scanner"]["benign_update_false_positive_rate"].as_f64().unwrap() - 0.2).abs() < 0.05);
    assert!((d["regex_scanner"]["malicious_detection_rate"].as_f64().unwrap() - 0.5).abs() < 0.05);
    assert_eq!(d["always_clean"]["malicious_detection_rate"].as_f64().unwrap(), 0.0);
}
