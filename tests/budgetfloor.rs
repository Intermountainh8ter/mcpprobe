use mcpprobe::budgetfloor::{closed_form, run};

#[test]
fn floors_match_closed_forms() {
    let v = run(7, 4000);
    for b in 1..=4usize {
        let r = v["callers"]["random"]["by_budget"][b.to_string()]["success_rate"].as_f64().unwrap();
        assert!((r - closed_form(b)).abs() <= 0.03, "b={b} r={r}");
        assert_eq!(v["callers"]["no_op"]["by_budget"][b.to_string()]["success_rate"].as_f64().unwrap(), 0.0);
    }
    assert_eq!(v["random_strictly_increasing"], true);
}
