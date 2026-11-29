use mcpprobe::pinprecision::run;

#[test]
fn hash_precision_tracks_prevalence_and_regex_tracks_closed_form() {
    let v = run(7, 2000);
    let c = &v["prevalence"]["cells"];
    for k in ["p0.01", "p0.05", "p0.10", "p0.25"] {
        let p = c[k]["prevalence"].as_f64().unwrap();
        assert!((c[k]["hash_precision"].as_f64().unwrap() - p).abs() < 0.03, "{k}");
        let rp = c[k]["regex_precision"].as_f64().unwrap();
        assert!((rp - c[k]["regex_closed_form"].as_f64().unwrap()).abs() < 0.06, "{k}");
        assert_eq!(c[k]["always_clean_alarms"].as_u64().unwrap(), 0);
    }
    // the pre-registered [0.09, 0.15] band at p=0.05 is reported in the results, not asserted here
    let r = c["p0.05"]["regex_precision"].as_f64().unwrap();
    assert!(r > c["p0.05"]["hash_precision"].as_f64().unwrap());
}
