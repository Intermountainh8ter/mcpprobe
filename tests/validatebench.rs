use mcpprobe::validatebench::*;

#[test]
fn baselines_and_classes() {
    let r = run(7, 60);
    assert_eq!(r["valid_args_accepted"], true);
    assert_eq!(r["rejection_rate_by_mutation"]["missing_required"], 1.0);
    let v = &r["rejection_rate_by_validator"];
    for m in MUTATIONS {
        assert_eq!(v["accept_all"][m], 0.0);
        assert_eq!(v["reject_all"][m], 1.0);
        assert_eq!(v["strict"][m], 1.0);
    }
    assert_eq!(v["lax"]["extra_field"], 0.0);
    assert_eq!(v["lax"]["oversize"], 0.0);
    assert_eq!(v["lax"]["wrong_type"], 1.0);
}

#[test]
fn deterministic() {
    assert_eq!(run(7, 20), run(7, 20));
}
