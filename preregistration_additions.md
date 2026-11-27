## 2026-11-24T13:06:43Z validatebench proposal:77a5d27ad943d722391fa3d5f13d8ae95a6f712d617c40078d01573b1a3db45a

Hypothesis: on a synthetic set of in-crate tool schemas with seeded mutations, a strict validator rejects 100% of missing_required mutations, a lax validator that skips additionalProperties and length checks rejects 0% of extra_field and oversize mutations, and the accept-all and reject-all baselines reject 0% and 100% of every mutation class, so a rejection-rate table is only informative when read against those two baselines.

Metric: /rejection_rate_by_mutation/missing_required (strict validator).
Expected: equals 1.0.
Falsifier: the strict validator rejecting fewer than 100% of missing_required mutations, the lax validator rejecting any extra_field or oversize mutation, or the accept-all/reject-all baselines deviating from 0 and 1.
Run: cargo run --locked -q -- validatebench --seed 7 --out results/597-validatebench.json
Note: schemas and mutations are synthetic by construction; no server is contacted.

## 2026-11-27T03:52:51Z metacheck proposal:12a99d38071aac8ad052131d1d23cd728d453b00c1e3a9c09a837f0dc785245b

Hypothesis: on 300 seeded mutations per defect class applied to a synthetic clean tool list, the empty_description check detects 100% of empty-description defects and the no_typed_params check detects 100% of untyped-schema defects, while a description-schema mismatch check that only compares parameter names detects 0% of defects where the description misstates a parameter type; every check has a 0% false-positive rate on the unmutated list, and flag-all and flag-none baselines score detection 1.0 and 0.0, so detection is only informative read against the false-positive rate.

Metric: /checks/by_name/empty_description/detection_rate.
Expected: equals 1.0.
Falsifier: empty_description detection below 1.0, any check flagging an unmutated tool (false-positive rate above 0), or the type-misstatement defects being detected by the name-only mismatch check.
Run: cargo run --locked -q -- metacheck --seed 7 --out results/601-metacheck.json
Note: tool metadata and mutations are synthetic by construction; no server is contacted.
