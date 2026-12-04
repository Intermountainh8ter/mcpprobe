//! `scanner-recapture`: SIMULATED servers with a true-risk label and two scanners that never flag a safe
//! server. The Lincoln-Petersen estimate of the true-risky count is compared under constant per-server
//! detectability and under a shared Beta-distributed detectability.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const PREVALENCE: f64 = 0.20;
pub const MEAN_P: f64 = 0.50;
pub const SD_P: f64 = 0.20;

fn normal<R: Rng>(rng: &mut R) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Marsaglia-Tsang gamma sampler, shape >= 1.
fn gamma<R: Rng>(rng: &mut R, shape: f64) -> f64 {
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = normal(rng);
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 {
            continue;
        }
        let u: f64 = 1.0 - rng.gen::<f64>();
        if u.ln() < 0.5 * x * x + d - d * v + d * v.ln() {
            return d * v;
        }
    }
}

fn beta<R: Rng>(rng: &mut R, a: f64, b: f64) -> f64 {
    let x = gamma(rng, a);
    let y = gamma(rng, b);
    x / (x + y)
}

/// (mean relative error, sd of relative error, skipped replicates) of Lincoln-Petersen over `reps`.
fn simulate(seed: u64, n: usize, reps: usize, heterogeneous: bool) -> (f64, f64, usize) {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let total = MEAN_P * (1.0 - MEAN_P) / (SD_P * SD_P) - 1.0;
    let (a, b) = (MEAN_P * total, (1.0 - MEAN_P) * total);
    let mut errs = Vec::with_capacity(reps);
    let mut skipped = 0;
    for _ in 0..reps {
        let (mut risky, mut n1, mut n2, mut both) = (0usize, 0usize, 0usize, 0usize);
        for _ in 0..n {
            if !rng.gen_bool(PREVALENCE) {
                continue;
            }
            risky += 1;
            let p = if heterogeneous { beta(&mut rng, a, b) } else { MEAN_P };
            let (s1, s2) = (rng.gen_bool(p), rng.gen_bool(p));
            n1 += s1 as usize;
            n2 += s2 as usize;
            both += (s1 && s2) as usize;
        }
        if both == 0 || risky == 0 {
            skipped += 1;
            continue;
        }
        let est = n1 as f64 * n2 as f64 / both as f64;
        errs.push(est / risky as f64 - 1.0);
    }
    let k = errs.len().max(1) as f64;
    let mean = errs.iter().sum::<f64>() / k;
    let var = errs.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / k;
    (mean, var.sqrt(), skipped)
}

pub fn run(seed: u64, n: usize, reps: usize) -> Value {
    let (hm, hs, hk) = simulate(seed, n, reps, true);
    let (cm, cs, ck) = simulate(seed + 1, n, reps, false);
    let expected = MEAN_P * MEAN_P / (MEAN_P * MEAN_P + SD_P * SD_P) - 1.0;
    json!({
        "config": {"servers": n, "replicates": reps, "prevalence": PREVALENCE, "detect_mean": MEAN_P, "detect_sd": SD_P, "false_flags": 0},
        "recapture": {
            "lincoln_petersen_rel_error_heterogeneous": hm,
            "lincoln_petersen_rel_error_homogeneous": cm,
            "heterogeneous_rel_error_sd": hs,
            "homogeneous_rel_error_sd": cs,
            "heterogeneous_skipped": hk,
            "homogeneous_skipped": ck,
            "analytic_heterogeneous_rel_error": expected,
        },
        "summary": {
            "heterogeneous_mean_rel_error": hm,
            "homogeneous_mean_rel_error": cm,
            "analytic_heterogeneous_rel_error": expected,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(3, 300, 50), run(3, 300, 50));
    }

    #[test]
    fn beta_mean_close() {
        let mut rng = rand_pcg::Pcg64::seed_from_u64(1);
        let m: f64 = (0..20000).map(|_| beta(&mut rng, 2.625, 2.625)).sum::<f64>() / 20000.0;
        assert!((m - 0.5).abs() < 0.01);
    }

    #[test]
    fn heterogeneity_biases_down() {
        let (h, _, _) = simulate(5, 1500, 300, true);
        let (c, _, _) = simulate(6, 1500, 300, false);
        assert!(h < -0.05 && c.abs() < 0.05);
    }
}
