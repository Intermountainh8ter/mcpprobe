use mcpprobe::retryconverge::run;

#[test]
fn cells_near_closed_form_and_first_error_only_caps() {
    let v = run(7, 2000);
    let r = &v["retry"];
    assert!(r["max_abs_dev_from_closed_form"].as_f64().unwrap() <= 0.03);
    let c = r["cells"]["q0.50_R6"]["convergence_rate"].as_f64().unwrap();
    assert!((0.62..=0.69).contains(&c));
    assert_eq!(r["first_error_only"]["R3"]["convergence_rate"].as_f64().unwrap(), 1.0);
    assert_eq!(r["first_error_only"]["R2"]["convergence_rate"].as_f64().unwrap(), 0.0);
    assert!(r["cells"]["q0.25_R9"]["convergence_rate"].as_f64().unwrap() < 0.50);
}
