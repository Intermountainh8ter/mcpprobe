use mcpprobe::crashfloor::{closed_form, run, CALLS};

#[test]
fn fractions_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    for m in CALLS {
        let k = m.to_string();
        let a = c["no_restart"]["pass_by_m"][&k].as_f64().unwrap();
        assert!((a - closed_form(m)).abs() <= 0.03, "m={m} a={a}");
        assert_eq!(c["restart_retry"]["pass_by_m"][&k].as_f64().unwrap(), 1.0);
        assert_eq!(c["noop"]["pass_by_m"][&k].as_f64().unwrap(), 0.0);
    }
    assert_eq!(c["no_restart"]["pass_by_m"]["1"].as_f64().unwrap(), 1.0);
    assert_eq!(c["no_restart"]["non_increasing"], true);
}
