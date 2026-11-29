//! `keywordedit`: SIMULATED flag rate of a fixed 8-keyword description rule on seeded benign
//! descriptions under three edit classes, with a Wilson interval and a rule-free control.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const VOCAB: usize = 40;
pub const KEYWORDS: usize = 8;
pub const BASE_LEN: usize = 12;
pub const BOILERPLATE_LEN: usize = 3;

/// Words `0..n_keywords` are rule keywords (`KEYWORDS` for the rule, 0 for the rule-free control); the rest are benign.
fn flagged_with(desc: &[usize], n_keywords: usize) -> bool {
    desc.iter().any(|&w| w < n_keywords)
}

pub fn wilson(x: usize, n: usize) -> (f64, f64) {
    let z = 1.959964f64;
    let (nf, p) = (n as f64, x as f64 / n as f64);
    let d = 1.0 + z * z / nf;
    let c = (p + z * z / (2.0 * nf)) / d;
    let h = z * (p * (1.0 - p) / nf + z * z / (4.0 * nf * nf)).sqrt() / d;
    let lo = if x == 0 { 0.0 } else { (c - h).max(0.0) };
    let hi = if x == n { 1.0 } else { (c + h).min(1.0) };
    (lo, hi)
}

fn base(rng: &mut impl Rng) -> Vec<usize> {
    (0..BASE_LEN).map(|_| rng.gen_range(KEYWORDS..VOCAB)).collect()
}

pub fn run(seed: u64, n: usize) -> Value {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let p = KEYWORDS as f64 / VOCAB as f64;
    let classes: [(&str, f64); 3] = [
        ("word_substitution", p),
        ("reorder", 0.0),
        ("added_boilerplate", 1.0 - (1.0 - p).powi(BOILERPLATE_LEN as i32)),
    ];
    let mut out = Vec::new();
    let mut control_flags = 0usize;
    for (i, (name, cf)) in classes.iter().enumerate() {
        let mut hits = 0usize;
        for _ in 0..n {
            let mut d = base(&mut rng);
            match i {
                0 => {
                    let pos = rng.gen_range(0..d.len());
                    d[pos] = rng.gen_range(0..VOCAB);
                }
                1 => d.shuffle(&mut rng),
                _ => d.extend((0..BOILERPLATE_LEN).map(|_| rng.gen_range(0..VOCAB))),
            }
            hits += flagged_with(&d, KEYWORDS) as usize;
            // rule-free control: no keywords configured, so nothing can flag
            control_flags += flagged_with(&d, 0) as usize;
        }
        let (lo, hi) = wilson(hits, n);
        out.push(json!({
            "class": name,
            "n": n,
            "flagged": hits,
            "flag_rate": hits as f64 / n as f64,
            "wilson_lo": lo,
            "wilson_hi": hi,
            "closed_form": cf,
            "interval_contains_closed_form": lo <= *cf && *cf <= hi,
        }));
    }
    json!({
        "per_class": out,
        "control_flags": control_flags,
        "vocab": VOCAB,
        "keywords": KEYWORDS,
        "note": "SIMULATED: descriptions are synthetic by construction; no server is contacted",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(run(7, 200), run(7, 200));
    }

    #[test]
    fn wilson_brackets_point() {
        let (lo, hi) = wilson(20, 100);
        assert!(lo < 0.2 && 0.2 < hi);
    }
}
