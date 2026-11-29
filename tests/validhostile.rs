use mcpprobe::validhostile::run;

#[test]
fn valid_hostile_near_closed_form_and_violating_never_crashes() {
    let v = run(7, 2000);
    let t = &v["two_class"];
    assert!(t["max_abs_dev_from_closed_form"].as_f64().unwrap() <= 0.03);
    assert_eq!(t["violating_servers_crashed_total"].as_u64().unwrap(), 0);
    let r = t["cells"]["c0.10"]["valid_hostile_server_crash_rate"].as_f64().unwrap();
    assert!((0.32..=0.39).contains(&r));
}
