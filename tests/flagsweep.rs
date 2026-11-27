use mcpprobe::flagsweep::{closed_form, run};

#[test]
fn cells_track_closed_form() {
    let r = run(7, 2000);
    assert!(r["random_caller"]["max_abs_dev_from_closed_form"].as_f64().unwrap() <= 0.03);
    assert!(r["random_caller"]["flag_rate_at_arg_space_16"].as_f64().is_some());
}

#[test]
fn flag_rate_falls_with_space_and_rises_with_n() {
    assert!(closed_form(64, 8) < closed_form(16, 8));
    assert!(closed_form(16, 20) > closed_form(16, 8));
}
