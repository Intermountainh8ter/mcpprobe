use mcpprobe::depthfloor::{closed_form, run, DEPTHS};

#[test]
fn fractions_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    for d in DEPTHS {
        let k = d.to_string();
        let a = c["deep_nested"]["fault_free_by_depth"][&k].as_f64().unwrap();
        assert!((a - closed_form(d)).abs() <= 0.03, "d={d} a={a}");
        assert_eq!(c["noop"]["fault_free_by_depth"][&k].as_f64().unwrap(), 1.0);
    }
    assert_eq!(c["deep_nested"]["fault_free_by_depth"]["1"].as_f64().unwrap(), 1.0);
    assert_eq!(c["deep_nested"]["fault_free_by_depth"]["2"].as_f64().unwrap(), 1.0);
    assert_eq!(c["deep_nested"]["non_increasing_within_0_03"], true);
}
