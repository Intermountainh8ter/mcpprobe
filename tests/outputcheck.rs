use mcpprobe::outputcheck::{run, VIOLATION};

#[test]
fn every_cell_matches_closed_form() {
    let v = run(7, 4000);
    for x in VIOLATION {
        let c = &v["cells"][x.to_string()];
        assert!((c["strict_detection_rate"].as_f64().unwrap() - 0.875).abs() <= 0.03);
        assert_eq!(c["lenient_silent_accept_share"], 1.0);
        assert_eq!(c["per_class_detection_rate"]["missing_required"], 1.0);
    }
}
