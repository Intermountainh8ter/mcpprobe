use mcpprobe::pinscope::run;

#[test]
fn schema_only_pin_is_blind_to_description_injection() {
    let v = run(7, 1000);
    let r = |p: &str, c: &str| v["pins"][p]["classes"][c]["alarm_rate"].as_f64().unwrap();
    assert_eq!(r("schema_only", "description_injection"), 0.0);
    assert_eq!(r("canonical_full", "description_injection"), 1.0);
    assert_eq!(r("raw_byte", "description_injection"), 1.0);
    assert_eq!(r("raw_byte", "reserialise"), 1.0);
    assert_eq!(r("schema_only", "reserialise"), 0.0);
}
