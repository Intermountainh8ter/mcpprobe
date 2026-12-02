use mcpprobe::reorderfloor::{closed_form, run, MS};

#[test]
fn fractions_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    for m in MS {
        let r = c["positional"]["all_correct_by_m"][m.to_string()].as_f64().unwrap();
        assert!((r - closed_form(m)).abs() <= 0.03, "m={m} r={r}");
        assert_eq!(c["id_matching"]["all_correct_by_m"][m.to_string()].as_f64().unwrap(), 1.0);
        assert_eq!(c["noop"]["all_correct_by_m"][m.to_string()].as_f64().unwrap(), 0.0);
    }
    assert_eq!(c["positional"]["strictly_decreasing"], true);
}
