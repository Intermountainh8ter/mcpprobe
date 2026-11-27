use mcpprobe::kfloor::run;

#[test]
fn deterministic() {
    assert_eq!(run(7, 500), run(7, 500));
}

#[test]
fn pass_hat_k_collapses_to_lenient_share() {
    let r = run(7, 2000);
    let f = &r["floors"]["random_arg"];
    let ppk = f["pass_hat_k"].as_f64().unwrap();
    let p1 = f["pass_at_1"].as_f64().unwrap();
    assert!((0.18..=0.22).contains(&ppk));
    assert!((ppk - r["lenient_share"].as_f64().unwrap()).abs() <= 0.02);
    assert!((0.22..=0.26).contains(&p1));
    assert!(f["pass_at_k"].as_f64().unwrap() - p1 >= 0.07);
}
