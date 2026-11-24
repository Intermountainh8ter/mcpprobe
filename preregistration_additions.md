## 2026-11-24T13:06:43Z validatebench proposal:77a5d27ad943d722391fa3d5f13d8ae95a6f712d617c40078d01573b1a3db45a

Hypothesis: on a synthetic set of in-crate tool schemas with seeded mutations, a strict validator rejects 100% of missing_required mutations, a lax validator that skips additionalProperties and length checks rejects 0% of extra_field and oversize mutations, and the accept-all and reject-all baselines reject 0% and 100% of every mutation class, so a rejection-rate table is only informative when read against those two baselines.

Metric: /rejection_rate_by_mutation/missing_required (strict validator).
Expected: equals 1.0.
Falsifier: the strict validator rejecting fewer than 100% of missing_required mutations, the lax validator rejecting any extra_field or oversize mutation, or the accept-all/reject-all baselines deviating from 0 and 1.
Run: cargo run --locked -q -- validatebench --seed 7 --out results/597-validatebench.json
Note: schemas and mutations are synthetic by construction; no server is contacted.
