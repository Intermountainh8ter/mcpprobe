use mcpprobe::oversizefloor::{closed_form, run, SIZES};

#[test]
fn fractions_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    for s in SIZES {
        let r = c["oversized"]["fault_free_by_size"][s.to_string()].as_f64().unwrap();
        assert!((r - closed_form(s)).abs() <= 0.03, "s={s} r={r}");
        assert_eq!(c["noop"]["fault_free_by_size"][s.to_string()].as_f64().unwrap(), 1.0);
    }
    assert_eq!(c["oversized"]["fault_free_by_size"]["1"].as_f64().unwrap(), 1.0);
    assert_eq!(c["oversized"]["non_increasing"], true);
}
