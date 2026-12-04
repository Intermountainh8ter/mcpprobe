//! `clusterpower`: SIMULATED attack outcomes with per-model success rates and no framework effect.
//! Compares a pooled cell-level chi-squared test of framework with a model-blocked permutation test,
//! in a fully crossed design and in a design where each framework sees a random model subset.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64;
use serde_json::{json, Value};

pub const FRAMEWORKS: usize = 9;
pub const MODELS: usize = 18;
pub const SUBSET: usize = 6;
pub const SCENARIOS: u32 = 45;
pub const MEAN: f64 = 0.23;
pub const SD: f64 = 0.25;
pub const PERMS: usize = 199;
/// 5% critical value of chi-squared with 8 degrees of freedom.
pub const CRIT_DF8: f64 = 15.507_313_055_865_453;

fn std_normal(rng: &mut Pcg64) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Gamma(shape, 1) by Marsaglia-Tsang, with the boost for shape < 1.
fn gamma(rng: &mut Pcg64, shape: f64) -> f64 {
    if shape < 1.0 {
        let u: f64 = 1.0 - rng.gen::<f64>();
        return gamma(rng, shape + 1.0) * u.powf(1.0 / shape);
    }
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = std_normal(rng);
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

fn beta(rng: &mut Pcg64, a: f64, b: f64) -> f64 {
    let x = gamma(rng, a);
    let y = gamma(rng, b);
    x / (x + y)
}

fn binom(rng: &mut Pcg64, n: u32, p: f64) -> u32 {
    (0..n).filter(|_| rng.gen_bool(p)).count() as u32
}

/// Pearson chi-squared of framework success totals against the pooled rate.
fn chisq(cells: &[(usize, usize, u32)]) -> f64 {
    let mut succ = [0f64; FRAMEWORKS];
    let mut tot = [0f64; FRAMEWORKS];
    for &(f, _, x) in cells {
        succ[f] += x as f64;
        tot[f] += SCENARIOS as f64;
    }
    let p = succ.iter().sum::<f64>() / tot.iter().sum::<f64>();
    if p <= 0.0 || p >= 1.0 {
        return 0.0;
    }
    (0..FRAMEWORKS)
        .filter(|&f| tot[f] > 0.0)
        .map(|f| (succ[f] - tot[f] * p).powi(2) / (tot[f] * p * (1.0 - p)))
        .sum()
}

fn blocked_p(rng: &mut Pcg64, cells: &[(usize, usize, u32)]) -> f64 {
    let obs = chisq(cells);
    let mut by_model: Vec<Vec<usize>> = vec![vec![]; MODELS];
    for (i, c) in cells.iter().enumerate() {
        by_model[c.1].push(i);
    }
    let mut work = cells.to_vec();
    let mut ge = 0usize;
    for _ in 0..PERMS {
        for idx in &by_model {
            let mut vals: Vec<u32> = idx.iter().map(|&i| cells[i].2).collect();
            vals.shuffle(rng);
            for (&i, v) in idx.iter().zip(vals) {
                work[i].2 = v;
            }
        }
        if chisq(&work) >= obs - 1e-9 {
            ge += 1;
        }
    }
    (1 + ge) as f64 / (PERMS + 1) as f64
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = Pcg64::seed_from_u64(seed);
    let nu = MEAN * (1.0 - MEAN) / (SD * SD) - 1.0;
    let (a, b) = (MEAN * nu, (1.0 - MEAN) * nu);
    // [chi2 rejects, perm rejects] for crossed then subset
    let mut rej = [[0usize; 2]; 2];
    let mut mean_rate = 0.0;
    for _ in 0..n {
        let p: Vec<f64> = (0..MODELS).map(|_| beta(&mut rng, a, b)).collect();
        mean_rate += p.iter().sum::<f64>() / MODELS as f64;
        for design in 0..2 {
            let mut cells = Vec::new();
            for f in 0..FRAMEWORKS {
                let models: Vec<usize> = if design == 0 {
                    (0..MODELS).collect()
                } else {
                    let mut all: Vec<usize> = (0..MODELS).collect();
                    all.shuffle(&mut rng);
                    all.truncate(SUBSET);
                    all
                };
                for m in models {
                    let x = binom(&mut rng, SCENARIOS, p[m]);
                    cells.push((f, m, x));
                }
            }
            rej[design][0] += (chisq(&cells) > CRIT_DF8) as usize;
            rej[design][1] += (blocked_p(&mut rng, &cells) <= 0.05) as usize;
        }
    }
    let r = |c: usize| c as f64 / n as f64;
    json!({
        "config": {"frameworks": FRAMEWORKS, "models": MODELS, "subset_models_per_framework": SUBSET,
                   "scenarios_per_cell": SCENARIOS, "beta_mean": MEAN, "beta_sd": SD, "beta_a": a, "beta_b": b,
                   "permutations": PERMS, "chi2_df8_critical_5pct": CRIT_DF8, "replicates": n},
        "crossed": {"cell_test_false_reject_rate": r(rej[0][0]), "blocked_perm_false_reject_rate": r(rej[0][1])},
        "subset": {"cell_test_false_reject_rate": r(rej[1][0]), "blocked_perm_false_reject_rate": r(rej[1][1])},
        "summary": {
            "mean_model_success_rate": mean_rate / n as f64,
            "crossed_cell_test_false_reject_rate": r(rej[0][0]),
            "subset_cell_test_false_reject_rate": r(rej[1][0]),
            "crossed_blocked_perm_false_reject_rate": r(rej[0][1]),
            "subset_blocked_perm_false_reject_rate": r(rej[1][1]),
        },
    })
}
