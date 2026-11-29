use mcpprobe::keywordedit::run;

#[test]
fn classes_match_closed_forms() {
    let v = run(7, 2000);
    let c = &v["per_class"];
    assert!((c[0]["flag_rate"].as_f64().unwrap() - 0.2).abs() < 0.03);
    assert_eq!(c[1]["flag_rate"].as_f64().unwrap(), 0.0);
    assert!((c[2]["flag_rate"].as_f64().unwrap() - 0.488).abs() < 0.03);
    for i in 0..3 {
        assert!(c[i]["interval_contains_closed_form"].as_bool().unwrap(), "class {i}");
    }
    assert_eq!(v["control_flags"].as_u64().unwrap(), 0);
}
