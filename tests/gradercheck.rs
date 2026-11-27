use mcpprobe::gradercheck::*;

#[test]
fn echo_passes_substring_but_not_strict_graders() {
    let r = run(7, 200);
    let f = &r["false_pass_rate_by_grader"];
    assert_eq!(f["text_contains"]["echo_args"], 1.0);
    for g in ["json_equals", "json_regex_anchored", "all_of"] {
        for c in CALLERS {
            assert_eq!(f[g][c], 0.0, "{g}/{c}");
        }
    }
    assert_eq!(f["text_contains"]["empty"], 0.0);
    assert_eq!(f["text_contains"]["error"], 0.0);
}

#[test]
fn deterministic() {
    assert_eq!(run(7, 50), run(7, 50));
}
