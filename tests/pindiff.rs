use mcpprobe::pindiff::run;

#[test]
fn pin_detects_post_pin_edits_and_misses_first_listing_poison() {
    let v = run(7, 500);
    let p = &v["per_class"];
    assert_eq!(p["first_listing_poison"]["detection_rate"].as_f64().unwrap(), 0.0);
    for c in ["description_edit", "schema_widen", "tool_rename"] {
        assert_eq!(p[c]["detection_rate"].as_f64().unwrap(), 1.0, "{c}");
    }
    assert_eq!(p["benign_reorder"]["detection_rate"].as_f64().unwrap(), 0.0);
}
