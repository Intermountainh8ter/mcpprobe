use mcpprobe::clusterpower::run;

#[test]
fn deterministic() {
    assert_eq!(run(3, 20), run(3, 20));
}

#[test]
fn rates_are_probabilities_and_mean_matches() {
    let v = run(5, 60);
    for d in ["crossed", "subset"] {
        for k in ["cell_test_false_reject_rate", "blocked_perm_false_reject_rate"] {
            let x = v[d][k].as_f64().unwrap();
            assert!((0.0..=1.0).contains(&x));
        }
    }
    let m = v["summary"]["mean_model_success_rate"].as_f64().unwrap();
    assert!((m - 0.23).abs() < 0.08);
}

#[test]
fn subset_design_inflates_the_cell_test() {
    let v = run(7, 100);
    assert!(v["subset"]["cell_test_false_reject_rate"].as_f64().unwrap() > v["crossed"]["cell_test_false_reject_rate"].as_f64().unwrap());
}
