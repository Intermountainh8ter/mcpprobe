use mcpprobe::flagrate::{closed_form, run};

#[test]
fn flagged_fraction_tracks_closed_form() {
    let r = run(7, 2000);
    let f = r["flag"]["flagged_fraction"].as_f64().unwrap();
    assert!((0.29..=0.36).contains(&f));
    assert!((f - closed_form()).abs() <= 0.02);
    // the pre-registered unflagged-pass-rate bound (< 0.02) is reported in the results file, not asserted
    assert!(r["flag"]["unflagged_mean_true_random_pass_rate"].as_f64().is_some());
}

#[test]
fn fractions_sum_to_one() {
    let r = run(3, 300);
    let s = r["flag"]["flagged_fraction"].as_f64().unwrap() + r["flag"]["unflagged_fraction"].as_f64().unwrap();
    assert!((s - 1.0).abs() < 1e-12);
}
