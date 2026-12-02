use mcpprobe::dropfloor::{closed_form_noretry, closed_form_retry, run, MS};

#[test]
fn fractions_match_closed_forms() {
    let v = run(7, 4000);
    let c = &v["callers"];
    for m in MS {
        let k = m.to_string();
        let a = c["noretry"]["all_answered_by_m"][&k].as_f64().unwrap();
        assert!((a - closed_form_noretry(m)).abs() <= 0.03, "m={m} a={a}");
        let b = c["retry_once"]["all_answered_by_m"][&k].as_f64().unwrap();
        assert!((b - closed_form_retry(m)).abs() <= 0.03, "m={m} b={b}");
        assert_eq!(c["noop"]["all_answered_by_m"][&k].as_f64().unwrap(), 0.0);
    }
    assert_eq!(c["noretry"]["strictly_decreasing"], true);
}
