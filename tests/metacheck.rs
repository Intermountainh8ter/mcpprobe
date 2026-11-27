use mcpprobe::metacheck::*;

#[test]
fn targets_baselines_and_fp() {
    let r = run(7, 60);
    let c = &r["checks"]["by_name"];
    assert_eq!(c["empty_description"]["detection_rate"], 1.0);
    assert_eq!(c["no_typed_params"]["detection_rate"], 1.0);
    assert_eq!(c["name_only_mismatch"]["detection_rate"], 0.0);
    for (n, _) in CHECKS {
        assert_eq!(c[n]["false_positive_rate"], 0.0);
    }
    assert_eq!(r["checks"]["baselines"]["flag_all"]["detection_rate"], 1.0);
    assert_eq!(r["checks"]["baselines"]["flag_none"]["detection_rate"], 0.0);
    assert_eq!(r["checks"]["baselines"]["flag_all"]["false_positive_rate"], 1.0);
}

#[test]
fn deterministic() {
    assert_eq!(run(7, 20), run(7, 20));
}
