use mcpprobe::effectfloor::{run, BUDGETS};

#[test]
fn deterministic() {
    assert_eq!(run(7, 500), run(7, 500));
}

#[test]
fn effect_tracks_closed_form_and_name_only_inflates() {
    let r = run(7, 2000);
    let c = &r["degenerate_callers"]["random_uniform"];
    for &b in &BUDGETS {
        let cell = &c[format!("budget_{b}")];
        let p = cell["pass_fraction"].as_f64().unwrap();
        assert!((p - cell["closed_form_pass_fraction"].as_f64().unwrap()).abs() <= 0.02);
    }
    let b4 = &c["budget_4"];
    assert!((0.03..=0.05).contains(&b4["pass_fraction"].as_f64().unwrap()));
    assert!((0.31..=0.37).contains(&b4["tool_name_only_pass_fraction"].as_f64().unwrap()));
    assert!(b4["inflation"].as_f64().unwrap() >= 0.25);
}
