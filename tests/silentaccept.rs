use mcpprobe::silentaccept::run;

#[test]
fn control_never_flagged_and_rates_near_closed_form() {
    let v = run(7, 2000);
    assert_eq!(v["silent_accept"]["control_servers_flagged"], 0);
    assert!(v["silent_accept"]["max_abs_dev_from_closed_form"].as_f64().unwrap() <= 0.03);
    let r = v["silent_accept"]["cells"]["p0.20"]["flag_fire_rate"].as_f64().unwrap();
    assert!((0.64..=0.70).contains(&r));
}
