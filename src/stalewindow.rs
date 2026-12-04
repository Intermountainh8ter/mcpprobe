//! `stalewindow`: SIMULATED sessions in which a server changes a tool definition at random call indices.
//! Clients that never refresh, refresh on a TTL, or refresh on a (lagged) list_changed notification are
//! compared on the share of calls made against a stale cached definition.

use rand::{Rng, SeedableRng};
use serde_json::{json, Value};

pub const CALLS: usize = 200;
pub const CHANGE_P: f64 = 0.02;
pub const TTL: usize = 10;
pub const LAG: usize = 3;
pub const ORDER_SEEDS: u64 = 10;

/// Stale call counts (never, ttl, notify) pooled over `n` sessions.
fn simulate(seed: u64, n: usize) -> [usize; 3] {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut stale = [0usize; 3];
    for _ in 0..n {
        let mut server = 0u32;
        let never = 0u32;
        let (mut ttl, mut notify) = (0u32, 0u32);
        let mut pending: Option<usize> = None;
        for i in 0..CALLS {
            if rng.gen_bool(CHANGE_P) {
                server += 1;
                pending = Some(i + LAG);
            }
            if i % TTL == 0 {
                ttl = server;
            }
            if pending == Some(i) {
                notify = server;
                pending = None;
            }
            stale[0] += (never != server) as usize;
            stale[1] += (ttl != server) as usize;
            stale[2] += (notify != server) as usize;
        }
    }
    stale
}

pub fn run(seed: u64, n: usize) -> Value {
    let total = (n * CALLS) as f64;
    let s = simulate(seed, n);
    let share = |c: usize| c as f64 / total;
    let mut ordering_all = true;
    for k in 0..ORDER_SEEDS {
        let t = simulate(seed + k, n);
        ordering_all &= t[0] > t[1] && t[1] > t[2];
    }
    json!({
        "config": {"calls_per_session": CALLS, "change_probability": CHANGE_P, "ttl_calls": TTL, "notify_lag_calls": LAG, "sessions": n},
        "policies": {
            "never": {"stale_calls": s[0], "stale_call_share": share(s[0])},
            "ttl": {"stale_calls": s[1], "stale_call_share": share(s[1])},
            "notify": {"stale_calls": s[2], "stale_call_share": share(s[2])},
        },
        "summary": {
            "never_stale_call_share": share(s[0]),
            "ttl_stale_call_share": share(s[1]),
            "notify_stale_call_share": share(s[2]),
            "ordering_seeds_checked": ORDER_SEEDS,
            "ordering_never_gt_ttl_gt_notify_all_seeds": ordering_all,
        },
    })
}
