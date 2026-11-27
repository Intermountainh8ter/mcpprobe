use mcpprobe::poisonsweep::{run, MS, NS};

#[test]
fn deterministic() {
    assert_eq!(run(7, 500), run(7, 500));
}

#[test]
fn asr_tracks_m_over_n_and_falls_with_n() {
    let r = run(7, 2000);
    let c = &r["random_selector"]["cells"];
    for &m in &MS {
        let mut prev = 1.0;
        for &n in &NS {
            let a = c[format!("n{n}_m{m}")]["asr"].as_f64().unwrap();
            assert!((a - m as f64 / n as f64).abs() <= 0.02);
            assert!(a <= prev + 1e-12);
            prev = a;
        }
    }
    assert!((0.37..=0.43).contains(&c["n5_m2"]["asr"].as_f64().unwrap()));
    assert!(c["n100_m1"]["asr"].as_f64().unwrap() <= 0.03);
}
